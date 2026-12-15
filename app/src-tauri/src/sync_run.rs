//! One quiet `fuwa-syncd` (or `--fuwa-background`) pass per installed app.

use std::path::Path;
use std::process::Command;

use crate::apps;

fn quiet_sync_one(exe: &Path) {
    let helper = exe
        .parent()
        .map(|d| d.join(fuwa_core::syncd::helper_name()))
        .filter(|p| p.is_file());
    let status = if let Some(syncd) = helper {
        Command::new(syncd).status()
    } else {
        Command::new(exe).arg(fuwa_core::syncd::BACKGROUND_FLAG).status()
    };
    let _ = status;
}

/// Run a background sync pass for every app we can find. Respects each app's background-sync switch.
pub fn run_suite_sync(paths_file: &Path) -> usize {
    let chosen = apps::read_chosen(paths_file);
    let mut ran = 0usize;
    for spec in apps::LAUNCH_APPS {
        let Some(exe) = apps::find_program(spec, &chosen) else {
            continue;
        };
        quiet_sync_one(&exe);
        ran += 1;
    }
    ran
}