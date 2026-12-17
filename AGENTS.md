# Fuwa Hub

Hub docks existing Windows app windows. Each app owns its data, sync and updates. Keep Hub local, with no telemetry, accounts, cloud backend or interception of app traffic.

## Development

- In `app/`, run `npm ci`, then `npm run dev` (1450) or `npm run tauri dev`. Run `npm run verify` before a PR. Leave automated merging off unless requested.
- In `app/src-tauri/`, run `cargo fmt` and `cargo test`. Keep Windows APIs behind `cfg(windows)`. Other platforms support UI work only. There is no Android target.
- Keep `hub.ts` testable without Tauri. Test docking on Windows, including double-clicks, shortcuts and closing the hub.

## Window handling

- Serialize `ensure` to prevent duplicate launches. Save executable overrides in `paths.json` using a temporary file and atomic rename.
- Handle shortcuts only while Hub has focus. When Hub closes, undock and minimize hosted apps so they keep running. Stop Hub before updating it.

## Installation

Use `tools/updater.ps1` for personal installs. For a versioned release, align the npm, Cargo and Tauri versions and update `CHANGELOG.md`. Fuwa Dev handles signing `SHA256SUMS.txt` on the signing PC.

Only run full release builds or signing in cloud CI when explicitly requested. Never log or commit keys, keystores or passwords. Never create a keystore.
