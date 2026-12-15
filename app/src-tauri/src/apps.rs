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

pub fn read_chosen(file: &Path) -> HashMapOverride {
    std::fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice::<HashMapOverride>(&b).ok())
        .unwrap_or_default()
}