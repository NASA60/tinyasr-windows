//! The window, and the other things only Windows can do: dialogs, the global shortcut, typing into other programs.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::platform::windows::{IconExtWindows, WindowBuilderExtWindows};
use tao::window::{Icon, Theme, WindowBuilder};
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, SetConsoleOutputCP};
use windows::Win32::System::Diagnostics::Debug::MessageBeep;
use windows::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows::Win32::System::Threading::{GetCurrentProcessId, GetCurrentThreadId};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, s, w};
use wry::{DragDropEvent, NewWindowResponse, WebContext, WebViewBuilder, WebViewBuilderExtWindows};

use crate::app::{App, Ui};
use crate::server::Web;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Lets a command started from a terminal write into it.
pub fn use_console() {
    // SAFETY: plain calls without pointers. Without a terminal there is nothing to attach to, which is fine.
    unsafe {
        let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        let _ = SetConsoleOutputCP(65001);
    }
}

pub fn message(text: &str) {
    let t = wide(text);
    // SAFETY: `t` ends with 0 and lives through the call.
    unsafe { MessageBoxW(None, PCWSTR(t.as_ptr()), w!("TinyASR"), MB_ICONERROR) };
}

pub fn open_url(url: &str) {
    let u = wide(url);
    // SAFETY: `u` ends with 0 and lives through the call.
    unsafe { ShellExecuteW(None, w!("open"), PCWSTR(u.as_ptr()), None, None, SW_SHOWNORMAL) };
}

fn on_wine() -> bool {
    // SAFETY: ntdll is part of every process, and only the presence of the function is looked at.
    unsafe { GetModuleHandleW(w!("ntdll.dll")).is_ok_and(|m| GetProcAddress(m, s!("wine_get_version")).is_some()) }
}

/// Windows 11 and up-to-date Windows 10 have WebView2; without it the app opens in the browser.
pub fn has_webview() -> bool {
    wry::webview_version().is_ok()
}

/// Only returns when the window could not be opened.
pub fn run(app: Arc<App>, web: &Web) -> Result<(), String> {
    let el = EventLoopBuilder::<Ui>::with_user_event().build();
    let proxy = el.create_proxy();
    *app.ui.lock().unwrap() = Some(Box::new(move |u| {
        let _ = proxy.send_event(u);
    }));
    let theme = |app: &App| match app.settings.read().unwrap().theme.as_str() {
        "light" => Some(Theme::Light),
        "dark" => Some(Theme::Dark),
        _ => None,
    };
    let icon = Icon::from_resource(1, None).ok();
    let window = WindowBuilder::new()
        .with_title("TinyASR")
        .with_inner_size(LogicalSize::new(1120.0, 760.0))
        .with_min_inner_size(LogicalSize::new(560.0, 480.0))
        .with_window_icon(icon.clone())
        .with_taskbar_icon(icon)
        .with_theme(theme(&app))
        .with_always_on_top(app.settings.read().unwrap().on_top)
        .build(&el)
        .map_err(|e| format!("The window could not be opened: {e}"))?;

    let mut context = WebContext::new(Some(app.store.dir.join("webview")));
    let (drop_app, home) = (app.clone(), format!("http://127.0.0.1:{}/", web.port));
    let ours = home.clone();
    let mut view = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(web.url())
        .with_background_color(if window.theme() == Theme::Dark { (24, 25, 27, 255) } else { (250, 250, 249, 255) })
        .with_browser_accelerator_keys(cfg!(debug_assertions))
        .with_navigation_handler(move |u| u.starts_with(&home))
        .with_new_window_req_handler(move |u, _| {
            if u.starts_with("https://") || u.starts_with(&ours) {
                open_url(&u);
            }
            NewWindowResponse::Deny
        });
    // Taking the drop target over from WebView2's own process crashes Wine; there the page receives the files.
    if !on_wine() {
        view = view.with_drag_drop_handler(move |e| {
            match e {
                DragDropEvent::Enter { .. } => drop_app.bus.send("drag", serde_json::json!(true)),
                DragDropEvent::Leave => drop_app.bus.send("drag", serde_json::json!(false)),
                DragDropEvent::Drop { paths, .. } => {
                    drop_app.bus.send("drag", serde_json::json!(false));
                    drop_app.add_files(paths, None);
                }
                _ => {}
            }
            true
        });
    }
    let view = view
        .build(&window)
        .map_err(|e| format!("The window could not be opened: {e}"))?;

    el.run(move |event, _, flow| {
        *flow = ControlFlow::Wait;
        let dialog = || rfd::FileDialog::new().set_parent(&window);
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                window.set_visible(false);
                app.close(); // a running recording is saved first
                *flow = ControlFlow::Exit;
            }
            Event::UserEvent(u) => match u {
                Ui::PickFiles(reply) => {
                    let f = dialog().add_filter("Audio, video", crate::decode::EXTENSIONS).add_filter("*.*", &["*"]).pick_files();
                    let _ = reply.send(f.unwrap_or_default());
                }
                Ui::PickPack(reply) => {
                    let _ = reply.send(dialog().add_filter("TinyASR", &["gz", "tzf"]).pick_files().unwrap_or_default());
                }
                Ui::PickFolder(reply) => {
                    let _ = reply.send(dialog().pick_folder().into_iter().collect::<Vec<PathBuf>>());
                }
                Ui::SaveAs { name, ext, reply } => {
                    let f = dialog().set_file_name(format!("{name}.{ext}")).add_filter(ext.to_uppercase(), &[&ext]).save_file();
                    let _ = reply.send(f.into_iter().collect());
                }
                Ui::Settings => {
                    window.set_theme(theme(&app));
                    window.set_always_on_top(app.settings.read().unwrap().on_top);
                    let t = HOTKEY_THREAD.load(Relaxed);
                    if t != 0 {
                        // SAFETY: a message without pointers.
                        let _ = unsafe { PostThreadMessageW(t, WM_APP, WPARAM(0), LPARAM(0)) };
                    }
                }
                Ui::Quit => *flow = ControlFlow::Exit,
            },
            _ => {}
        }
        let _ = &view; // lives as long as the window
    })
}

// ---- the global shortcut

static HOTKEY_THREAD: AtomicU32 = AtomicU32::new(0);

/// "Ctrl+Alt+R" as Windows wants it.
fn parse(s: &str) -> Option<(HOT_KEY_MODIFIERS, u32)> {
    let (mut m, mut key) = (MOD_NOREPEAT, None);
    for p in s.split('+').map(|p| p.trim().to_ascii_uppercase()) {
        match p.as_str() {
            "CTRL" => m |= MOD_CONTROL,
            "ALT" => m |= MOD_ALT,
            "SHIFT" => m |= MOD_SHIFT,
            "WIN" => m |= MOD_WIN,
            "SPACE" => key = Some(VK_SPACE.0 as u32),
            k if k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric() => key = Some(k.as_bytes()[0] as u32),
            k => key = k.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)).map(|n| VK_F1.0 as u32 + n - 1),
        }
    }
    let k = key?;
    let function = (VK_F1.0 as u32..=VK_F24.0 as u32).contains(&k);
    (function || m & (MOD_CONTROL | MOD_ALT | MOD_WIN) != HOT_KEY_MODIFIERS(0)).then_some((m, k))
}

/// Starts and stops a recording from anywhere.
pub fn hotkeys(app: Arc<App>) {
    std::thread::spawn(move || {
        // SAFETY: message loop calls on this thread's own queue; `msg` outlives them.
        unsafe {
            HOTKEY_THREAD.store(GetCurrentThreadId(), Relaxed);
            let mut msg = MSG::default();
            let mut held: Option<(HOT_KEY_MODIFIERS, u32)> = None;
            loop {
                let s = app.settings.read().unwrap().clone();
                let want = parse(&s.hotkey).filter(|_| s.hotkey_on);
                if want != held {
                    if held.take().is_some() {
                        let _ = UnregisterHotKey(None, 1);
                    }
                    if let Some((m, k)) = want {
                        match RegisterHotKey(None, 1, m, k) {
                            Ok(()) => held = want,
                            Err(_) => app.bus.send("hotkey-taken", serde_json::json!(s.hotkey)),
                        }
                    }
                }
                loop {
                    if GetMessageW(&mut msg, None, 0, 0).0 <= 0 {
                        return;
                    }
                    if msg.message == WM_APP {
                        break; // the settings changed
                    }
                    if msg.message == WM_HOTKEY {
                        let _ = MessageBeep(MB_OK);
                        if app.is_live() {
                            app.live_stop();
                        } else if let Err(e) = app.live_start() {
                            app.bus.send("problem", serde_json::json!({"text": e}));
                        }
                    }
                }
            }
        }
    });
}

/// Types into the window in front, unless that is the app itself.
pub fn type_text(t: &str) {
    // SAFETY: the events are whole INPUT structures of the size given; `pid` outlives the call.
    unsafe {
        let mut pid = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        if pid == 0 || pid == GetCurrentProcessId() {
            return;
        }
        // while the shortcut is still held down, letters would be commands to the other program
        for _ in 0..100 {
            if ![VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN].iter().any(|k| GetAsyncKeyState(k.0 as i32) < 0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let key = |c: u16, up: bool| INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: VIRTUAL_KEY(0), wScan: c, dwFlags: if up { KEYEVENTF_UNICODE | KEYEVENTF_KEYUP } else { KEYEVENTF_UNICODE }, time: 0, dwExtraInfo: 0 } },
        };
        let all: Vec<INPUT> = t.encode_utf16().flat_map(|c| [key(c, false), key(c, true)]).collect();
        for part in all.chunks(64) {
            SendInput(part, size_of::<INPUT>() as i32);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts() {
        assert_eq!(parse("Ctrl+Alt+R"), Some((MOD_NOREPEAT | MOD_CONTROL | MOD_ALT, b'R' as u32)));
        assert_eq!(parse("F9"), Some((MOD_NOREPEAT, VK_F9.0 as u32)));
        assert_eq!(parse("R"), None); // would take the letter from every program
        assert_eq!(parse("Shift+R"), None);
        assert_eq!(parse("Shift+F9"), Some((MOD_NOREPEAT | MOD_SHIFT, VK_F9.0 as u32)));
        assert_eq!(parse("Ctrl+"), None);
    }
}
