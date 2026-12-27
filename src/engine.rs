//! The tinyasr models: loaded when first needed, shared by the live session and the file queue.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex, RwLock};

use tinyasr::{Files, Models, Transcription, Word};

use crate::decode::Source;
use crate::packs::{self, Pack, base};
use crate::resample::OUT_RATE;

const VAD: &[u8] = include_bytes!("../assets/silero_vad.onnx.gz");
const LID: &[u8] = include_bytes!("../assets/tinylid.bin.gz");
const PARA: &[u8] = include_bytes!("../assets/tinypar.tpar.gz");

/// Which pack recognizes a language best when several have it: measured on FLEURS (see docs/ACCURACY.md).
const PREFER: &[(&str, &[&str])] = &[("en", &["en-ru-uk", "en-fa", "en-es-it-pt"]), ("fa", &["fa", "en-fa"]), ("bn", &["bn"])];

pub struct Engine {
    packs: RwLock<Vec<Pack>>,
    dirs: Vec<PathBuf>,
    loaded: Mutex<Vec<(String, Arc<Models>)>>, // last used first
    lid: Mutex<Option<Arc<tinyasr::lid::Model>>>,
    threads: AtomicUsize,
}

pub struct Opts {
    /// A language code, or "auto".
    pub lang: String,
    pub beam: usize,
    pub vocab: Vec<String>,
    pub paragraphs: bool,
}

pub struct Heard {
    pub words: Vec<Word>,
    pub lang: String,
    /// How sure the language detection was; None when the language was given.
    pub sure: Option<f32>,
    pub pack: String,
    pub duration: f64,
}

pub fn default_threads() -> usize {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get());
    // the steps wait for their slowest part, so one thread per physical core
    (n / 2).max(2).min(n).min(8)
}

impl Engine {
    pub fn new(dirs: Vec<PathBuf>, threads: usize) -> Engine {
        let packs = RwLock::new(packs::scan(&dirs));
        Engine { packs, dirs, loaded: Mutex::new(Vec::new()), lid: Mutex::new(None), threads: AtomicUsize::new(threads.max(1)) }
    }

    pub fn packs(&self) -> Vec<Pack> {
        self.packs.read().unwrap().clone()
    }

    pub fn rescan(&self) {
        let new = packs::scan(&self.dirs);
        self.loaded.lock().unwrap().retain(|(id, _)| new.iter().any(|p| p.id == *id));
        *self.packs.write().unwrap() = new;
    }

    pub fn set_threads(&self, n: usize) {
        if self.threads.swap(n.max(1), Relaxed) != n.max(1) {
            self.loaded.lock().unwrap().clear(); // running work keeps its own copy until it ends
            *self.lid.lock().unwrap() = None;
        }
    }

    /// The codes that can be recognized now, each once.
    pub fn langs(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for l in self.packs.read().unwrap().iter().flat_map(|p| &p.langs) {
            if !v.contains(l) {
                v.push(l.clone())
            }
        }
        v
    }

    fn pack_for(&self, lang: &str) -> Result<Pack, String> {
        let packs = self.packs.read().unwrap();
        let has: Vec<&Pack> = {
            let exact: Vec<&Pack> = packs.iter().filter(|p| p.langs.iter().any(|l| l.eq_ignore_ascii_case(lang))).collect();
            if exact.is_empty() { packs.iter().filter(|p| p.langs.iter().any(|l| base(l).eq_ignore_ascii_case(base(lang)))).collect() } else { exact }
        };
        let order = PREFER.iter().find(|(l, _)| *l == lang).map_or(&[][..], |(_, o)| o);
        let best = has.iter().min_by_key(|p| order.iter().position(|o| *o == p.id).unwrap_or(usize::MAX));
        best.map(|p| (*p).clone()).ok_or_else(|| format!("no language pack for {} is installed", packs::lang_name(lang)[0]))
    }

    fn models(&self, pack: &Pack) -> Result<Arc<Models>, String> {
        let mut loaded = self.loaded.lock().unwrap();
        if let Some(k) = loaded.iter().position(|(id, _)| *id == pack.id) {
            let m = loaded.remove(k);
            loaded.insert(0, m);
        } else {
            let m = load(&pack.read()?, self.threads.load(Relaxed))?;
            loaded.insert(0, (pack.id.clone(), Arc::new(m)));
            loaded.truncate(2); // about 46 MB each
        }
        Ok(loaded[0].1.clone())
    }

    /// The models for a language, and the pack they are from.
    pub fn for_lang(&self, lang: &str) -> Result<(Arc<Models>, String), String> {
        let p = self.pack_for(lang)?;
        Ok((self.models(&p)?, p.id))
    }

    fn lid(&self) -> Result<Arc<tinyasr::lid::Model>, String> {
        let mut l = self.lid.lock().unwrap();
        if l.is_none() {
            let mut m = tinyasr::lid::Model::from_bytes(&packs::gunzip(LID.to_vec())?)?;
            m.set_vad(&packs::gunzip(VAD.to_vec())?)?;
            m.set_threads(self.threads.load(Relaxed));
            *l = Some(Arc::new(m));
        }
        Ok(l.clone().unwrap())
    }

    /// Seconds of speech in some audio.
    pub fn speech_secs(&self, pcm: &[f32]) -> Result<f32, String> {
        Ok(self.lid()?.speech(pcm).map_or(0.0, |s| s.len() as f32 / OUT_RATE as f32))
    }

    /// Which installed language is spoken, and how sure that is. None without speech.
    pub fn detect(&self, pcm: &[f32]) -> Result<Option<(String, f32)>, String> {
        let langs = self.langs();
        if langs.is_empty() {
            return Err("no language pack is installed".into());
        }
        let c: Vec<&str> = langs.iter().map(String::as_str).collect();
        Ok(self.lid()?.detect(pcm, &c))
    }

    /// Recognizes a whole recording. `on` gets the new words, how far it is (0..1) and the language; `cancel` stops it.
    pub fn transcribe(&self, src: &mut dyn Source, o: &Opts, cancel: &AtomicBool, on: &mut dyn FnMut(&[Word], f32, &str)) -> Result<Heard, String> {
        let mut first = Vec::new();
        let (lang, sure) = if o.lang == "auto" {
            while first.len() < 60 * OUT_RATE as usize {
                match src.next()? {
                    Some(x) => first.extend(x),
                    None => break,
                }
                if cancel.load(Relaxed) {
                    return Err("cancelled".into());
                }
            }
            match self.detect(&first)? {
                Some((l, p)) => (l, Some(p)),
                None => (self.langs().swap_remove(0), Some(0.0)),
            }
        } else {
            (o.lang.clone(), None)
        };
        let (m, pack) = self.for_lang(&lang)?;
        let mut t = Transcription::new(&m, &lang, o.beam)?;
        let vocab: Vec<&str> = o.vocab.iter().map(String::as_str).filter(|s| !s.trim().is_empty()).collect();
        t.set_context_phrases(&vocab, 0.0);
        let lang = t.lang().to_string();
        on(&[], 0.0, &lang);
        let (mut words, mut ended, mut total) = (Vec::new(), false, first.len());
        t.push(&first);
        drop(first);
        loop {
            if cancel.load(Relaxed) {
                return Err("cancelled".into());
            }
            while let Some(mut w) = t.next() {
                if !o.paragraphs {
                    w.retain(|w| !is_break(w));
                }
                let done = match src.duration() {
                    Some(d) if d > 0.0 => t.position() / d as f32,
                    _ => src.read_fraction(),
                };
                on(&w, done.clamp(0.0, 0.999), &lang);
                words.extend(w);
                if cancel.load(Relaxed) {
                    return Err("cancelled".into());
                }
            }
            if ended {
                break;
            }
            match src.next()? {
                Some(x) => {
                    total += x.len();
                    t.push(&x)
                }
                None => {
                    t.finish();
                    ended = true;
                }
            }
        }
        Ok(Heard { words, lang, sure, pack, duration: total as f64 / OUT_RATE as f64 })
    }
}

/// A line or paragraph break among the words.
pub fn is_break(w: &Word) -> bool {
    !w.text.is_empty() && w.text.chars().all(|c| c == '\n')
}

/// Models from the bytes of an unzipped pack.
pub fn load(asr: &[u8], threads: usize) -> Result<Models, String> {
    let mut m = Models::load(Files { asr, vad: &packs::gunzip(VAD.to_vec())? }).map_err(|e| format!("this language pack cannot be used: {e}"))?;
    m.set_para(Some(&packs::gunzip(PARA.to_vec())?))?;
    m.set_threads(threads);
    Ok(m)
}
