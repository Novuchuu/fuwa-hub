//! Where each Fuwa app lives on this computer, for launching from the Hub.

use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug)]
pub struct LaunchApp {
    pub slug: &'static str,
    pub name: &'static str,
    pub hub: &'static str,
    pub bins: &'static [&'static str],
}

pub const LAUNCH_APPS: &[LaunchApp] = &[
    LaunchApp {
        slug: "fuwa-focus",
        name: "Fuwa Focus",
        hub: "focus",
        bins: &["fuwa-focus", "Fuwa Focus"],
    },
    LaunchApp {
        slug: "fuwa-plan",
        name: "Fuwa Plan",
        hub: "plan",
        bins: &["fuwa-plan", "Fuwa Plan"],
    },
    LaunchApp {
        slug: "fuwa-note",
        name: "Fuwa Note",
        hub: "note",
        bins: &["fuwa-note", "Fuwa Note"],
    },
    LaunchApp {
        slug: "fuwa-cards",
        name: "Fuwa Cards",
        hub: "cards",
        bins: &["fuwa-cards", "Fuwa Cards"],
    },
];

pub fn by_hub(hub: &str) -> Option<&'static LaunchApp> {
    LAUNCH_APPS.iter().find(|a| a.hub == hub)
}

fn installed_in(dir: &Path, app: &LaunchApp) -> Option<PathBuf> {
    app.bins
        .iter()
        .map(|bin| dir.join(format!("{bin}{}", std::env::consts::EXE_SUFFIX)))
        .find(|p| p.is_file())
}

pub fn find_program(app: &LaunchApp, chosen: &HashMapOverride) -> Option<PathBuf> {
    if let Some(path) = chosen.get(app.slug) {
        if path.is_absolute() && path.is_file() {
            return Some(path.clone());
        }
    }
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path).filter(|d| d.is_absolute()) {
            if let Some(exe) = installed_in(&dir, app) {
                return Some(exe);
            }
        }
    }
    #[cfg(windows)]
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join(app.name);
    #[cfg(not(windows))]
    let dir = PathBuf::from(std::env::var_os("HOME")?).join(".local/bin");
    installed_in(&dir, app)
}

pub fn list_inbox(app: &str) -> Result<Vec<fuwa_core::hub::InboxFile>, String> {
    use fuwa_core::hub::{InboxFile, MAX_CMD_BYTES, inbox_dir};
    let dir = inbox_dir(app)?;
    let mut names: Vec<String> = Vec::new();
    let rd = match std::fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e.to_string()),
    };
    for item in rd.flatten() {
        let name = item.file_name().to_string_lossy().into_owned();
        if !name.ends_with(".json") || name.starts_with('.') {
            continue;
        }
        names.push(name);
    }
    names.sort();
    let mut out = Vec::new();
    for name in names {
        let Ok(body) = std::fs::read_to_string(dir.join(&name)) else {
            continue;
        };
        if body.len() > MAX_CMD_BYTES {
            continue;
        }
        out.push(InboxFile { name, body });
    }
    Ok(out)
}

pub type HashMapOverride = std::collections::HashMap<String, PathBuf>;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PathsFile {
    #[serde(default)]
    pub apps: HashMapOverride,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away_folder: Option<String>,
}

pub fn load_paths(file: &Path) -> Result<PathsFile, String> {
    let bytes = match std::fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(PathsFile::default()),
        Err(e) => return Err(e.to_string()),
    };
    let value: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    if value.get("apps").is_some() || value.get("away_folder").is_some() {
        serde_json::from_value(value).map_err(|e| e.to_string())
    } else {
        let apps = serde_json::from_value(value).map_err(|e| e.to_string())?;
        Ok(PathsFile { apps, away_folder: None })
    }
}

pub fn write_paths(file: &Path, store: &PathsFile) -> Result<(), String> {
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = file.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, text.as_bytes()).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}

fn data_home() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        return std::env::var_os("APPDATA").map(PathBuf::from);
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
            if !x.is_empty() {
                return Some(PathBuf::from(x));
            }
        }
        return std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"));
    }
    #[cfg(target_os = "macos")]
    {
        return std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"));
    }
}

pub fn sync_dir_for_slug(slug: &str) -> Option<PathBuf> {
    let id = match slug {
        "fuwa-focus" => "app.fuwafocus",
        "fuwa-plan" => "com.novuchuu.fuwaplan",
        "fuwa-note" => "app.fuwanote",
        "fuwa-cards" => "app.fuwacards",
        _ => return None,
    };
    Some(data_home()?.join(id).join("sync"))
}

pub fn save_folder(file: &Path, dirs: &[PathBuf], path: Option<&str>) -> Result<(), String> {
    let mut store = load_paths(file)?;
    let pick = path.map(str::trim);
    if pick.is_some_and(|p| !Path::new(p).is_absolute() || !Path::new(p).is_dir()) {
        return Err("Choose an existing folder on this device.".into());
    }
    store.away_folder = pick.map(str::to_owned);
    let mut previous = Vec::new();
    let result = (|| {
        for dir in dirs {
            previous.push((dir, fuwa_core::away::folder(dir)));
            fuwa_core::away::set_folder(dir, pick)?;
            if fuwa_core::away::folder(dir).as_deref() != pick.map(Path::new) {
                return Err("Could not update the away folder for every app.".into());
            }
        }
        write_paths(file, &store)
    })();
    if let Err(error) = result {
        let mut restored = true;
        for (dir, old) in previous.into_iter().rev() {
            restored &= fuwa_core::away::set_folder(dir, old.as_deref().and_then(Path::to_str)).is_ok();
        }
        if !restored {
            return Err(format!(
                "{error} Check the away folder in each app. Some settings could not be restored."
            ));
        }
        return Err(error);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_override_falls_back_to_discovery() {
        let mut chosen = HashMapOverride::new();
        chosen.insert("fuwa-note".into(), PathBuf::from("/definitely-missing-fuwa-hub-test"));
        let note = &LAUNCH_APPS[2];
        assert_eq!(find_program(note, &chosen), find_program(note, &HashMapOverride::new()));
    }

    #[test]
    fn folder_changes_preserve_legacy_paths_and_rollback_on_failure() {
        let root = std::env::temp_dir().join(format!("hub-test-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let file = root.join("paths.json");
        let sync = root.join("sync");
        let target = root.join("target");
        std::fs::create_dir(&target).unwrap();
        std::fs::write(&file, r#"{"fuwa-note":"/custom/note"}"#).unwrap();
        save_folder(&file, std::slice::from_ref(&sync), root.to_str()).unwrap();
        assert_eq!(load_paths(&file).unwrap().apps["fuwa-note"], Path::new("/custom/note"));
        assert!(save_folder(&file, &[sync.clone(), file.clone()], target.to_str()).is_err());
        assert_eq!(fuwa_core::away::folder(&sync).as_ref(), Some(&root));
        assert_eq!(load_paths(&file).unwrap().away_folder.as_deref(), root.to_str());
        assert!(save_folder(&file, &[], Some("relative")).is_err());
        save_folder(&file, std::slice::from_ref(&sync), None).unwrap();
        assert!(fuwa_core::away::folder(&sync).is_none());
        std::fs::write(&file, "{").unwrap();
        assert!(save_folder(&file, &[], None).is_err());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{");
        std::fs::remove_dir_all(root).unwrap();
    }
}
