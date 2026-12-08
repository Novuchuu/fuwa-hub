# AGENTS.md — Fuwa Hub

Read this file before exploring the tree. This repo is small (~50 tracked files); most work lives under `app/`.

## What this repo is

**Fuwa Hub** is Novu's desktop shell for the Fuwa productivity apps (Focus, Note, Plan): one Tauri 2 window with tabs, optional side-by-side panes, and keyboard shortcuts. The hub is only a **container**—it finds or starts each app's `.exe`, docks its real Win32 window inside the hub with `SetParent` (`dock.rs`), and undocks on exit. Installed apps keep their own data, sync, ports, and updates unchanged. Fuwa as a whole is local-first and anime-styled (Rust + SvelteKit + Tauri on desktop; sibling repos add Android). Data stays on the user's machines; networking in those apps is for syncing between the owner's own devices only. Do **not** add telemetry, cloud backends, sign-in, or accounts to the hub or piggyback on app traffic. This repository is **Windows-only** for docking; there is no Android target here. README notes it is built for Novu's own PC, not a public product release.

## Architecture map

```
/workspace
├── fuwa-app.json          # Fuwa Dev metadata (slug fuwa-hub, repo, colors) for "Update this PC"
├── Install Fuwa Hub.bat   # Launches tools/updater.ps1 (GUI build + install)
├── Update desktop app.bat # Same updater after code changes
├── CHANGELOG.md
├── README.md
├── tools/
│   ├── updater.ps1        # npm ci (if needed) → tauri build nsis → install to %LOCALAPPDATA%\Fuwa Hub
│   └── install-plain.bat  # Console equivalent; troubleshooting
└── app/                   # SvelteKit + Tauri project (run npm scripts here)
    ├── package.json
    ├── src/
    │   ├── routes/+page.svelte   # Shell UI: tabs, panes, shortcuts sheet
    │   ├── lib/hub.ts, api.ts      # Tab/split/shortcut state (unit-tested)
    │   └── tests/hub.test.ts
    ├── static/apps/                # Tab icons
    └── src-tauri/
        ├── Cargo.toml, tauri.conf.json
        ├── rustfmt.toml            # max_width 140
        ├── capabilities/default.json
        └── src/
            ├── lib.rs              # Tauri commands, plugins, lifecycle
            ├── apps.rs             # Slugs, install paths, paths.json
            ├── dock.rs             # Windows HWND docking + input hooks
            └── keys.rs             # Shortcut → event names
```

**fuwa-core** — Not a dependency of this repo. Shared sync, saving, backups, and theming live in the separate **fuwa-core** crate used by Focus/Note/Plan/Dev, not by the hub.

**fuwa-dev** — Not vendored here. Root `fuwa-app.json` registers the hub with Fuwa Dev (install/update flows). Rust `open_dev` starts `fuwa-dev.exe` from the usual `%LOCALAPPDATA%` layout. Release builds and signing for published Fuwa artifacts are driven from **fuwa-dev** on Novu's machine (`make-release`), not from this tree.

**CI** — No `.github/workflows` in this repository. Validation is manual / local via `npm run verify` (see below).

## Commands

Run from `app/` unless noted. Requires **Node.js** and **Rust** (edition **2024** in `Cargo.toml`).

| Command | What it does |
| --- | --- |
| `npm ci` | Install frontend deps (updater runs this if `node_modules` missing) |
| `npm run dev` | SvelteKit dev server (Tauri `beforeDevCommand`; dev URL port **1450**) |
| `npm run tauri dev` | Full desktop dev loop |
| `npm run check` | `svelte-check` after `svelte-kit sync` |
| `npm test` | Vitest (`src/tests/hub.test.ts`) |
| `npm run build` | Production Vite build → `app/build` |
| `npm run verify` | **check → test → build** (README's pre-PR gate) |
| `npm run tauri build -- --bundles nsis` | Release installer (what `tools/updater.ps1` uses) |
| `cargo fmt` | Format Rust (`app/src-tauri`, uses `rustfmt.toml`) |
| `cargo test` | Rust unit tests in `apps.rs` (and any others added) |
| `powershell -File tools/updater.ps1 -SelfTest` | Smoke-test updater phase parsing (Windows) |

**Desktop install (Windows):** repo-root `Install Fuwa Hub.bat` or `Update desktop app.bat` → `tools/updater.ps1`. Fallback: `tools/install-plain.bat`.

**Android:** Not applicable to fuwa-hub.

## Release

Personal install path is the updater scripts above. For versioned releases aligned with the rest of Fuwa:

1. Bump version consistently in `app/package.json`, `app/src-tauri/Cargo.toml`, and `app/src-tauri/tauri.conf.json` (currently aligned at `0.1.0`).
2. Add a `CHANGELOG.md` section (keep user-facing notes; match existing tone).
3. If shipping through Fuwa Dev's release train: tag **`vX.Y.Z`**, update release notes / whatsNew in fuwa-dev as that repo documents, and run **`make-release` on Novu's PC** via fuwa-dev. Published artifacts use minisign on **`SHA256SUMS.txt`** there—not in this repo.
4. Never commit, log, or print signing keys, keystores, passwords, or minisign secrets. **Do not create a new keystore.**

Agents do not run full release builds or signing in cloud CI unless explicitly asked.

## Conventions

- **Docs and comments:** Plain, exact English (see module headers in `lib.rs`, `apps.rs`, README). Prefer explaining user-visible behavior over implementation jargon.
- **Commits:** Short imperative subject; body when the change needs context (see git history, e.g. hub 0.1.0 feature commit). Reference related fuwa-dev PRs in the body when relevant.
- **PRs:** Small, focused diffs; run `npm run verify` in `app/` before opening. No merge bots unless requested.
- **TypeScript:** Svelte 5, strict checking via `npm run check`. Keep view logic in `hub.ts` testable without Tauri.
- **Rust:** `windows-sys` only under `cfg(windows)`; release profile favors fast rebuilds (`lto = false`, `opt-level = 2`). Use `cargo fmt` before Rust changes.
- **Guard scripts:** Sibling Fuwa app repos use Android JNI / R8 guard scripts; **this repo has none.** Do not add JNI or Proguard rules here.

## Gotchas

- Docking requires **Windows**. `can_dock()` / `ensure` error on other OSes; non-Windows builds are for UI work only.
- App lookup: default `%LOCALAPPDATA%\<App Name>\<slug>.exe` or `<name>.exe`; overrides in hub data dir **`paths.json`** (atomic write via `.tmp` rename).
- `ensure` is serialized with a mutex so double-clicks do not spawn two copies of an app.
- Hub shortcuts (Ctrl+Tab, Ctrl+PgDn/PgUp, Ctrl+1–3, Ctrl+\\, etc.) only apply while the hub is focused—by design.
- Closing the hub **undocks** apps (minimized own windows); it does not quit them.
- Tauri plugins in use: `single-instance`, `dialog` (Find it… file picker).
- Updater kills `fuwa-hub.exe` before install so windows are handed back cleanly.
- Dev server port **1450** is fixed in `tauri.conf.json`; avoid clashes with Fuwa apps' ports in sibling repos.

When install commands, directory layout, or release steps change, update this file in the same PR.