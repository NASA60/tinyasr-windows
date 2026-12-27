//! Language packs: the catalogue of the published ones, those carried inside an .exe, and those in the models folders.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use serde::{Deserialize, Serialize};
use sha2::Digest;

#[derive(Deserialize)]
pub struct Catalog {
    pub revision: String,
    pub mirror: String,
    pub names: BTreeMap<String, [String; 2]>,
    pub packs: Vec<CatalogPack>,
}

#[derive(Deserialize, Clone)]
pub struct CatalogPack {
    pub id: String,
    pub langs: Vec<String>,
    pub size: u64,
    pub sha256: String,
    pub git: String,
}

pub fn catalog() -> &'static Catalog {
    static C: OnceLock<Catalog> = OnceLock::new();
    C.get_or_init(|| serde_json::from_str(include_str!("../assets/catalog.json")).expect("catalog.json"))
}

pub fn base(code: &str) -> &str {
    code.split(['-', '_']).next().unwrap_or(code)
}

/// English and native names of a language code; a variant ("uz-Cyrl") keeps its tag.
pub fn lang_name(code: &str) -> [String; 2] {
    let c = catalog();
    if let Some(n) = c.names.get(code) {
        return n.clone();
    }
    match (c.names.get(base(code)), code.split_once(['-', '_'])) {
        (Some(n), Some((_, tag))) => [format!("{} ({tag})", n[0]), format!("{} ({tag})", n[1])],
        _ => [code.to_string(), code.to_string()],
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Origin {
    /// Inside an .exe: this one, or another one in the same folder.
    Bundle { exe: PathBuf, offset: u64, own: bool },
    File(PathBuf),
}

#[derive(Clone, Debug)]
pub struct Pack {
    pub id: String,
    pub langs: Vec<String>,
    pub size: u64,
    pub origin: Origin,
}

impl Pack {
    /// The model, unzipped.
    pub fn read(&self) -> Result<Vec<u8>, String> {
        let raw = match &self.origin {
            Origin::File(p) => std::fs::read(p).map_err(|e| format!("cannot read {}: {e}", p.display()))?,
            Origin::Bundle { exe, offset, .. } => {
                let mut f = File::open(exe).map_err(|e| format!("cannot read {}: {e}", exe.display()))?;
                let mut b = vec![0; self.size as usize];
                f.seek(SeekFrom::Start(*offset)).and_then(|_| f.read_exact(&mut b)).map_err(|e| format!("cannot read the built-in models: {e}"))?;
                b
            }
        };
        gunzip(raw)
    }
}

pub fn gunzip(raw: Vec<u8>) -> Result<Vec<u8>, String> {
    if !raw.starts_with(&[0x1f, 0x8b]) {
        return Ok(raw);
    }
    // the last four bytes of a gzip file: its unzipped size
    let n = raw.last_chunk::<4>().map_or(0, |b| u32::from_le_bytes(*b)) as usize;
    let mut out = Vec::with_capacity(n.min(1 << 28));
    flate2::read::GzDecoder::new(&raw[..]).read_to_end(&mut out).map_err(|e| format!("damaged model file: {e}"))?;
    Ok(out)
}

// ---- models inside an .exe: [pack files][index as JSON][its length, u32][MAGIC] after the program itself

const MAGIC: &[u8; 8] = b"TASRPAK1";

#[derive(Serialize, Deserialize)]
struct Entry {
    id: String,
    langs: Vec<String>,
    offset: u64,
    size: u64,
}

pub fn read_bundle(exe: &Path, own: bool) -> Option<Vec<Pack>> {
    let mut f = File::open(exe).ok()?;
    let len = f.metadata().ok()?.len();
    let mut tail = [0u8; 12];
    f.seek(SeekFrom::Start(len.checked_sub(12)?)).ok()?;
    f.read_exact(&mut tail).ok()?;
    if &tail[4..] != MAGIC {
        return None;
    }
    let n = u32::from_le_bytes(tail[..4].try_into().ok()?) as u64;
    let at = len.checked_sub(12 + n).filter(|_| n < 1 << 20)?;
    let mut json = vec![0; n as usize];
    f.seek(SeekFrom::Start(at)).ok()?;
    f.read_exact(&mut json).ok()?;
    let index: Vec<Entry> = serde_json::from_slice(&json).ok()?;
    let ok = |e: &Entry| e.offset.checked_add(e.size).is_some_and(|end| end <= at);
    Some(index.into_iter().filter(ok).map(|e| Pack { id: e.id, langs: e.langs, size: e.size, origin: Origin::Bundle { exe: exe.into(), offset: e.offset, own } }).collect())
}

/// Writes a copy of the program `exe` with these packs inside.
pub fn write_bundle(exe: &Path, packs: &[Pack], out: &Path) -> Result<u64, String> {
    let err = |e: std::io::Error| e.to_string();
    let mut program = std::fs::read(exe).map_err(err)?;
    // drop what an earlier bundling appended
    if let Some(old) = read_bundle(exe, true) {
        if let Some(first) = old.iter().filter_map(|p| if let Origin::Bundle { offset, .. } = p.origin { Some(offset) } else { None }).min() {
            program.truncate(first as usize);
        }
    }
    let part = out.with_extension("part");
    let mut f = std::io::BufWriter::new(File::create(&part).map_err(err)?);
    f.write_all(&program).map_err(err)?;
    let (mut at, mut index) = (program.len() as u64, Vec::new());
    for p in packs {
        let raw = match &p.origin {
            Origin::File(path) => std::fs::read(path).map_err(err)?,
            Origin::Bundle { exe, offset, .. } => {
                let mut b = vec![0; p.size as usize];
                let mut s = File::open(exe).map_err(err)?;
                s.seek(SeekFrom::Start(*offset)).and_then(|_| s.read_exact(&mut b)).map_err(err)?;
                b
            }
        };
        f.write_all(&raw).map_err(err)?;
        index.push(Entry { id: p.id.clone(), langs: p.langs.clone(), offset: at, size: raw.len() as u64 });
        at += raw.len() as u64;
    }
    let json = serde_json::to_vec(&index).map_err(|e| e.to_string())?;
    f.write_all(&json).and_then(|_| f.write_all(&(json.len() as u32).to_le_bytes())).and_then(|_| f.write_all(MAGIC)).and_then(|_| f.flush()).map_err(err)?;
    drop(f);
    std::fs::rename(&part, out).map_err(err)?;
    Ok(at + json.len() as u64 + 12)
}

// ---- packs on disk

/// The id of a pack file ("en-fa.tzf.gz" -> "en-fa").
pub fn file_id(p: &Path) -> Option<String> {
    let n = p.file_name()?.to_str()?;
    let id = n.strip_suffix(".tzf.gz").or_else(|| n.strip_suffix(".tzf"))?;
    (!id.is_empty()).then(|| id.to_string())
}

/// Every pack this program can use: its own, those of another TinyASR .exe beside it, and the models folders'.
/// The first of an id wins.
pub fn scan(dirs: &[PathBuf]) -> Vec<Pack> {
    let mut all: Vec<Pack> = Vec::new();
    let mut add = |p: Pack| {
        if !all.iter().any(|q| q.id == p.id) {
            all.push(p)
        }
    };
    if let Ok(me) = std::env::current_exe() {
        read_bundle(&me, true).into_iter().flatten().for_each(&mut add);
        let near = me.parent().and_then(|d| std::fs::read_dir(d).ok()).into_iter().flatten().flatten().map(|e| e.path());
        for p in near.filter(|p| *p != me && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"))) {
            read_bundle(&p, false).into_iter().flatten().for_each(&mut add);
        }
    }
    for d in dirs {
        let mut files: Vec<PathBuf> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        for p in files {
            let Some(id) = file_id(&p) else { continue };
            let size = p.metadata().map(|m| m.len()).unwrap_or(0);
            let langs = std::fs::read_to_string(p.with_file_name(format!("{id}.langs")))
                .ok()
                .map(|s| s.lines().map(str::to_string).filter(|s| !s.is_empty()).collect::<Vec<_>>())
                .filter(|l| !l.is_empty())
                .or_else(|| catalog().packs.iter().find(|c| c.id == id).map(|c| c.langs.clone()))
                .unwrap_or_else(|| id.split('-').map(str::to_string).collect());
            add(Pack { id, langs, size, origin: Origin::File(p) });
        }
    }
    all
}

/// Puts a pack file that was checked in place, with the codes it names next to it.
pub fn install(part: &Path, dir: &Path, id: &str, langs: &[String]) -> Result<(), String> {
    std::fs::write(dir.join(format!("{id}.langs")), langs.join("\n")).map_err(|e| e.to_string())?;
    std::fs::rename(part, dir.join(format!("{id}.tzf.gz"))).map_err(|e| e.to_string())
}

/// Downloads a pack of the catalogue to `part` and checks it against its published hash. Hugging Face first, then the
/// project's GitHub copy (some files there are zipped differently, so they have a hash of their own).
pub fn download(p: &CatalogPack, part: &Path, cancel: &AtomicBool, on: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let c = catalog();
    let sources = [
        (format!("https://huggingface.co/TelegramMessenger/TinyASR/resolve/{}/models/{}.tzf.gz", c.revision, p.id), true),
        (format!("https://raw.githubusercontent.com/dkaraush/tinyasr/{}/models/{}.tzf.gz", c.mirror, p.id), false),
    ];
    let mut why = String::new();
    for (url, hf) in sources {
        match fetch(&url, part, cancel, on).and_then(|()| verify(part, p, hf)) {
            Ok(()) => return Ok(()),
            Err(e) => {
                let _ = std::fs::remove_file(part);
                if cancel.load(Relaxed) {
                    return Err("cancelled".into());
                }
                if why.is_empty() {
                    why = e;
                }
            }
        }
    }
    Err(why)
}

fn verify(part: &Path, p: &CatalogPack, hf: bool) -> Result<(), String> {
    let b = std::fs::read(part).map_err(|e| e.to_string())?;
    let hex = |d: &[u8]| d.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let same = if hf {
        hex(&sha2::Sha256::digest(&b)) == p.sha256
    } else {
        // the id git gives a file: sha1 of a small header and the bytes
        let mut h = sha1::Sha1::new();
        h.update(format!("blob {}\0", b.len()));
        h.update(&b);
        hex(&h.finalize()) == p.git
    };
    if same { Ok(()) } else { Err("the downloaded file is not the published one".into()) }
}

/// Development builds on other systems leave it to curl.
#[cfg(not(windows))]
fn fetch(url: &str, part: &Path, cancel: &AtomicBool, on: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let mut c = std::process::Command::new("curl").args(["-sSfL", "-o"]).arg(part).arg(url).spawn().map_err(|e| e.to_string())?;
    loop {
        if let Some(s) = c.try_wait().map_err(|e| e.to_string())? {
            return if s.success() { Ok(()) } else { Err("download failed".into()) };
        }
        if cancel.load(Relaxed) {
            let _ = c.kill();
        }
        on(part.metadata().map(|m| m.len()).unwrap_or(0), 0);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

#[cfg(windows)]
fn fetch(url: &str, part: &Path, cancel: &AtomicBool, on: &mut dyn FnMut(u64, u64)) -> Result<(), String> {
    let mut conf = ureq::Agent::config_builder()
        .user_agent("TinyASR-Desktop")
        .tls_config(ureq::tls::TlsConfig::builder().provider(ureq::tls::TlsProvider::NativeTls).root_certs(ureq::tls::RootCerts::PlatformVerifier).build())
        .timeout_connect(Some(std::time::Duration::from_secs(20)))
        .timeout_recv_response(Some(std::time::Duration::from_secs(30)));
    if let Some(p) = system_proxy().and_then(|p| ureq::Proxy::new(&p).ok()) {
        conf = conf.proxy(Some(p));
    }
    let mut r = conf.build().new_agent().get(url).call().map_err(|e| format!("download failed: {e}"))?;
    let total = r.headers().get("content-length").and_then(|v| v.to_str().ok()).and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut body = r.body_mut().as_reader();
    let mut f = File::create(part).map_err(|e| format!("cannot write the model: {e}"))?;
    let (mut b, mut done) = (vec![0u8; 1 << 16], 0u64);
    loop {
        if cancel.load(Relaxed) {
            return Err("cancelled".into());
        }
        let n = body.read(&mut b).map_err(|e| format!("download interrupted: {e}"))?;
        if n == 0 {
            break;
        }
        f.write_all(&b[..n]).map_err(|e| format!("cannot write the model: {e}"))?;
        done += n as u64;
        on(done, total);
    }
    f.sync_all().map_err(|e| e.to_string())
}

/// The proxy set in Windows' own settings; ureq reads the environment variables by itself.
#[cfg(windows)]
fn system_proxy() -> Option<String> {
    use windows::Win32::System::Registry::*;
    use windows::core::w;
    let key = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings");
    let (mut on, mut n) = (0u32, 4u32);
    let mut b = [0u16; 512];
    // SAFETY: the buffers and their sizes match what RegGetValueW is told.
    let len = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, key, w!("ProxyEnable"), RRF_RT_REG_DWORD, None, Some(&mut on as *mut u32 as _), Some(&mut n)).ok().ok()?;
        if on == 0 {
            return None;
        }
        let mut n = size_of_val(&b) as u32;
        RegGetValueW(HKEY_CURRENT_USER, key, w!("ProxyServer"), RRF_RT_REG_SZ, None, Some(b.as_mut_ptr() as _), Some(&mut n)).ok().ok()?;
        (n as usize / 2).saturating_sub(1)
    };
    let s = String::from_utf16_lossy(&b[..len]);
    // "host:port", or one per protocol: "http=a:1;https=b:2"
    let one = s.split(';').find_map(|p| p.strip_prefix("https=")).or_else(|| s.split(';').find_map(|p| p.strip_prefix("http="))).unwrap_or(&s);
    match one {
        "" => None,
        p if p.contains('=') => None,
        p if p.contains("://") => Some(p.to_string()),
        p => Some(format!("http://{p}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogue_is_complete() {
        let c = catalog();
        assert_eq!(c.packs.len(), 38);
        for p in &c.packs {
            assert!(p.sha256.len() == 64 && p.git.len() == 40 && p.size > 20_000_000, "{}", p.id);
            assert!(p.langs.iter().all(|l| c.names.contains_key(l)), "{}", p.id);
        }
        assert_eq!(lang_name("fa")[1], "فارسی");
        assert_eq!(lang_name("uz-Cyrl")[0], "Uzbek (Cyrl)");
    }

    #[test]
    fn bundle_round_trip() {
        let d = std::env::temp_dir().join(format!("tasr-bundle-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (exe, model, out, again) = (d.join("a.exe"), d.join("xx.tzf"), d.join("full.exe"), d.join("again.exe"));
        std::fs::write(&exe, b"MZ program").unwrap();
        std::fs::write(&model, b"model bytes").unwrap();
        assert!(read_bundle(&exe, true).is_none());
        let pack = Pack { id: "xx".into(), langs: vec!["en".into()], size: 11, origin: Origin::File(model) };
        write_bundle(&exe, std::slice::from_ref(&pack), &out).unwrap();
        let got = read_bundle(&out, true).unwrap();
        assert_eq!((got.len(), got[0].langs[0].as_str(), got[0].read().unwrap()), (1, "en", b"model bytes".to_vec()));
        // bundling a bundle replaces what was inside
        write_bundle(&out, &got, &again).unwrap();
        assert_eq!(std::fs::read(&again).unwrap(), std::fs::read(&out).unwrap());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
