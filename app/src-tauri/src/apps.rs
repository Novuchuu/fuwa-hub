//! Which apps the hub holds, and where each one's program is on this PC.
//!
//! The Fuwa installers put an app in %LOCALAPPDATA%\<its name>\ (for example
//! C:\Users\you\AppData\Local\Fuwa Focus\fuwa-focus.exe), so that's where the hub looks first. If an app lives
//! somewhere else, "Find it…" lets you pick its .exe once, and the choice is kept in paths.json in the hub's own
//! data folder.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// One app the hub can hold. `slug` is the same as in the app's fuwa-app.json.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HubApp {
    pub slug: &'static str,
    pub name: &'static str,
}

/// The apps shown as tabs, in tab order.
pub const APPS: [HubApp; 3] = [
    HubApp {
        slug: "fuwa-focus",
        name: "Fuwa Focus",
    },
    HubApp {
        slug: "fuwa-note",
        name: "Fuwa Note",
    },
    HubApp {
        slug: "fuwa-plan",
        name: "Fuwa Plan",
    },
];

/// Fuwa Dev isn't docked: the hub only opens it in its own window.
pub const DEV: HubApp = HubApp {
    slug: "fuwa-dev",
    name: "Fuwa Dev",
};

pub fn by_slug(slug: &str) -> Option<HubApp> {
    APPS.iter().chain(std::iter::once(&DEV)).copied().find(|a| a.slug == slug)
}

/// Where the installer usually puts the app: the folder is the app's name, the program is its slug
/// (or, with some Tauri versions, its name).
pub fn usual_places(app: HubApp, local_app_data: &Path) -> Vec<PathBuf> {
    let dir = local_app_data.join(app.name);
    vec![dir.join(format!("{}.exe", app.slug)), dir.join(format!("{}.exe", app.name))]
}

/// The program to start for `app`: the one picked with "Find it…" if it still exists, else the usual place.
pub fn find_exe(app: HubApp, chosen: &HashMap<String, PathBuf>, local_app_data: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = chosen.get(app.slug).filter(|p| p.is_file()) {
        return Some(p.clone());
    }
    usual_places(app, local_app_data?).into_iter().find(|p| p.is_file())
}

/// paths.json: { "fuwa-plan": "D:\\Apps\\Fuwa Plan\\fuwa-plan.exe" }. Anything odd in it is ignored.
pub fn read_chosen(file: &Path) -> HashMap<String, PathBuf> {
    std::fs::read(file)
        .ok()
        .and_then(|b| serde_json::from_slice::<HashMap<String, PathBuf>>(&b).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|(slug, p)| by_slug(slug).is_some() && is_program(p))
        .collect()
}

pub fn write_chosen(file: &Path, chosen: &HashMap<String, PathBuf>) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_vec_pretty(chosen).map_err(|e| e.to_string())?;
    // Write a new file, then swap it in, so a crash never leaves half a file.
    let tmp = file.with_extension("json.tmp");
    std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| e.to_string())
}

/// Only full paths to an .exe are accepted as a program.
pub fn is_program(p: &Path) -> bool {
    p.is_absolute()
        && p.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fuwa-hub-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn finds_the_installed_app_by_slug_or_name() {
        let local = temp("usual");
        std::fs::create_dir_all(local.join("Fuwa Focus")).unwrap();
        std::fs::write(local.join("Fuwa Focus").join("fuwa-focus.exe"), b"").unwrap();
        std::fs::create_dir_all(local.join("Fuwa Note")).unwrap();
        std::fs::write(local.join("Fuwa Note").join("Fuwa Note.exe"), b"").unwrap();
        let none = HashMap::new();
        assert_eq!(
            find_exe(APPS[0], &none, Some(&local)),
            Some(local.join("Fuwa Focus").join("fuwa-focus.exe"))
        );
        assert_eq!(
            find_exe(APPS[1], &none, Some(&local)),
            Some(local.join("Fuwa Note").join("Fuwa Note.exe"))
        );
        assert_eq!(find_exe(APPS[2], &none, Some(&local)), None);
        assert_eq!(find_exe(APPS[0], &none, None), None);
    }

    #[test]
    fn a_picked_program_wins_while_it_exists() {
        let local = temp("picked");
        let picked = local.join("elsewhere.exe");
        std::fs::write(&picked, b"").unwrap();
        let mut chosen = HashMap::new();
        chosen.insert("fuwa-plan".to_string(), picked.clone());
        assert_eq!(find_exe(APPS[2], &chosen, Some(&local)), Some(picked.clone()));
        std::fs::remove_file(&picked).unwrap();
        assert_eq!(find_exe(APPS[2], &chosen, Some(&local)), None);
    }

    #[test]
    fn paths_file_round_trips_and_drops_junk() {
        let dir = temp("file");
        let file = dir.join("paths.json");
        let mut chosen = HashMap::new();
        chosen.insert("fuwa-note".to_string(), dir.join("note.exe"));
        write_chosen(&file, &chosen).unwrap();
        assert_eq!(read_chosen(&file), chosen);
        std::fs::write(&file, br#"{"fuwa-note":"relative.exe","nope":"/x.exe","fuwa-plan":"/a/plan.txt"}"#).unwrap();
        assert!(read_chosen(&file).is_empty());
        std::fs::write(&file, b"not json").unwrap();
        assert!(read_chosen(&file).is_empty());
    }

    #[test]
    fn dev_is_known_but_not_a_tab() {
        assert_eq!(by_slug("fuwa-dev"), Some(DEV));
        assert!(!APPS.contains(&DEV));
        assert_eq!(by_slug("../evil"), None);
    }
}
