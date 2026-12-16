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

fn local_app_data() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    }
    #[cfg(not(windows))]
    {
        if let Some(x) = std::env::var_os("XDG_DATA_HOME") {
            if !x.is_empty() {
                return Some(PathBuf::from(x).join("..").join("share"));
            }
        }
        return std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share"));
    }
}

pub fn find_program(app: &LaunchApp, chosen: &HashMapOverride) -> Option<PathBuf> {
    if let Some(p) = chosen.get(app.slug).filter(|p| p.is_file()) {
        return Some(p.clone());
    }
    if let Some(path) = path_in_path(app) {
        return Some(path);
    }
    let local = local_app_data()?;
    for bin in app.bins {
        #[cfg(windows)]
        {
            let dir = local.join(app.name);
            for stem in [*bin, app.slug] {
                let exe = dir.join(format!("{stem}.exe"));
                if exe.is_file() {
                    return Some(exe);
                }
            }
        }
        #[cfg(not(windows))]
        {
            let exe = local.join(bin);
            if exe.is_file() {
                return Some(exe);
            }
        }
    }
    None
}

fn path_in_path(app: &LaunchApp) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for bin in app.bins {
            let candidate = dir.join(bin);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub type HashMapOverride = std::collections::HashMap<String, PathBuf>;

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct PathsFile {
    #[serde(default)]
    pub apps: HashMapOverride,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub away_folder: Option<String>,
}

pub fn load_paths(file: &Path) -> PathsFile {
    let Ok(bytes) = std::fs::read(file) else {
        return PathsFile::default();
    };
    if let Ok(store) = serde_json::from_slice::<PathsFile>(&bytes) {
        return store;
    }
    if let Ok(legacy) = serde_json::from_slice::<HashMapOverride>(&bytes) {
        return PathsFile {
            apps: legacy,
            away_folder: None,
        };
    }
    PathsFile::default()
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

pub fn read_chosen(file: &Path) -> HashMapOverride {
    load_paths(file).apps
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
        return std::env::var_os("HOME")
            .map(|h| PathBuf::from(h).join("Library/Application Support"));
    }
}

pub fn app_data_for_slug(slug: &str) -> Option<PathBuf> {
    let data_home = data_home()?;
    let id = match slug {
        "fuwa-focus" => "app.fuwafocus",
        "fuwa-plan" => "com.novuchuu.fuwaplan",
        "fuwa-note" => "app.fuwanote",
        "fuwa-cards" => "app.fuwacards",
        _ => return None,
    };
    let path = data_home.join(id);
    if path.is_dir() { Some(path) } else { None }
}

pub fn sync_dir_for_slug(slug: &str) -> Option<PathBuf> {
    app_data_for_slug(slug).map(|d| d.join("sync"))
}

pub fn ensure_sync_dir(slug: &str) -> Result<PathBuf, String> {
    let data_home = data_home().ok_or("Home folder unknown.")?;
    let id = match slug {
        "fuwa-focus" => "app.fuwafocus",
        "fuwa-plan" => "com.novuchuu.fuwaplan",
        "fuwa-note" => "app.fuwanote",
        "fuwa-cards" => "app.fuwacards",
        _ => return Err("unknown app".into()),
    };
    let sync = data_home.join(id).join("sync");
    std::fs::create_dir_all(&sync).map_err(|e| e.to_string())?;
    Ok(sync)
}