//! The window's page and its requests, over HTTP on this computer only. Every request must carry the key that the
//! app gave its own window, so other programs and web pages get nothing.

use std::fs::File;
use std::io::{Cursor, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use serde_json::{Value, json};
use tiny_http::{Header, Method, Request, Response, Server};

use crate::app::{App, Ui, file_name};
use crate::doc::{self, FORMATS};
use crate::store::now_ms;

const PAGE: &str = include_str!("../ui/index.html");
const CSS: &str = include_str!("../ui/style.css");
const JS: &str = include_str!("../ui/app.js");
const FONT: &[u8] = include_bytes!("../ui/vazirmatn.woff2");
const ICON: &[u8] = include_bytes!("../ui/icon.png");

pub struct Web {
    pub port: u16,
    pub key: String,
    /// When the page last asked for something (ms since 1970).
    pub seen: Arc<AtomicU64>,
}

impl Web {
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}/?k={}", self.port, self.key)
    }
}

fn new_key() -> String {
    // the hasher's keys come from the system's random numbers
    use std::hash::{BuildHasher, Hasher};
    (0..4).map(|i| {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(now_ms() ^ i);
        format!("{:016x}", h.finish())
    }).collect()
}

pub fn start(app: Arc<App>) -> Result<Web, String> {
    let server = Arc::new(Server::http("127.0.0.1:0").map_err(|e| format!("cannot start: {e}"))?);
    let port = server.server_addr().to_ip().ok_or("no port")?.port();
    let web = Web { port, key: new_key(), seen: Arc::new(AtomicU64::new(now_ms())) };
    for _ in 0..12 {
        let (server, app, key, seen) = (server.clone(), app.clone(), web.key.clone(), web.seen.clone());
        std::thread::spawn(move || {
            while let Ok(rq) = server.recv() {
                seen.store(now_ms(), Relaxed);
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| handle(&app, rq, port, &key)));
                if r.is_err() {
                    eprintln!("a request failed");
                }
                seen.store(now_ms(), Relaxed);
            }
        });
    }
    Ok(web)
}

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).unwrap_or_else(|_| Header::from_bytes(&b"X-Bad"[..], &b"1"[..]).unwrap())
}

fn field<'a>(rq: &'a Request, name: &str) -> Option<&'a str> {
    rq.headers().iter().find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name)).map(|h| h.value.as_str())
}

fn unescape(s: &str) -> String {
    let (b, mut out, mut i) = (s.as_bytes(), Vec::new(), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        match hex {
            Some(h) => {
                out.push(h);
                i += 3;
            }
            None => {
                out.push(if b[i] == b'+' { b' ' } else { b[i] });
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn send(rq: Request, code: u16, kind: &str, body: Vec<u8>, extra: &[(&str, &str)]) {
    let mut r = Response::from_data(body).with_status_code(code).with_header(header("Content-Type", kind));
    for (k, v) in [("Cache-Control", "no-store"), ("X-Content-Type-Options", "nosniff"), ("Referrer-Policy", "no-referrer")].iter().chain(extra) {
        r.add_header(header(k, v));
    }
    let _ = rq.respond(r); // the page may be gone
}

fn handle(app: &Arc<App>, mut rq: Request, port: u16, key: &str) {
    let url = rq.url().to_string();
    let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    let query: Vec<(String, String)> = query.split('&').filter_map(|p| p.split_once('=')).map(|(k, v)| (unescape(k), unescape(v))).collect();
    let q = |k: &str| query.iter().find(|(n, _)| n == k).map_or("", |(_, v)| v.as_str());

    let host = [format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    let cookie = field(&rq, "Cookie").is_some_and(|c| c.split(';').any(|c| c.trim() == format!("k{port}={key}")));
    let own = field(&rq, "Host").is_some_and(|h| host.iter().any(|o| o == h)) && field(&rq, "Origin").is_none_or(|o| host.iter().any(|h| *o == format!("http://{h}")));
    if !own || !(cookie || path == "/" && q("k") == key) {
        return send(rq, 403, "text/plain", b"Open this page from the TinyASR program.".to_vec(), &[]);
    }
    match path {
        "/" => {
            let csp = "default-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; media-src 'self'; frame-ancestors 'none'";
            return send(rq, 200, "text/html; charset=utf-8", PAGE.into(), &[("Set-Cookie", &format!("k{port}={key}; HttpOnly; SameSite=Strict; Path=/")), ("Content-Security-Policy", csp)]);
        }
        "/style.css" => return send(rq, 200, "text/css; charset=utf-8", CSS.into(), &[]),
        "/app.js" => return send(rq, 200, "text/javascript; charset=utf-8", JS.into(), &[]),
        "/vazirmatn.woff2" => return send(rq, 200, "font/woff2", FONT.into(), &[]),
        "/icon.png" | "/favicon.ico" => return send(rq, 200, "image/png", ICON.into(), &[]),
        "/media" => return media(app, rq, q("id"), q("wav") == "1"),
        "/export" => {
            let r = app.store.load(q("id")).and_then(|d| Ok((file_name(&d.title), d.export(q("fmt"))?)));
            return match r {
                Ok((name, b)) => {
                    let kind = FORMATS.iter().find(|(f, _)| *f == q("fmt")).map_or("application/octet-stream", |f| f.1);
                    let star: String = name.bytes().map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
                    send(rq, 200, kind, b, &[("Content-Disposition", &format!("attachment; filename*=UTF-8''{star}.{}", doc::extension(q("fmt"))))])
                }
                Err(e) => send(rq, 404, "text/plain; charset=utf-8", e.into(), &[]),
            };
        }
        _ => {}
    }
    let r = match (rq.method().clone(), path) {
        (Method::Get, "/api/events") => Ok(app.bus.after(q("since").parse().unwrap_or(0), Duration::from_secs(20))),
        (Method::Post, "/api/upload") => upload(app, &mut rq, q("name"), q("lang")),
        (Method::Post, p) => {
            let mut b = String::new();
            let read = rq.as_reader().take(64 << 20).read_to_string(&mut b);
            match (read, serde_json::from_str::<Value>(if b.is_empty() { "{}" } else { &b })) {
                (Ok(_), Ok(v)) => api(app, p, &v),
                _ => Err("bad request".into()),
            }
        }
        _ => Err("not found".into()),
    };
    let (code, v) = match r {
        Ok(v) => (200, v),
        Err(e) => (400, json!({"error": e})),
    };
    send(rq, code, "application/json", v.to_string().into_bytes(), &[]);
}

fn api(app: &Arc<App>, path: &str, v: &Value) -> Result<Value, String> {
    let s = |k: &str| v[k].as_str().unwrap_or("");
    let ok = |()| json!({"ok": true});
    match path {
        "/api/state" => Ok(app.state()),
        "/api/devices" => Ok(json!(crate::capture::devices())),
        "/api/settings" => app.set_settings(v).map(ok),
        "/api/live/start" => app.live_start().map(ok),
        "/api/live/stop" => Ok(ok(app.live_stop())),
        "/api/live/pause" => Ok(ok(app.live_pause(v["on"] == true))),
        "/api/files/pick" => {
            let files = app.dialog(Ui::PickFiles);
            Ok(json!({"added": app.add_files(files, Some(s("lang").into()))}))
        }
        "/api/job/cancel" => Ok(ok(app.cancel_job(s("id")))),
        "/api/job/retry" => Ok(ok(app.retry_job(s("id")))),
        "/api/job/clear" => Ok(ok(app.clear_jobs())),
        "/api/docs" => Ok(json!(app.store.list(s("q")))),
        "/api/doc" => doc_json(app, app.store.load(s("id"))?),
        "/api/doc/save" => doc_json(app, app.save_doc(v)?),
        "/api/doc/delete" => app.delete_doc(s("id")).map(ok),
        "/api/doc/restore" => app.restore_doc(s("id")).map(ok),
        "/api/doc/again" => app.again(s("id"), s("lang")).map(ok),
        "/api/export" => {
            let ids: Vec<String> = v["ids"].as_array().into_iter().flatten().filter_map(|i| i.as_str().map(str::to_string)).collect();
            Ok(json!({"saved": app.export(&ids, s("fmt"))?}))
        }
        "/api/pack/download" => app.pack_download(s("id")).map(ok),
        "/api/pack/cancel" => Ok(ok(app.pack_cancel(s("id")))),
        "/api/pack/delete" => app.pack_delete(s("id")).map(ok),
        "/api/pack/import" => app.pack_import(app.dialog(Ui::PickPack)).map(ok),
        "/api/open" => {
            let p = match s("what") {
                "data" => app.store.dir.clone(),
                "file" => PathBuf::from(app.store.load(s("id"))?.audio),
                _ => return Err("not found".into()),
            };
            show_in_folder(&p);
            Ok(ok(()))
        }
        "/api/quit" => {
            app.close();
            app.ask_ui(Ui::Quit);
            Ok(ok(()))
        }
        _ => Err("not found".into()),
    }
}

fn doc_json(_: &App, d: doc::Doc) -> Result<Value, String> {
    let there = Path::new(&d.audio).is_file();
    let rtl = doc::is_rtl(&d.lang);
    let name = crate::packs::lang_name(&d.lang);
    let mut v = serde_json::to_value(d).map_err(|e| e.to_string())?;
    (v["there"], v["rtl"], v["langName"]) = (json!(there), json!(rtl), json!(name));
    Ok(v)
}

fn show_in_folder(p: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = std::process::Command::new("explorer.exe");
        if p.is_file() { c.raw_arg(format!("/select,\"{}\"", p.display())) } else { c.arg(p) };
        let _ = c.spawn();
    }
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(p).spawn();
}

/// A file dropped on the page in a web browser, which does not say where the file is.
fn upload(app: &Arc<App>, rq: &mut Request, name: &str, lang: &str) -> Result<Value, String> {
    let name = file_name(name);
    let dir = app.store.dir.join("recordings").join(app.store.new_id());
    let err = |e: std::io::Error| format!("cannot save the file: {e}");
    std::fs::create_dir_all(&dir).map_err(err)?;
    let p = dir.join(&name);
    let mut f = File::create(&p).map_err(err)?;
    std::io::copy(&mut rq.as_reader(), &mut f).and_then(|_| f.flush()).map_err(err)?;
    drop(f);
    Ok(json!({"added": app.add_files(vec![p], Some(lang.into()))}))
}

/// The sound of a transcript. `wav`: converted, for what the page can't play by itself.
fn media(app: &Arc<App>, rq: Request, id: &str, wav: bool) {
    let r = app.store.load(id).and_then(|d| {
        let p = PathBuf::from(&d.audio);
        if !wav {
            return Ok(p);
        }
        let to = app.store.dir.join("recordings").join(format!("play-{id}.wav"));
        if !to.is_file() {
            let mut src = crate::decode::open(&p)?;
            let part = to.with_extension("part");
            let mut w = crate::store::Wav::create(&part).map_err(|e| e.to_string())?;
            while let Some(x) = src.next()? {
                w.write(&x).map_err(|e| e.to_string())?;
            }
            w.mark().map_err(|e| e.to_string())?;
            drop(w);
            std::fs::rename(&part, &to).map_err(|e| e.to_string())?;
        }
        Ok(to)
    });
    let opened = r.and_then(|p| File::open(&p).map(|f| (p, f)).map_err(|e| e.to_string()));
    let Ok((p, mut f)) = opened else { return send(rq, 404, "text/plain", b"audio-gone".to_vec(), &[]) };
    let len = f.metadata().map(|m| m.len()).unwrap_or(0);
    let kind = match p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase().as_str() {
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" | "m4b" => "audio/mp4",
        "mp4" | "m4v" | "mov" => "video/mp4",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "flac" => "audio/flac",
        "aac" => "audio/aac",
        "webm" | "mkv" | "mka" => "video/webm",
        _ => "application/octet-stream",
    };
    // "bytes=100-200", "bytes=100-"
    let range = field(&rq, "Range").and_then(|r| r.strip_prefix("bytes=")).and_then(|r| r.split_once('-')).and_then(|(a, b)| {
        let a: u64 = a.parse().ok()?;
        let b = b.parse().unwrap_or(u64::MAX).min(len.saturating_sub(1));
        (a <= b).then_some((a, b))
    });
    let (a, b) = range.unwrap_or((0, len.saturating_sub(1)));
    let n = if len == 0 { 0 } else { b - a + 1 };
    if f.seek(SeekFrom::Start(a)).is_err() {
        return send(rq, 404, "text/plain", Vec::new(), &[]);
    }
    let body: Box<dyn Read + Send> = if n == 0 { Box::new(Cursor::new(Vec::new())) } else { Box::new(f.take(n)) };
    let mut heads = vec![header("Content-Type", kind), header("Accept-Ranges", "bytes"), header("Cache-Control", "no-store")];
    if range.is_some() {
        heads.push(header("Content-Range", &format!("bytes {a}-{b}/{len}")));
    }
    let r = Response::new(if range.is_some() { 206.into() } else { 200.into() }, heads, body, Some(n as usize), None).with_chunked_threshold(usize::MAX);
    let _ = rq.respond(r);
}

#[cfg(test)]
mod tests {
    #[test]
    fn unescapes_names() {
        assert_eq!(super::unescape("a%20b+c%D8%A7%zz%"), "a b cا%zz%");
    }
}
