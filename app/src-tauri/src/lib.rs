//! Fuwa Hub — dashboard that reads `today/*.json` and writes command inboxes. It keeps no app data.

use std::path::PathBuf;
use std::process::Command;
use tauri::Manager;

mod apps;
mod sync_run;

const INFO: fuwa_core::AppInfo = fuwa_core::AppInfo {
    scheme: "fuwa-hub",
    slug: "fuwa-hub",
    version: env!("CARGO_PKG_VERSION"),
    format: 1,
    tcp_port: 0,
    discovery_port: 0,
};

fn data_dir(app: &tauri::AppHandle) -> PathBuf {
    app.path().app_data_dir().unwrap_or_else(|_| std::env::temp_dir().join("fuwa-hub"))
}

fn paths_file(app: &tauri::AppHandle) -> PathBuf {
    data_dir(app).join("paths.json")
}

#[tauri::command]
fn hub_write_command(app: String, name: String, json: String) -> Result<(), String> {
    fuwa_core::hub::write_command(&app, &name, &json)
}

#[tauri::command]
fn hub_read_today(app: String) -> Result<Option<String>, String> {
    fuwa_core::hub::read_today(&app)
}

#[tauri::command]
fn hub_inbox_list(app: String) -> Result<Vec<fuwa_core::hub::InboxFile>, String> {
    fuwa_core::hub::inbox_list(&app)
}

#[tauri::command]
fn launch_app(app: tauri::AppHandle, hub: String, study: Option<bool>) -> Result<(), String> {
    let a = apps::by_hub(&hub).ok_or_else(|| "unknown app".to_string())?;
    let chosen = apps::read_chosen(&paths_file(&app));
    let exe = apps::find_program(a, &chosen).ok_or_else(|| format!("{} not installed", a.name))?;
    let mut cmd = Command::new(&exe);
    if study == Some(true) && hub == "cards" {
        cmd.arg("--fuwa-study");
    }
    cmd.spawn()
        .map_err(|e| format!("couldn't start {}: {e}", a.name))?;
    Ok(())
}

#[derive(serde::Serialize)]
struct SyncSuiteResult {
    ran: usize,
    notes: Vec<SyncNote>,
}

#[tauri::command]
fn sync_suite(app: tauri::AppHandle) -> SyncSuiteResult {
    let ran = sync_run::run_suite_sync(&paths_file(&app));
    let notes = sync_strip();
    SyncSuiteResult { ran, notes }
}

#[derive(serde::Serialize)]
struct SyncNote {
    detail: String,
    at: i64,
}

/// Latest sync note from each app's private data folder (local only).
#[tauri::command]
fn sync_strip() -> Vec<SyncNote> {
    let mut out = Vec::new();
    for spec in apps::LAUNCH_APPS {
        if let Some(dir) = app_data_for_slug(spec.slug) {
            let hist = dir.join("sync").join("history.json");
            if let Ok(text) = std::fs::read_to_string(hist) {
                if let Ok(list) = serde_json::from_str::<Vec<serde_json::Value>>(&text) {
                    if let Some(last) = list.last() {
                        let detail = last.get("detail").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let at = last.get("at").and_then(|v| v.as_i64()).unwrap_or(0);
                        if !detail.is_empty() {
                            out.push(SyncNote { detail: format!("{} · {detail}", spec.name), at });
                        }
                    }
                }
            }
        }
    }
    out.sort_by_key(|n| std::cmp::Reverse(n.at));
    out
}

fn app_data_for_slug(slug: &str) -> Option<PathBuf> {
    apps::app_data_for_slug(slug)
}

#[derive(serde::Serialize)]
struct SuiteAwayState {
    path: String,
    on: bool,
}

#[tauri::command]
fn get_suite_away_folder(app: tauri::AppHandle) -> SuiteAwayState {
    let store = apps::load_paths(&paths_file(&app));
    if let Some(path) = store.away_folder.filter(|p| !p.trim().is_empty()) {
        return SuiteAwayState {
            path: path.clone(),
            on: true,
        };
    }
    SuiteAwayState {
        path: String::new(),
        on: false,
    }
}

/// Set the shared Fuwa root for Focus, Plan, Note and Cards (each app uses its own subfolder).
#[tauri::command]
fn set_suite_away_folder(app: tauri::AppHandle, path: Option<String>) -> Result<(), String> {
    let path_file = paths_file(&app);
    let mut store = apps::load_paths(&path_file);
    store.away_folder = path
        .as_ref()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .map(|p| p.to_string());
    apps::write_paths(&path_file, &store)?;
    let pick = store.away_folder.as_deref();
    for spec in apps::LAUNCH_APPS {
        let sync_dir = apps::ensure_sync_dir(spec.slug)?;
        fuwa_core::away::set_folder(&sync_dir, pick)?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    run_inner();
}

fn run_inner() {
    fuwa_core::configure(INFO);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            #[cfg(target_os = "linux")]
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.set_title("Fuwa Hub");
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            hub_write_command,
            hub_read_today,
            hub_inbox_list,
            launch_app,
            sync_strip,
            sync_suite,
            get_suite_away_folder,
            set_suite_away_folder
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}