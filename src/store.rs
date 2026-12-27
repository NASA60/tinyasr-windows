//! Everything the app keeps, in one folder: settings, transcripts (one JSON file each), recordings and language packs.

use std::collections::BTreeMap;
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::doc::Doc;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// Language of the window: "en", "fa", or "" for Windows' own.
    pub ui: String,
    /// "system", "light" or "dark"
    pub theme: String,
    /// Language spoken: a code or "auto".
    pub lang: String,
    /// "mic", "system" or "both"
    pub source: String,
    pub mic: String,
    pub system: String,
    pub beam: usize,
    /// 0: as many as suit this computer
    pub threads: usize,
    pub paragraphs: bool,
    /// Transcribe a recording once more, as a whole, when it ends.
    pub refine: bool,
    pub keep_audio: bool,
    /// Names and terms to expect.
    pub words: Vec<String>,
    pub hotkey: String,
    pub hotkey_on: bool,
    /// Type what is recognized into the window in front.
    pub type_text: bool,
    pub on_top: bool,
    /// Formats written next to every transcribed file.
    pub auto_export: Vec<String>,
    pub font: u32,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            ui: String::new(),
            theme: "system".into(),
            lang: "auto".into(),
            source: "mic".into(),
            mic: String::new(),
            system: String::new(),
            beam: 4,
            threads: 0,
            paragraphs: true,
            refine: true,
            keep_audio: true,
            words: Vec::new(),
            hotkey: "Ctrl+Alt+R".into(),
            hotkey_on: true,
            type_text: false,
            on_top: false,
            auto_export: Vec::new(),
            font: 17,
        }
    }
}

struct Entry {
    meta: Value,
    text: String, // for searching
}

pub struct Store {
    pub dir: PathBuf,
    index: Mutex<BTreeMap<String, Entry>>,
}

/// The folder next to the program, so that it can be carried along; where that can't be written, the user's own.
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("TASR_DATA") {
        return d.into();
    }
    let near = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("TinyASR-Data")));
    if let Some(d) = near {
        let probe = d.join(".write-test");
        if std::fs::create_dir_all(&d).is_ok() && std::fs::write(&probe, b"").is_ok() {
            let _ = std::fs::remove_file(probe);
            return d;
        }
    }
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("TinyASR")
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Replaces a file only once the new one is whole.
pub fn write_whole(path: &Path, b: &[u8]) -> Result<(), String> {
    let part = path.with_extension("tmp");
    std::fs::write(&part, b).and_then(|_| std::fs::rename(&part, path)).map_err(|e| format!("cannot save {}: {e}", path.display()))
}

/// Letters as people type them in a search: one form of Arabic / Persian letters, no half-spaces.
fn fold(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '\u{200c}' && *c != '\u{2060}' && !('\u{64b}'..='\u{652}').contains(c))
        .flat_map(|c| match c {
            'ي' | 'ى' => 'ی',
            'ك' => 'ک',
            'أ' | 'إ' | 'آ' => 'ا',
            c => c,
        }
        .to_lowercase())
        .collect()
}

fn good_id(id: &str) -> bool {
    !id.is_empty() && id.len() < 40 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn entry(d: &Doc) -> Entry {
    let text: String = d.segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join(" ");
    let preview: String = text.chars().take(140).collect();
    Entry {
        meta: json!({"id": d.id, "title": d.title, "created": d.created, "kind": d.kind, "lang": d.lang, "duration": d.duration, "preview": preview, "open": d.open}),
        text: fold(&format!("{} {text}", d.title)),
    }
}

impl Store {
    pub fn open(dir: PathBuf) -> Result<Store, String> {
        for d in ["transcripts", "recordings", "models", "trash"] {
            std::fs::create_dir_all(dir.join(d)).map_err(|e| format!("cannot use the folder {}: {e}", dir.display()))?;
        }
        let s = Store { dir, index: Mutex::new(BTreeMap::new()) };
        s.empty_trash();
        for p in std::fs::read_dir(s.dir.join("transcripts")).into_iter().flatten().flatten().map(|e| e.path()) {
            if p.extension().is_some_and(|e| e == "json") {
                if let Some(d) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Doc>(&b).ok()).filter(|d| good_id(&d.id)) {
                    s.index.lock().unwrap().insert(d.id.clone(), entry(&d));
                }
            }
        }
        Ok(s)
    }

    /// Transcripts deleted more than a week ago go for good, with their recordings.
    fn empty_trash(&self) {
        for p in std::fs::read_dir(self.dir.join("trash")).into_iter().flatten().flatten().map(|e| e.path()) {
            let old = p.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > Duration::from_secs(7 * 86_400));
            if old {
                if let Some(d) = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice::<Doc>(&b).ok()) {
                    let recordings = self.dir.join("recordings");
                    if self.owns(&d.audio) {
                        let _ = std::fs::remove_file(&d.audio);
                        // files given by a web browser have a folder of their own
                        if let Some(own) = Path::new(&d.audio).parent().filter(|f| *f != recordings) {
                            let _ = std::fs::remove_dir(own);
                        }
                    }
                    let _ = std::fs::remove_file(recordings.join(format!("play-{}.wav", d.id)));
                }
                let _ = std::fs::remove_file(p);
            }
        }
    }

    /// Whether an audio file is one the app made.
    pub fn owns(&self, audio: &str) -> bool {
        !audio.is_empty() && Path::new(audio).starts_with(self.dir.join("recordings"))
    }

    pub fn settings(&self) -> Settings {
        std::fs::read(self.dir.join("settings.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save_settings(&self, s: &Settings) -> Result<(), String> {
        write_whole(&self.dir.join("settings.json"), &serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?)
    }

    pub fn new_id(&self) -> String {
        static N: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        format!("{:x}-{:x}", now_ms(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }

    /// Held while a recording runs, by whichever copy of the program is recording; a crash lets go of it.
    pub fn recording_lock(&self) -> Option<std::fs::File> {
        let f = std::fs::File::create(self.dir.join("recordings").join("lock")).ok()?;
        f.try_lock().ok().map(|()| f)
    }

    /// Recordings that a crash or a power cut left unfinished, with or without a transcript.
    pub fn unfinished(&self) -> Vec<Doc> {
        let Some(_lock) = self.recording_lock() else { return Vec::new() }; // being made right now
        let mut out = Vec::new();
        for p in std::fs::read_dir(self.dir.join("recordings")).into_iter().flatten().flatten().map(|e| e.path()) {
            let id = p.file_stem().map_or(String::new(), |s| s.to_string_lossy().into_owned());
            if p.extension().is_none_or(|e| e != "wav") || id.starts_with("play-") || !good_id(&id) || self.dir.join("trash").join(format!("{id}.json")).exists() {
                continue;
            }
            let d = match self.path(&id) {
                Ok(j) if j.exists() => self.load(&id).ok().filter(|d| d.open),
                _ => {
                    let created = id.split('-').next().and_then(|t| u64::from_str_radix(t, 16).ok()).unwrap_or_else(now_ms);
                    Some(Doc { id, created, kind: "live".into(), audio: p.display().to_string(), open: true, ..Default::default() })
                }
            };
            if let Some(mut d) = d {
                match Wav::repair(&p) {
                    Ok(secs) if secs >= 1.0 => d.duration = secs,
                    _ => continue,
                }
                out.push(d);
            }
        }
        out.sort_by_key(|d| d.created);
        out
    }

    fn path(&self, id: &str) -> Result<PathBuf, String> {
        if good_id(id) { Ok(self.dir.join("transcripts").join(format!("{id}.json"))) } else { Err("no such transcript".into()) }
    }

    pub fn save(&self, d: &Doc) -> Result<(), String> {
        write_whole(&self.path(&d.id)?, &serde_json::to_vec(d).map_err(|e| e.to_string())?)?;
        self.index.lock().unwrap().insert(d.id.clone(), entry(d));
        Ok(())
    }

    pub fn load(&self, id: &str) -> Result<Doc, String> {
        let b = std::fs::read(self.path(id)?).map_err(|_| "this transcript is gone".to_string())?;
        serde_json::from_slice(&b).map_err(|e| format!("damaged transcript: {e}"))
    }

    pub fn trash(&self, id: &str) -> Result<(), String> {
        let to = self.dir.join("trash").join(format!("{id}.json"));
        std::fs::rename(self.path(id)?, &to).map_err(|e| e.to_string())?;
        // the week starts now
        let _ = std::fs::File::options().write(true).open(&to).and_then(|f| f.set_modified(SystemTime::now()));
        self.index.lock().unwrap().remove(id);
        Ok(())
    }

    pub fn restore(&self, id: &str) -> Result<(), String> {
        let to = self.path(id)?;
        std::fs::rename(self.dir.join("trash").join(format!("{id}.json")), to).map_err(|e| e.to_string())?;
        let d = self.load(id)?;
        self.index.lock().unwrap().insert(id.into(), entry(&d));
        Ok(())
    }

    /// Newest first; `q`: words that must all occur.
    pub fn list(&self, q: &str) -> Vec<Value> {
        let q = fold(q);
        let words: Vec<&str> = q.split_whitespace().collect();
        let index = self.index.lock().unwrap();
        let mut v: Vec<Value> = index.values().filter(|e| words.iter().all(|w| e.text.contains(w))).map(|e| e.meta.clone()).collect();
        v.sort_by_key(|m| std::cmp::Reverse(m["created"].as_u64()));
        v
    }
}

/// A 16-bit 16 kHz mono WAV file that is valid at any time while it grows.
pub struct Wav {
    f: std::io::BufWriter<std::fs::File>,
    bytes: u32,
    marked: u32,
}

impl Wav {
    pub fn create(p: &Path) -> std::io::Result<Wav> {
        let mut w = Wav { f: std::io::BufWriter::new(std::fs::File::create(p)?), bytes: 0, marked: 0 };
        let mut h = Vec::from(*b"RIFF\0\0\0\0WAVEfmt ");
        h.extend_from_slice(&16u32.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes());
        h.extend_from_slice(&1u16.to_le_bytes());
        h.extend_from_slice(&16_000u32.to_le_bytes());
        h.extend_from_slice(&32_000u32.to_le_bytes());
        h.extend_from_slice(&2u16.to_le_bytes());
        h.extend_from_slice(&16u16.to_le_bytes());
        h.extend_from_slice(b"data\0\0\0\0");
        w.f.write_all(&h)?;
        w.mark()?;
        Ok(w)
    }

    pub fn write(&mut self, x: &[f32]) -> std::io::Result<()> {
        let b: Vec<u8> = x.iter().flat_map(|s| ((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()).collect();
        self.f.write_all(&b)?;
        self.bytes = self.bytes.saturating_add(b.len() as u32);
        if self.bytes - self.marked > 5 * 32_000 { self.mark() } else { Ok(()) }
    }

    /// Puts the real length into the header of a recording that was cut off. Returns its seconds.
    pub fn repair(p: &Path) -> std::io::Result<f64> {
        let mut f = std::fs::File::options().write(true).open(p)?;
        let bytes = (f.metadata()?.len().saturating_sub(44) & !1).min(u32::MAX as u64 - 36) as u32;
        f.seek(SeekFrom::Start(4))?;
        f.write_all(&(36 + bytes).to_le_bytes())?;
        f.seek(SeekFrom::Start(40))?;
        f.write_all(&bytes.to_le_bytes())?;
        Ok(bytes as f64 / 32_000.0)
    }

    /// Writes the length so far into the header.
    pub fn mark(&mut self) -> std::io::Result<()> {
        self.f.seek(SeekFrom::Start(4))?;
        self.f.write_all(&(36 + self.bytes).to_le_bytes())?;
        self.f.seek(SeekFrom::Start(40))?;
        self.f.write_all(&self.bytes.to_le_bytes())?;
        self.f.seek(SeekFrom::Start(44 + self.bytes as u64))?;
        self.marked = self.bytes;
        self.f.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::Segment;

    #[test]
    fn keeps_finds_and_restores() {
        let s = Store::open(std::env::temp_dir().join(format!("tasr-store-{}", std::process::id()))).unwrap();
        let d = Doc { id: s.new_id(), title: "Note".into(), created: 5, segments: vec![Segment { text: "كتاب‌های من".into(), ..Default::default() }], ..Default::default() };
        s.save(&d).unwrap();
        assert_eq!(s.list("کتابهای note").len(), 1); // other letter forms, no half-space, words in any order
        assert_eq!(s.list("missing").len(), 0);
        s.trash(&d.id).unwrap();
        assert!(s.list("").is_empty() && s.load(&d.id).is_err());
        s.restore(&d.id).unwrap();
        assert_eq!(s.load(&d.id).unwrap().segments, d.segments);
        assert!(s.load("../settings").is_err() && s.trash("..\\x").is_err());
        std::fs::remove_dir_all(&s.dir).unwrap();
    }

    #[test]
    fn recording_can_be_read_while_it_grows() {
        let p = std::env::temp_dir().join(format!("tasr-wav-{}.wav", std::process::id()));
        let mut w = Wav::create(&p).unwrap();
        for _ in 0..12 {
            w.write(&vec![0.25; 16_000]).unwrap();
        }
        let read = || {
            let (mut s, mut n) = (crate::decode::open(&p).unwrap(), 0);
            while let Some(x) = s.next().unwrap() {
                n += x.len();
            }
            n
        };
        assert!(read() >= 10 * 16_000);
        w.mark().unwrap();
        assert_eq!(read(), 12 * 16_000);
        std::fs::remove_file(&p).unwrap();
    }

    #[test]
    fn unfinished_recordings_are_found() {
        let s = Store::open(std::env::temp_dir().join(format!("tasr-cut-{}", std::process::id()))).unwrap();
        let wav = |id: &str, secs: usize| {
            let p = s.dir.join("recordings").join(format!("{id}.wav"));
            let mut w = Wav::create(&p).unwrap();
            w.write(&vec![0.1; 16_000 * secs]).unwrap();
            w.f.flush().unwrap();
            std::mem::forget(w); // cut off: the header still says 0
            p.display().to_string()
        };
        let doc = |id: &str, open: bool| Doc { id: id.into(), audio: wav(id, 3), kind: "live".into(), open, ..Default::default() };
        wav("1a2b-0", 2); // no transcript yet
        wav("1a2c-0", 0); // nothing in it
        wav("play-1a2d-0", 3); // a converted copy
        s.save(&doc("1a2e-0", true)).unwrap();
        s.save(&doc("1a2f-0", false)).unwrap();
        s.save(&doc("1a30-0", true)).unwrap();
        s.trash("1a30-0").unwrap();
        let held = s.recording_lock();
        assert!(held.is_some() && s.unfinished().is_empty()); // another copy is recording
        drop(held);
        let u = s.unfinished();
        assert_eq!(u.iter().map(|d| (d.id.as_str(), d.duration, d.created)).collect::<Vec<_>>(), [("1a2e-0", 3.0, 0), ("1a2b-0", 2.0, 0x1a2b)]);
        assert_eq!(crate::decode::open(Path::new(&u[1].audio)).unwrap().duration().map(|x| x.round()), Some(2.0));
        std::fs::remove_dir_all(&s.dir).unwrap();
    }
}
