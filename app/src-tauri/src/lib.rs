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
    let chosen = apps::load_paths(&paths_file(&app))?.apps;
    let exe = apps::find_program(a, &chosen).ok_or_else(|| format!("{} not installed", a.name))?;
    let mut cmd = Command::new(&exe);
    if study == Some(true) && hub == "cards" {
        cmd.arg("--fuwa-study");
    }
    cmd.spawn().map_err(|e| format!("couldn't start {}: {e}", a.name))?;
    Ok(())
}

#[derive(serde::Serialize)]
struct SyncSuiteResult {
    ran: usize,
    failed: usize,
    notes: Vec<SyncNote>,
}

#[tauri::command(async)]
fn sync_suite(app: tauri::AppHandle) -> Result<SyncSuiteResult, String> {
    let (ran, failed) = sync_run::run_suite_sync(&paths_file(&app))?;
    Ok(SyncSuiteResult {
        ran,
        failed,
        notes: sync_strip(),
    })
}

#[derive(serde::Serialize)]
struct SyncNote {
    detail: String,
    at: u64,
}

#[tauri::command]
fn sync_strip() -> Vec<SyncNote> {
    let mut notes: Vec<_> = apps::LAUNCH_APPS
        .iter()
        .filter_map(|app| {
            let dir = apps::sync_dir_for_slug(app.slug)?;
            let last = fuwa_core::syncd::read_history(&dir).pop()?;
            Some(SyncNote {
                detail: format!("{} · {}", app.name, last.detail),
                at: last.at,
            })
        })
        .collect();
    notes.sort_by_key(|n| std::cmp::Reverse(n.at));
    notes
}

#[tauri::command]
fn get_suite_away_folder(app: tauri::AppHandle) -> Result<Option<String>, String> {
    Ok(apps::load_paths(&paths_file(&app))?.away_folder)
}

#[tauri::command(async)]
fn set_suite_away_folder(app: tauri::AppHandle, path: Option<String>) -> Result<(), String> {
    let file = paths_file(&app);
    let dirs = apps::LAUNCH_APPS
        .iter()
        .map(|app| apps::sync_dir_for_slug(app.slug))
        .collect::<Option<Vec<_>>>()
        .ok_or("Home folder unknown.")?;
    let turn_on = path.as_deref().is_some_and(|p| !p.trim().is_empty());
    apps::save_folder(&file, &dirs, path.as_deref())?;
    if turn_on {
        tauri::async_runtime::spawn_blocking(move || {
            let _ = sync_run::run_suite_sync(&file);
        });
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
