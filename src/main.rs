#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod capture;
mod cli;
mod decode;
mod doc;
mod engine;
#[cfg(windows)]
mod mf;
mod packs;
mod resample;
mod server;
mod store;
#[cfg(windows)]
mod win;

use std::path::PathBuf;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Duration;

/// Where language packs are looked for: a "models" folder next to the program, then the app's own.
fn model_dirs(data: &std::path::Path) -> Vec<PathBuf> {
    let near = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.join("models")));
    near.into_iter().chain([data.join("models")]).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let data = store::data_dir();
    let dirs = model_dirs(&data);
    let browser = args.iter().any(|a| a == "--browser");
    // files dropped on the program, or opened with it
    let files: Vec<PathBuf> = args.iter().map(PathBuf::from).filter(|p| p.exists()).collect();
    if !browser && !args.is_empty() && files.len() != args.len() {
        #[cfg(windows)]
        win::use_console();
        std::process::exit(cli::run(args, dirs));
    }
    if let Err(e) = open(data, dirs, browser, files) {
        #[cfg(windows)]
        win::message(&e);
        eprintln!("{e}");
        std::process::exit(1);
    }
}

fn open(data: PathBuf, dirs: Vec<PathBuf>, browser: bool, files: Vec<PathBuf>) -> Result<(), String> {
    #[cfg(windows)]
    let windowed = !browser && win::has_webview();
    #[cfg(not(windows))]
    let windowed = false;
    let app = app::App::new(store::Store::open(data)?, dirs, windowed);
    let web = server::start(app.clone())?;
    if !files.is_empty() {
        app.add_files(files, None);
    }
    #[cfg(windows)]
    win::hotkeys(app.clone());
    #[cfg(windows)]
    if windowed {
        match win::run(app.clone(), &web) {
            // WebView2 is there but does not work: the browser will do
            Err(e) => eprintln!("{e}"),
            Ok(()) => return Ok(()),
        }
        app.windowed.store(false, Relaxed);
    }
    // in the browser: until the page has been closed for a while and nothing is running
    let (tx, rx) = std::sync::mpsc::channel();
    *app.ui.lock().unwrap() = Some(Box::new(move |u| {
        if matches!(u, app::Ui::Quit) {
            let _ = tx.send(());
        }
    }));
    println!("{}", web.url());
    #[cfg(windows)]
    if std::env::var_os("TASR_NO_OPEN").is_none() {
        win::open_url(&web.url());
    }
    let _ = browser;
    loop {
        if rx.recv_timeout(Duration::from_secs(5)).is_ok() {
            std::thread::sleep(Duration::from_millis(300)); // the answer to the page
            return Ok(());
        }
        if store::now_ms().saturating_sub(web.seen.load(Relaxed)) > 90_000 && !app.busy() {
            return Ok(());
        }
    }
}
