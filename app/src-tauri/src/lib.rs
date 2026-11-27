//! Fuwa Hub: Fuwa Focus, Note and Plan in one window, for this PC.
//!
//! The hub is only a container. It starts the installed apps (or finds them if they're already open) and holds
//! their real windows inside its own (dock.rs). The apps don't change: each keeps its own data, sync and updates.
//! apps.rs knows where each app is installed; keys.rs has the keyboard shortcuts. This file is what the page can
//! call.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

mod apps;
mod dock;
mod keys;

use apps::HubApp;

fn data_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path().app_data_dir().unwrap_or_else(|_| std::env::temp_dir().join("fuwa-hub"))
}

fn paths_file(app: &tauri::AppHandle) -> PathBuf {
    data_dir(app).join("paths.json")
}

fn exe_for(app: &tauri::AppHandle, a: HubApp) -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    apps::find_exe(a, &apps::read_chosen(&paths_file(app)), local.as_deref())
}

fn tab(slug: &str) -> Result<HubApp, String> {
    apps::APPS
        .iter()
        .copied()
        .find(|a| a.slug == slug)
        .ok_or_else(|| "The hub doesn't know that app.".to_string())
}

#[derive(Serialize)]
struct AppState {
    slug: &'static str,
    name: &'static str,
    /// Its program was found on this PC.
    found: bool,
    /// Its window is in the hub now.
    docked: bool,
}

/// What the page needs to draw the tabs.
#[tauri::command]
fn apps_state(app: tauri::AppHandle) -> Vec<AppState> {
    apps::APPS
        .iter()
        .map(|a| AppState {
            slug: a.slug,
            name: a.name,
            found: exe_for(&app, *a).is_some(),
            docked: dock::is_docked(a.slug),
        })
        .collect()
}

/// Whether docking works here at all (Windows only).
#[tauri::command]
fn can_dock() -> bool {
    cfg!(windows)
}

/// One `ensure` at a time, so a double click never starts an app twice.
static ENSURING: Mutex<()> = Mutex::new(());

/// Make sure `slug`'s window is in the hub: dock it if it's open, else start it and wait for its window.
/// Fails with "missing" when the app isn't installed where the hub looks (the page then offers "Find it…").
#[tauri::command]
async fn ensure(app: tauri::AppHandle, slug: String) -> Result<(), String> {
    let a = tab(&slug)?;
    // Waiting for an app to open takes seconds, so it happens off the thread that draws the window.
    tauri::async_runtime::spawn_blocking(move || {
        let _one = ENSURING.lock().unwrap_or_else(|e| e.into_inner());
        if dock::is_docked(a.slug) {
            return Ok(());
        }
        if !cfg!(windows) {
            return Err("Holding the apps' windows only works on Windows.".to_string());
        }
        let exe = exe_for(&app, a).ok_or("missing")?;
        let win = match dock::find_window(&exe) {
            Some(w) => w,
            None => start_and_wait(&exe, a)?,
        };
        dock::dock(a.slug, win)
    })
    .await
    .map_err(|e| e.to_string())?
}

fn start_and_wait(exe: &PathBuf, a: HubApp) -> Result<isize, String> {
    let mut cmd = std::process::Command::new(exe);
    if let Some(dir) = exe.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn().map_err(|e| format!("Couldn't start {}: {e}", a.name))?;
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(20) {
        std::thread::sleep(Duration::from_millis(200));
        if let Some(w) = dock::find_window(exe) {
            // Give the app a moment to finish drawing its first screen before it's moved.
            std::thread::sleep(Duration::from_millis(300));
            return Ok(w);
        }
    }
    Err(format!("{} started, but its window didn't appear.", a.name))
}

#[derive(Deserialize)]
struct Pane {
    slug: String,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

/// Show these apps at these spots (physical pixels inside the hub), hide the rest, give `focus` the keyboard.
#[tauri::command]
async fn place(panes: Vec<Pane>, focus: Option<String>) {
    let spots: Vec<(String, dock::Rect)> = panes
        .into_iter()
        .map(|p| {
            (
                p.slug,
                dock::Rect {
                    x: p.x,
                    y: p.y,
                    w: p.w,
                    h: p.h,
                },
            )
        })
        .collect();
    dock::place(&spots, focus.as_deref());
}

/// Hide every app, while a sheet is open over them (an app's window would cover it).
#[tauri::command]
async fn hide_all() {
    dock::hide_all();
}

/// "Find it…": pick an app's program by hand. Returns false if the picker was closed.
#[tauri::command]
async fn find_it(app: tauri::AppHandle, slug: String) -> Result<bool, String> {
    let a = tab(&slug)?;
    let picked = app
        .dialog()
        .file()
        .set_title(format!("Where is {}?", a.name))
        .add_filter("Program", &["exe"])
        .blocking_pick_file();
    let Some(picked) = picked else { return Ok(false) };
    let exe = picked.into_path().map_err(|e| e.to_string())?;
    if !apps::is_program(&exe) {
        return Err("That isn't a program (.exe).".into());
    }
    let file = paths_file(&app);
    let mut chosen = apps::read_chosen(&file);
    chosen.insert(a.slug.to_string(), exe);
    apps::write_chosen(&file, &chosen)?;
    Ok(true)
}

/// Fuwa Dev opens in its own window (it's a tool, not one of the hub's tabs).
#[tauri::command]
fn open_dev(app: tauri::AppHandle) -> Result<(), String> {
    let exe = exe_for(&app, apps::DEV).ok_or("Fuwa Dev isn't installed on this PC.")?;
    std::process::Command::new(&exe)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Couldn't start Fuwa Dev: {e}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run_app() {
    tauri::Builder::default()
        // Opening the hub again brings the open one to the front instead of making a second one.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(windows)]
            if let Some(w) = app.get_webview_window("main")
                && let Ok(hwnd) = w.hwnd()
            {
                dock::set_hub(hwnd.0 as isize);
            }
            let keys = app.handle().clone();
            let clicks = app.handle().clone();
            dock::start_hooks(
                move |name| {
                    let _ = keys.emit("hub-key", name);
                },
                move |slug| {
                    let _ = clicks.emit("hub-click", slug);
                },
            );
            Ok(())
        })
        .on_window_event(|_window, event| {
            // Closing the hub never closes an app: each gets its own window back.
            if matches!(event, tauri::WindowEvent::CloseRequested { .. } | tauri::WindowEvent::Destroyed) {
                dock::undock_all();
            }
        })
        .invoke_handler(tauri::generate_handler![
            apps_state, can_dock, ensure, place, hide_all, find_it, open_dev
        ])
        .run(tauri::generate_context!())
        .expect("error while running Fuwa Hub");
}
