//! What the window shows and does: the file queue, the live session, language packs and transcripts.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering::Relaxed};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{Value, json};
use tinyasr::{Event, Session, Word};

use crate::capture::Input;
use crate::doc::{self, Doc, Segment, W};
use crate::engine::{self, Engine, Opts, is_break};
use crate::packs::{self, Origin};
use crate::resample::OUT_RATE;
use crate::store::{Settings, Store, Wav, now_ms, write_whole};

/// News for the window, numbered; the window asks for what is newer than the last it has.
#[derive(Default)]
pub struct Bus {
    q: Mutex<(u64, VecDeque<(u64, &'static str, Value)>)>,
    more: Condvar,
}

impl Bus {
    pub fn send(&self, kind: &'static str, v: Value) {
        let mut q = self.q.lock().unwrap();
        q.0 += 1;
        let n = q.0;
        // of these only the newest counts
        if matches!(kind, "level" | "partial" | "jobs" | "packs" | "docs") {
            q.1.retain(|(_, k, _)| *k != kind);
        }
        q.1.push_back((n, kind, v));
        if q.1.len() > 3000 {
            q.1.pop_front();
        }
        self.more.notify_all();
    }

    pub fn last(&self) -> u64 {
        self.q.lock().unwrap().0
    }

    /// Waits up to `wait` for news after number `since`.
    pub fn after(&self, since: u64, wait: Duration) -> Value {
        let q = self.q.lock().unwrap();
        let (q, _) = self.more.wait_timeout_while(q, wait, |q| q.0 <= since).unwrap();
        let events: Vec<Value> = q.1.iter().filter(|(n, _, _)| *n > since).map(|(_, k, v)| json!([k, v])).collect();
        json!({"next": q.0, "events": events})
    }
}

/// What only the window's own thread can do.
pub enum Ui {
    PickFiles(Sender<Vec<PathBuf>>),
    PickPack(Sender<Vec<PathBuf>>),
    PickFolder(Sender<Vec<PathBuf>>),
    SaveAs { name: String, ext: String, reply: Sender<Vec<PathBuf>> },
    Settings,
    Quit,
}

#[derive(Clone, Serialize)]
struct Job {
    id: String,
    path: String,
    name: String,
    lang: String,
    /// The transcript to replace; empty: a new one.
    doc: String,
    /// A second pass over a recording.
    refine: bool,
    /// queued, running, done, failed, cancelled
    state: &'static str,
    progress: f32,
    error: String,
    #[serde(skip)]
    cancel: Arc<AtomicBool>,
}

const RUN: u8 = 0;
const PAUSE: u8 = 1;
const STOP: u8 = 2;

struct Live {
    ctl: Arc<AtomicU8>,
    done: Arc<(Mutex<bool>, Condvar)>,
    state: Value,
}

pub struct App {
    pub engine: Engine,
    pub store: Store,
    pub bus: Bus,
    pub settings: RwLock<Settings>,
    pub windowed: AtomicBool,
    pub ui: Mutex<Option<Box<dyn Fn(Ui) + Send>>>,
    jobs: Mutex<Vec<Job>>,
    more_jobs: Condvar,
    live: Mutex<Option<Live>>,
    downloads: Mutex<Vec<(String, f32, Arc<AtomicBool>)>>,
}

impl App {
    pub fn new(store: Store, dirs: Vec<PathBuf>, windowed: bool) -> Arc<App> {
        let s = store.settings();
        let app = Arc::new(App {
            engine: Engine::new(dirs, if s.threads == 0 { engine::default_threads() } else { s.threads }),
            store,
            bus: Bus::default(),
            settings: RwLock::new(s),
            windowed: AtomicBool::new(windowed),
            ui: Mutex::new(None),
            jobs: Mutex::new(Vec::new()),
            more_jobs: Condvar::new(),
            live: Mutex::new(None),
            downloads: Mutex::new(Vec::new()),
        });
        for mut d in app.store.unfinished() {
            if d.title.is_empty() {
                d.title = title_of(&d);
            }
            if app.store.save(&d).is_ok() {
                let lang = if d.lang.is_empty() { app.settings.read().unwrap().lang.clone() } else { d.lang.clone() };
                app.queue(d.audio.clone().into(), &lang, &d.id, true);
            }
        }
        let a = app.clone();
        std::thread::Builder::new().name("files".into()).stack_size(8 << 20).spawn(move || a.work()).expect("thread");
        app
    }

    pub fn ask_ui(&self, u: Ui) {
        if let Some(f) = &*self.ui.lock().unwrap() {
            f(u)
        }
    }

    /// Opens a dialog in the window and waits for the answer.
    pub fn dialog(&self, make: impl FnOnce(Sender<Vec<PathBuf>>) -> Ui) -> Vec<PathBuf> {
        let (tx, rx) = std::sync::mpsc::channel();
        self.ask_ui(make(tx));
        rx.recv().unwrap_or_default()
    }

    pub fn state(&self) -> Value {
        json!({
            "version": env!("CARGO_PKG_VERSION"),
            "windowed": self.windowed.load(Relaxed),
            "settings": *self.settings.read().unwrap(),
            "threads": engine::default_threads(),
            "hotkeys": cfg!(windows),
            "cores": std::thread::available_parallelism().map_or(1, |n| n.get()),
            "data": self.store.dir.display().to_string(),
            "formats": crate::decode::EXTENSIONS,
            "packs": self.packs_json(),
            "jobs": *self.jobs.lock().unwrap(),
            "live": self.live.lock().unwrap().as_ref().map(|l| l.state.clone()),
            "docs": self.store.list(""),
            "next": self.bus.last(),
        })
    }

    pub fn set_settings(&self, v: &Value) -> Result<(), String> {
        let mut all = serde_json::to_value(&*self.settings.read().unwrap()).map_err(|e| e.to_string())?;
        for (k, x) in v.as_object().ok_or("bad settings")? {
            all[k] = x.clone();
        }
        let mut s: Settings = serde_json::from_value(all).map_err(|e| format!("bad settings: {e}"))?;
        s.beam = s.beam.clamp(1, 16);
        s.threads = s.threads.min(64);
        s.font = s.font.clamp(12, 32);
        self.engine.set_threads(if s.threads == 0 { engine::default_threads() } else { s.threads });
        self.store.save_settings(&s)?;
        *self.settings.write().unwrap() = s;
        self.ask_ui(Ui::Settings);
        Ok(())
    }

    fn docs_changed(&self) {
        self.bus.send("docs", Value::Null);
    }

    // ---- files

    pub fn add_files(&self, paths: Vec<PathBuf>, lang: Option<String>) -> usize {
        let lang = lang.filter(|l| !l.is_empty()).unwrap_or_else(|| self.settings.read().unwrap().lang.clone());
        let files = crate::decode::expand(paths);
        let n = files.len();
        for p in files {
            self.queue(p, &lang, "", false);
        }
        n
    }

    fn queue(&self, path: PathBuf, lang: &str, doc: &str, refine: bool) {
        let name = path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
        let job = Job { id: self.store.new_id(), path: path.display().to_string(), name, lang: lang.into(), doc: doc.into(), refine, state: "queued", progress: 0.0, error: String::new(), cancel: Default::default() };
        self.jobs.lock().unwrap().push(job);
        self.more_jobs.notify_all();
        self.jobs_changed();
    }

    /// Transcribes the audio of a transcript again, maybe in another language.
    pub fn again(&self, id: &str, lang: &str) -> Result<(), String> {
        let d = self.store.load(id)?;
        if !Path::new(&d.audio).is_file() {
            return Err("audio-gone".into());
        }
        self.queue(d.audio.into(), lang, id, false);
        Ok(())
    }

    pub fn cancel_job(&self, id: &str) {
        for j in self.jobs.lock().unwrap().iter_mut().filter(|j| j.id == id) {
            j.cancel.store(true, Relaxed);
            if j.state == "queued" {
                j.state = "cancelled";
            }
        }
        self.jobs_changed();
    }

    pub fn retry_job(&self, id: &str) {
        for j in self.jobs.lock().unwrap().iter_mut().filter(|j| j.id == id && matches!(j.state, "failed" | "cancelled")) {
            (j.state, j.progress, j.error, j.cancel) = ("queued", 0.0, String::new(), Default::default());
        }
        self.more_jobs.notify_all();
        self.jobs_changed();
    }

    pub fn clear_jobs(&self) {
        self.jobs.lock().unwrap().retain(|j| matches!(j.state, "queued" | "running"));
        self.jobs_changed();
    }

    fn jobs_changed(&self) {
        let v = json!(*self.jobs.lock().unwrap());
        self.bus.send("jobs", v);
    }

    fn edit_job(&self, id: &str, f: impl FnOnce(&mut Job)) {
        if let Some(j) = self.jobs.lock().unwrap().iter_mut().find(|j| j.id == id) {
            f(j)
        }
        self.jobs_changed();
    }

    fn work(&self) {
        loop {
            let job = {
                let mut jobs = self.jobs.lock().unwrap();
                loop {
                    if let Some(j) = jobs.iter_mut().find(|j| j.state == "queued") {
                        j.state = "running";
                        break j.clone();
                    }
                    jobs = self.more_jobs.wait(jobs).unwrap();
                }
            };
            self.jobs_changed();
            // a decoder tripping over a broken file must not take the queue with it
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run_job(&job))).unwrap_or_else(|_| Err("this file could not be read".into()));
            self.edit_job(&job.id, |j| match r {
                Ok(doc) => (j.state, j.progress, j.doc) = ("done", 1.0, doc),
                Err(_) if j.cancel.load(Relaxed) => j.state = "cancelled",
                Err(e) => (j.state, j.error) = ("failed", e),
            });
            self.docs_changed();
        }
    }

    fn run_job(&self, job: &Job) -> Result<String, String> {
        let s = self.settings.read().unwrap().clone();
        let path = Path::new(&job.path);
        let began = Instant::now();
        let mut src = crate::decode::open(path)?;
        let o = Opts { lang: job.lang.clone(), beam: s.beam, vocab: s.words.clone(), paragraphs: s.paragraphs };
        let mut last = Instant::now() - Duration::from_secs(1);
        let h = self.engine.transcribe(src.as_mut(), &o, &job.cancel, &mut |words, p, lang| {
            if last.elapsed() > Duration::from_millis(150) {
                last = Instant::now();
                self.edit_job(&job.id, |j| j.progress = p);
            }
            if !words.is_empty() && !job.refine {
                self.bus.send("heard", json!({"job": job.id, "lang": lang, "text": text_of(words)}));
            }
        })?;
        let segments = doc::segments(&h.words);
        let took = began.elapsed().as_secs_f64();
        let mut d = if job.doc.is_empty() {
            let title = path.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
            Doc { id: self.store.new_id(), title, created: now_ms(), kind: "file".into(), audio: job.path.clone(), ..Default::default() }
        } else {
            self.store.load(&job.doc)?
        };
        if job.refine && (d.edited || segments.is_empty()) {
            if std::mem::take(&mut d.open) {
                self.store.save(&d)?; // gone over, nothing to add
            }
            return Ok(d.id); // what the user corrected meanwhile stays
        }
        let named = d.kind == "live" && d.title == title_of(&d); // still called after its first words
        (d.lang, d.sure, d.pack, d.duration, d.took, d.segments, d.edited, d.open) = (h.lang, if job.refine { d.sure.or(h.sure) } else { h.sure }, h.pack, h.duration, took, segments, false, false);
        if named {
            d.title = title_of(&d);
        }
        if job.refine && !s.keep_audio && self.store.owns(&d.audio) {
            let _ = std::fs::remove_file(std::mem::take(&mut d.audio));
        }
        self.store.save(&d)?;
        self.bus.send("doc", json!({"id": d.id}));
        if d.kind == "file" {
            for f in &s.auto_export {
                let to = path.with_extension(doc::extension(f));
                if to != path && !to.exists() {
                    if let Err(e) = d.export(f).and_then(|b| write_whole(&to, &b)) {
                        self.bus.send("problem", json!({"text": e}));
                    }
                }
            }
        }
        Ok(d.id)
    }

    // ---- transcripts

    pub fn save_doc(&self, v: &Value) -> Result<Doc, String> {
        let mut d = self.store.load(v["id"].as_str().unwrap_or(""))?;
        if let Some(t) = v["title"].as_str() {
            d.title = t.trim().to_string();
        }
        if v["segments"].is_array() {
            let mut new: Vec<Segment> = serde_json::from_value(v["segments"].clone()).map_err(|e| format!("bad transcript: {e}"))?;
            new.iter_mut().for_each(Segment::retime);
            new.retain(|s| !s.text.is_empty());
            if new != d.segments {
                (d.segments, d.edited) = (new, true);
            }
        }
        self.store.save(&d)?;
        self.docs_changed();
        Ok(d)
    }

    pub fn delete_doc(&self, id: &str) -> Result<(), String> {
        self.store.trash(id)?;
        self.docs_changed();
        Ok(())
    }

    pub fn restore_doc(&self, id: &str) -> Result<(), String> {
        self.store.restore(id)?;
        self.docs_changed();
        Ok(())
    }

    /// Saves transcripts where the user chooses. Returns the last file, or "" when they changed their mind.
    pub fn export(&self, ids: &[String], fmt: &str) -> Result<String, String> {
        let ext = doc::extension(fmt).to_string();
        let docs = ids.iter().map(|i| self.store.load(i)).collect::<Result<Vec<Doc>, _>>()?;
        if let [d] = &docs[..] {
            let Some(p) = self.dialog(|reply| Ui::SaveAs { name: file_name(&d.title), ext: ext.clone(), reply }).pop() else { return Ok(String::new()) };
            write_whole(&p, &d.export(fmt)?)?;
            return Ok(p.display().to_string());
        }
        let Some(dir) = self.dialog(Ui::PickFolder).pop() else { return Ok(String::new()) };
        for d in &docs {
            let name = file_name(&d.title);
            let to = (1..).map(|n| dir.join(if n == 1 { format!("{name}.{ext}") } else { format!("{name} ({n}).{ext}") })).find(|p| !p.exists()).unwrap();
            write_whole(&to, &d.export(fmt)?)?;
        }
        Ok(dir.display().to_string())
    }

    // ---- live

    pub fn live_start(self: &Arc<App>) -> Result<(), String> {
        let mut live = self.live.lock().unwrap();
        if live.is_some() {
            return Ok(());
        }
        if self.engine.langs().is_empty() {
            return Err("no-packs".into());
        }
        let ctl = Arc::new(AtomicU8::new(RUN));
        let done = Arc::new((Mutex::new(false), Condvar::new()));
        let state = json!({"state": "starting"});
        *live = Some(Live { ctl: ctl.clone(), done: done.clone(), state: state.clone() });
        drop(live);
        self.bus.send("live", state);
        let app = self.clone();
        let run = move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| app.listen(&ctl))).unwrap_or_else(|_| Err("the recording stopped because of an internal error".into()));
            *app.live.lock().unwrap() = None;
            match r {
                Ok(doc) => app.bus.send("live", json!({"state": "stopped", "doc": doc})),
                Err(e) => app.bus.send("live", json!({"state": "stopped", "error": e})),
            }
            app.docs_changed();
            *done.0.lock().unwrap() = true;
            done.1.notify_all();
        };
        std::thread::Builder::new().name("live".into()).stack_size(8 << 20).spawn(run).map(|_| ()).map_err(|e| e.to_string())
    }

    fn live_ctl(&self, to: u8) {
        if let Some(l) = &*self.live.lock().unwrap() {
            if l.ctl.load(Relaxed) != STOP {
                l.ctl.store(to, Relaxed);
            }
        }
    }

    pub fn live_stop(&self) {
        self.live_ctl(STOP)
    }

    pub fn live_pause(&self, on: bool) {
        self.live_ctl(if on { PAUSE } else { RUN })
    }

    pub fn is_live(&self) -> bool {
        self.live.lock().unwrap().is_some()
    }

    /// Whether anything would be lost by quitting now.
    pub fn busy(&self) -> bool {
        self.is_live() || self.jobs.lock().unwrap().iter().any(|j| matches!(j.state, "queued" | "running")) || !self.downloads.lock().unwrap().is_empty()
    }

    /// Ends a running recording and waits until it is saved.
    pub fn close(&self) {
        let done = self.live.lock().unwrap().as_ref().map(|l| l.done.clone());
        self.live_stop();
        if let Some(d) = done {
            let _ = d.1.wait_timeout_while(d.0.lock().unwrap(), Duration::from_secs(20), |done| !*done);
        }
    }

    fn live_state(&self, v: Value) {
        if let Some(l) = &mut *self.live.lock().unwrap() {
            l.state = v.clone();
        }
        self.bus.send("live", v);
    }

    /// One recording, from the first sound to the saved transcript. Returns its id ("" when nothing was said).
    fn listen(&self, ctl: &AtomicU8) -> Result<String, String> {
        let s = self.settings.read().unwrap().clone();
        let open = || Input::open(&s.source, &s.mic, &s.system);
        let mut input = open()?;
        let created = now_ms();
        let id = self.store.new_id();
        let wav_path = self.store.dir.join("recordings").join(format!("{id}.wav"));
        let _lock = self.store.recording_lock(); // so that a second copy of the program leaves this one alone
        let mut wav = Wav::create(&wav_path).map_err(|e| format!("cannot save the recording: {e}"))?;
        let mut d = Doc { id: id.clone(), title: String::new(), created, kind: "live".into(), audio: wav_path.display().to_string(), open: true, ..Default::default() };

        let mut fresh: Vec<f32> = Vec::new(); // recorded, not recognized yet
        let mut total = 0usize;
        let mut lang = if s.lang == "auto" { None } else { Some((s.lang.clone(), None)) };
        let mut tried = 0usize;
        let models = std::cell::OnceCell::new(); // outlives the session, which borrows from it
        let mut session: Option<Session> = None;
        let mut words: Vec<Word> = Vec::new();
        let mut shown = 0usize;
        let (mut paused, mut saved, mut level_at) = (false, Instant::now(), Instant::now());
        let (mut trouble, mut closed) = (0, false);
        let show = |state: &str, lang: &Option<(String, Option<f32>)>| self.live_state(json!({"state": state, "id": id, "lang": lang.as_ref().map(|l| &l.0), "sure": lang.as_ref().and_then(|l| l.1), "source": s.source}));
        show(if lang.is_some() { "listening" } else { "detecting" }, &lang);

        loop {
            let c = ctl.load(Relaxed);
            let stopping = c == STOP;
            let x = if closed { Ok(Vec::new()) } else { input.read() };
            closed = stopping;
            let x = match x {
                Ok(x) => {
                    if !x.is_empty() {
                        trouble = 0;
                    }
                    x
                }
                Err(e) => {
                    // unplugged, or the default device changed: go on with what there is now
                    trouble += 1;
                    std::thread::sleep(Duration::from_millis(400));
                    match open() {
                        Ok(i) => input = i,
                        Err(_) if trouble < 8 => {}
                        Err(_) => {
                            self.bus.send("problem", json!({"text": e}));
                            ctl.store(STOP, Relaxed);
                        }
                    }
                    Vec::new()
                }
            };
            if (c == PAUSE) != paused && !stopping {
                paused = c == PAUSE;
                show(if paused { "paused" } else if session.is_some() { "listening" } else { "detecting" }, &lang);
            }
            if !paused && !x.is_empty() {
                wav.write(&x).map_err(|e| format!("cannot save the recording: {e}"))?;
                total += x.len();
                fresh.extend_from_slice(&x);
            }
            if level_at.elapsed() > Duration::from_millis(60) {
                level_at = Instant::now();
                let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                self.bus.send("level", json!({"v": if paused { 0.0 } else { peak }, "t": total as f64 / OUT_RATE as f64}));
            }

            if lang.is_none() && (fresh.len() > tried + OUT_RATE as usize || stopping) && fresh.len() > 2 * OUT_RATE as usize {
                tried = fresh.len();
                let speech = self.engine.speech_secs(&fresh)?;
                if speech > 2.5 || speech > 0.8 && fresh.len() > 8 * OUT_RATE as usize || stopping && speech > 0.2 {
                    lang = self.engine.detect(&fresh)?.map(|(l, p)| (l, Some(p)));
                }
            }
            if session.is_none() && let Some((l, _)) = &lang {
                let m = match models.get() {
                    Some(m) => m,
                    None => models.get_or_init({
                        let m = self.engine.for_lang(l)?;
                        || m
                    }),
                };
                d.pack = m.1.clone();
                let clock = Instant::now();
                let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
                let opt = tinyasr::Options { clock: Some(Box::new(move || clock.elapsed().as_secs_f64())), beam: s.beam, low_cpu: cores <= 2, ..Default::default() };
                let mut new = Session::new(&m.0, l, opt)?;
                let vocab: Vec<&str> = s.words.iter().map(String::as_str).filter(|w| !w.trim().is_empty()).collect();
                new.set_context_phrases(&vocab, 0.0);
                d.lang = new.lang().to_string();
                session = Some(new);
                if !paused {
                    show("listening", &lang);
                }
            }

            if let Some(ses) = &mut session {
                let mut events = Vec::new();
                // in short steps, so that a stop is heard soon
                let n = fresh.len().min(OUT_RATE as usize);
                if n > 0 {
                    events.extend(ses.push(&fresh[..n]));
                    fresh.drain(..n);
                }
                if stopping && fresh.is_empty() {
                    events.extend(ses.finish());
                }
                for e in events {
                    match e {
                        Event::Commit(w) => {
                            if s.type_text {
                                type_out(&w);
                            }
                            words.extend(w);
                            let segs = doc::segments(&words);
                            // the last sentence shown may have grown
                            let from = shown.min(segs.len()).saturating_sub(1);
                            shown = segs.len();
                            self.bus.send("commit", json!({"from": from, "segments": segs[from..].iter().map(|s| json!({"start": s.start, "text": s.text, "para": s.para})).collect::<Vec<_>>()}));
                            d.segments = segs;
                        }
                        Event::Replace(w) => words = w,
                        Event::Partial { open, tail } => self.bus.send("partial", json!({"open": text_of(&open), "tail": text_of(&tail)})),
                        Event::Eou { .. } => {}
                    }
                }
            }
            if stopping && (session.is_none() || fresh.is_empty()) {
                break;
            }
            if saved.elapsed() > Duration::from_secs(10) && !d.segments.is_empty() {
                saved = Instant::now();
                d.duration = total as f64 / OUT_RATE as f64;
                d.title = title_of(&d);
                self.store.save(&d)?;
            }
            if fresh.is_empty() || session.is_none() {
                std::thread::sleep(Duration::from_millis(40));
            }
        }
        drop(session);
        drop(input);
        let _ = wav.mark();
        drop(wav);
        if !s.paragraphs {
            words.retain(|w| !is_break(w));
        }
        d.segments = doc::segments(&words);
        d.sure = lang.as_ref().and_then(|l| l.1);
        d.duration = total as f64 / OUT_RATE as f64;
        if d.segments.is_empty() && (lang.is_none() || d.duration < 1.0) {
            let _ = std::fs::remove_file(&wav_path);
            return Ok(String::new()); // no speech
        }
        d.open = false;
        d.title = title_of(&d);
        if !s.keep_audio && !s.refine {
            let _ = std::fs::remove_file(&wav_path);
            d.audio = String::new();
        }
        self.store.save(&d)?;
        if s.refine {
            self.queue(wav_path, &d.lang, &id, true);
        }
        Ok(id)
    }

    // ---- language packs

    pub fn packs_json(&self) -> Value {
        let have = self.engine.packs();
        let loading = self.downloads.lock().unwrap();
        let langs = |l: &[String]| l.iter().map(|c| { let n = packs::lang_name(c); json!({"code": c, "en": n[0], "own": n[1], "rtl": doc::is_rtl(c)}) }).collect::<Vec<_>>();
        let mut out: Vec<Value> = have
            .iter()
            .map(|p| json!({"id": p.id, "size": p.size, "langs": langs(&p.langs), "state": match &p.origin { Origin::Bundle { own: true, .. } => "built-in", Origin::Bundle { .. } => "beside", Origin::File(_) => "installed" }}))
            .collect();
        for c in packs::catalog().packs.iter().filter(|c| !have.iter().any(|p| p.id == c.id)) {
            let l = loading.iter().find(|(id, _, _)| *id == c.id);
            out.push(json!({"id": c.id, "size": c.size, "langs": langs(&c.langs), "state": if l.is_some() { "loading" } else { "available" }, "progress": l.map(|l| l.1)}));
        }
        json!(out)
    }

    fn packs_changed(&self) {
        self.bus.send("packs", self.packs_json());
    }

    fn models_dir(&self) -> PathBuf {
        self.store.dir.join("models")
    }

    pub fn pack_download(self: &Arc<App>, id: &str) -> Result<(), String> {
        let c = packs::catalog().packs.iter().find(|c| c.id == id).ok_or("no such pack")?.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut l = self.downloads.lock().unwrap();
            if l.iter().any(|(i, _, _)| i == id) {
                return Ok(());
            }
            l.push((id.into(), 0.0, cancel.clone()));
        }
        self.packs_changed();
        let app = self.clone();
        std::thread::spawn(move || {
            let part = app.models_dir().join(format!("{}.part", c.id));
            let mut last = Instant::now();
            let r = packs::download(&c, &part, &cancel, &mut |n, _| {
                if last.elapsed() > Duration::from_millis(200) {
                    last = Instant::now();
                    if let Some(l) = app.downloads.lock().unwrap().iter_mut().find(|l| l.0 == c.id) {
                        l.1 = (n as f32 / c.size.max(1) as f32).min(1.0);
                    }
                    app.packs_changed();
                }
            })
            .and_then(|()| app.install(&part, &c.id, &cancel));
            let _ = std::fs::remove_file(&part);
            app.downloads.lock().unwrap().retain(|l| l.0 != c.id);
            if let (Err(e), false) = (r, cancel.load(Relaxed)) {
                app.bus.send("problem", json!({"text": e}));
            }
            app.packs_changed();
        });
        Ok(())
    }

    pub fn pack_cancel(&self, id: &str) {
        self.downloads.lock().unwrap().iter().filter(|l| l.0 == id).for_each(|l| l.2.store(true, Relaxed));
    }

    /// Tries the model, then puts the file in place.
    fn install(&self, part: &Path, id: &str, cancel: &AtomicBool) -> Result<(), String> {
        let langs = crate::cli::codes(&packs::gunzip(std::fs::read(part).map_err(|e| e.to_string())?)?)?;
        if cancel.load(Relaxed) {
            return Err("cancelled".into());
        }
        packs::install(part, &self.models_dir(), id, &langs)?;
        self.engine.rescan();
        Ok(())
    }

    pub fn pack_import(&self, files: Vec<PathBuf>) -> Result<(), String> {
        for f in files {
            let id = packs::file_id(&f).ok_or("choose a .tzf.gz file")?;
            let part = self.models_dir().join(format!("{id}.part"));
            std::fs::copy(&f, &part).map_err(|e| e.to_string())?;
            let r = self.install(&part, &id, &AtomicBool::new(false));
            let _ = std::fs::remove_file(&part);
            r?;
        }
        self.packs_changed();
        Ok(())
    }

    pub fn pack_delete(&self, id: &str) -> Result<(), String> {
        if let Some(p) = self.engine.packs().into_iter().find(|p| p.id == id) {
            if let Origin::File(f) = p.origin {
                std::fs::remove_file(&f).map_err(|e| e.to_string())?;
                let _ = std::fs::remove_file(f.with_file_name(format!("{id}.langs")));
            }
        }
        self.engine.rescan();
        self.packs_changed();
        Ok(())
    }
}

/// Words as running text, without the paragraph breaks.
fn text_of(words: &[Word]) -> String {
    let w: Vec<W> = words.iter().filter(|w| !is_break(w)).map(|w| W(if w.join { format!("\u{2060}{}", w.text.trim()) } else { w.text.trim().to_string() }, w.start, w.end)).collect();
    doc::join(&w)
}

/// A recording is called after its first words.
fn title_of(d: &Doc) -> String {
    let t = d.segments.first().map_or("", |s| s.text.as_str());
    let mut out = String::new();
    for w in t.split(' ') {
        if out.chars().count() + w.chars().count() > 48 {
            out.push('…');
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out.trim_end_matches(['.', ',', '،']).to_string()
}

/// A title as a file name Windows accepts.
pub fn file_name(t: &str) -> String {
    let s: String = t.chars().map(|c| if c.is_control() || "<>:\"/\\|?*".contains(c) { ' ' } else { c }).take(100).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim_end_matches(['.', ' ']);
    if s.is_empty() { "transcript".into() } else { s.into() }
}

fn type_out(words: &[Word]) {
    #[cfg(windows)]
    crate::win::type_text(&(text_of(words) + " "));
    #[cfg(not(windows))]
    let _ = words;
}
