use crate::apps;
use std::path::Path;
use std::process::Command;

pub fn run_suite_sync(paths_file: &Path) -> Result<(usize, usize), String> {
    let chosen = apps::load_paths(paths_file)?.apps;
    let (mut ran, mut failed) = (0, 0);
    for spec in apps::LAUNCH_APPS {
        let Some(exe) = apps::find_program(spec, &chosen) else {
            continue;
        };
        // A shared bin directory may have a different app's fuwa-syncd.
        let status = Command::new(exe).arg(fuwa_core::syncd::BACKGROUND_FLAG).status();
        if status.is_ok_and(|s| s.success()) {
            ran += 1;
        } else {
            failed += 1;
        }
    }
    Ok((ran, failed))
}
