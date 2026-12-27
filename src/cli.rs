//! The command line: the same recognition without the window.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use crate::doc::{self, Doc, FORMATS};
use crate::engine::{self, Engine, Opts};
use crate::packs::{self, Origin, Pack};

/// println!, but a reader that closes early ("| more") is no reason to fail.
macro_rules! say {
    ($($t:tt)*) => {{ use std::io::Write; let _ = writeln!(std::io::stdout(), $($t)*); }};
}

const HELP: &str = "TinyASR - offline speech to text

  TinyASR                                  open the window
  TinyASR transcribe FILE... [options]     write the text of audio or video files; also folders and *.mp3
      --lang CODE      en, fa, ... or auto (default)
      --format LIST    txt, txt-time, srt, vtt, docx, md, csv, json (default txt)
      --out FOLDER     where to put the files (default: next to each audio file; - prints)
      --beam N         1 fastest, 4 default, 8 most careful
      --words LIST     names and terms to expect, separated by commas
      --threads N
  TinyASR packs                            the language packs it has, and those it can download
  TinyASR download ID...                   download language packs
  TinyASR bundle --out NEW.exe ID...       make a copy of this program with these packs inside
  TinyASR --browser                        open in the web browser instead of a window

In PowerShell, add  | Out-Default  to wait for it to finish.";

fn value(args: &mut Vec<String>, name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    args.remove(i);
    (i < args.len()).then(|| args.remove(i))
}

pub fn run(mut args: Vec<String>, dirs: Vec<PathBuf>) -> i32 {
    let cmd = args.remove(0);
    let threads = value(&mut args, "--threads").and_then(|t| t.parse().ok()).unwrap_or_else(engine::default_threads);
    let r = match cmd.as_str() {
        "transcribe" => transcribe(args, &Engine::new(dirs, threads)),
        "packs" => {
            let e = Engine::new(dirs, threads);
            for p in e.packs() {
                say!("{:<24} {:>5.1} MB  {}  {}", p.id, p.size as f64 / 1e6, if matches!(p.origin, Origin::File(_)) { "installed" } else { "built in " }, p.langs.join(" "));
            }
            for c in packs::catalog().packs.iter().filter(|c| !e.packs().iter().any(|p| p.id == c.id)) {
                say!("{:<24} {:>5.1} MB  available  {}", c.id, c.size as f64 / 1e6, c.langs.join(" "));
            }
            Ok(())
        }
        "download" => download(args, &dirs),
        "bundle" => bundle(args, dirs),
        "--version" | "-V" => {
            say!("TinyASR Desktop {} (engine {})", env!("CARGO_PKG_VERSION"), tinyasr::version());
            Ok(())
        }
        _ => {
            say!("{HELP}");
            if matches!(cmd.as_str(), "help" | "--help" | "-h" | "/?") { Ok(()) } else { Err(format!("unknown command: {cmd}")) }
        }
    };
    match r {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e}");
            1
        }
    }
}

fn transcribe(mut args: Vec<String>, e: &Engine) -> Result<(), String> {
    let lang = value(&mut args, "--lang").unwrap_or("auto".into());
    let formats = value(&mut args, "--format").unwrap_or("txt".into());
    let formats: Vec<&str> = formats.split(',').map(str::trim).collect();
    if let Some(f) = formats.iter().find(|f| !FORMATS.iter().any(|(k, _)| k == *f)) {
        return Err(format!("unknown format: {f}"));
    }
    let out = value(&mut args, "--out");
    let beam = value(&mut args, "--beam").and_then(|b| b.parse().ok()).unwrap_or(4);
    let vocab: Vec<String> = value(&mut args, "--words").unwrap_or_default().split([',', '،']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if let Some(a) = args.iter().find(|a| a.starts_with("--")) {
        return Err(format!("unknown option: {a}"));
    }
    if args.is_empty() {
        return Err("no files given".into());
    }
    let files = crate::decode::expand(args.iter().map(PathBuf::from).collect());
    if files.is_empty() {
        return Err("no audio or video files there".into());
    }
    let mut failed = 0;
    for path in &files {
        let file = path.display();
        let t = Instant::now();
        let o = Opts { lang: lang.clone(), beam, vocab: vocab.clone(), paragraphs: true };
        let r = crate::decode::open(path).and_then(|mut s| {
            let kind = s.describe().to_string();
            e.transcribe(s.as_mut(), &o, &AtomicBool::new(false), &mut |_, _, _| ()).map(|h| (h, kind))
        });
        let (h, kind) = match r {
            Ok(h) => h,
            Err(e) => {
                eprintln!("{file}: {e}");
                failed += 1;
                continue;
            }
        };
        let took = t.elapsed().as_secs_f64();
        let sure = h.sure.map_or(String::new(), |p| format!(" ({:.0}% sure)", p * 100.0));
        eprintln!("{file}: {:.1} s of {kind}, {}{sure}, pack {}, {took:.1} s ({:.0}x)", h.duration, h.lang, h.pack, h.duration / took.max(0.001));
        let stem = path.file_stem().map_or("transcript".into(), |s| s.to_string_lossy().into_owned());
        let d = Doc { title: stem.clone(), lang: h.lang, duration: h.duration, segments: doc::segments(&h.words), ..Default::default() };
        for f in &formats {
            let b = d.export(f)?;
            if out.as_deref() == Some("-") {
                say!("{}", String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').trim_end());
                continue;
            }
            let dir = out.as_ref().map(PathBuf::from).unwrap_or_else(|| path.parent().unwrap_or(Path::new("")).to_path_buf());
            std::fs::create_dir_all(if dir.as_os_str().is_empty() { Path::new(".") } else { &dir }).map_err(|e| e.to_string())?;
            // what is already there may be somebody's notes
            let name = |n: usize| format!("{stem}{}{}.{}", if *f == "txt-time" { "-time" } else { "" }, if n > 1 { format!(" ({n})") } else { String::new() }, doc::extension(f));
            let to = (1..).map(|n| dir.join(name(n))).find(|p| !p.exists()).unwrap();
            std::fs::write(&to, b).map_err(|e| format!("cannot write {}: {e}", to.display()))?;
            eprintln!("  -> {}", to.display());
        }
    }
    if failed > 0 { Err(format!("{failed} of {} files could not be transcribed", files.len())) } else { Ok(()) }
}

fn download(ids: Vec<String>, dirs: &[PathBuf]) -> Result<(), String> {
    let dir = dirs.last().ok_or("no folder for the models")?;
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    for id in ids {
        let c = packs::catalog().packs.iter().find(|c| c.id == id).ok_or(format!("no such pack: {id}"))?;
        let part = dir.join(format!("{id}.part"));
        let mut shown = 0;
        packs::download(c, &part, &AtomicBool::new(false), &mut |n, _| {
            let pc = n * 100 / c.size.max(1);
            if pc >= shown + 10 {
                shown = pc;
                eprintln!("{id}: {pc}%");
            }
        })?;
        let langs = codes(&packs::gunzip(std::fs::read(&part).map_err(|e| e.to_string())?)?)?;
        packs::install(&part, dir, &id, &langs)?;
        say!("{id}: installed ({})", langs.join(" "));
    }
    Ok(())
}

/// The language codes a model file names; an error if it can't be used.
pub fn codes(model: &[u8]) -> Result<Vec<String>, String> {
    Ok(engine::load(model, 1)?.langs().iter().map(|l| l.to_string()).collect())
}

/// `ID` may also be a path to a pack file; `--program` picks another .exe than this one.
fn bundle(mut args: Vec<String>, dirs: Vec<PathBuf>) -> Result<(), String> {
    let out = value(&mut args, "--out").ok_or("--out NEW.exe is missing")?;
    let program = match value(&mut args, "--program") {
        Some(p) => PathBuf::from(p),
        None => std::env::current_exe().map_err(|e| e.to_string())?,
    };
    let have = packs::scan(&dirs);
    let mut list: Vec<Pack> = Vec::new();
    for a in &args {
        let mut p = match have.iter().find(|p| p.id == *a) {
            Some(p) => p.clone(),
            None => {
                let path = PathBuf::from(a);
                let id = packs::file_id(&path).filter(|_| path.is_file()).ok_or(format!("no such pack: {a}"))?;
                Pack { id, langs: Vec::new(), size: path.metadata().map(|m| m.len()).unwrap_or(0), origin: Origin::File(path) }
            }
        };
        p.langs = codes(&p.read()?)?;
        list.push(p);
    }
    if list.is_empty() {
        return Err("no packs given".into());
    }
    let n = packs::write_bundle(&program, &list, Path::new(&out))?;
    say!("{out}: {:.1} MB, with {}", n as f64 / 1e6, list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>().join(", "));
    Ok(())
}
