# AGENTS.md — Fuwa Hub

Read this file before exploring the tree. This repo is small (~50 tracked files); most work lives under `app/`.

## What this repo is

**Fuwa Hub** is Novu’s personal Linux and Windows desktop dashboard for Focus, Plan, Note and Cards. Installed apps keep their own data, sync, ports and updates. The dashboard displays local summaries and queues commands for each app. Do **not** add telemetry, cloud backends, sign-in, or accounts to the hub or piggyback on app traffic. There is no Android target here.

## Architecture map

- `app/src/routes/+page.svelte` displays the dashboard. `app/src/lib` contains the dialogs, shortcuts, themes, timeline, pending changes and native bridge. Tests live in `app/src/tests`.
- `app/src-tauri/src/lib.rs` registers commands. `apps.rs` handles paths and away folder settings. `sync_run.rs` starts each installed app with its background flag.
- `../fuwa-core` supplies the Rust crate and TypeScript modules for local commands, summaries, dates, and appearance.
- `fuwa-app.json` registers the dashboard with Fuwa Dev. The Windows install scripts call `tools/updater.ps1`. Linux packaging uses `flake.nix` and `nix/package.nix`.
- `.github/workflows/ci.yml` checks the frontend, Rust, desktop build and Nix package.

## Commands

Run from `app/` unless noted. Requires **Node.js** and **Rust** (edition **2024** in `Cargo.toml`).

| Command | What it does |
| --- | --- |
| `npm ci` | Install frontend deps here and in the sibling fuwa-core repository |
| `npm run dev` | SvelteKit dev server (Tauri `beforeDevCommand`; dev URL port **1450**) |
| `npm run tauri dev` | Full desktop dev loop |
| `npm run check` | `svelte-check` after `svelte-kit sync` |
| `npm test` | Vitest (`src/tests`) |
| `npm run build` | Production Vite build → `app/build` |
| `npm run verify` | **check → test → build** (README's pre-PR gate) |
| `npm run tauri build -- --bundles nsis` | Release installer (what `tools/updater.ps1` and `build-all.bat` use) |
| `python3 tools/bump-version.py X.Y.Z` | Bump version in all manifest files (needs `../fuwa-dev` like other Fuwa apps) |
| `build-all.bat` | Windows installer into `release\<version>\` plus signed `SHA256SUMS.txt` (desktop only) |
| `make-release.bat` | Fetch `main`, build, publish GitHub release `v<version>` (needs `../fuwa-dev`, Git, `gh`) |
| `cargo fmt` | Format Rust (`app/src-tauri`, uses `rustfmt.toml`) |
| `cargo test` | Rust unit tests in `apps.rs` (and any others added) |
| `powershell -File tools/updater.ps1 -SelfTest` | Smoke-test updater phase parsing (Windows) |

**Desktop install (Windows):** repo-root `Install Fuwa Hub.bat` or `Update desktop app.bat` → `tools/updater.ps1`. Fallback: `tools/install-plain.bat`.

**Android:** Not applicable to fuwa-hub.

## Release

Personal install on Windows is **Install Fuwa Hub.bat** / **Update desktop app.bat** (`tools/updater.ps1`). They expect `fuwa-core` as a sibling folder and will clone it with the GitHub CLI when it is missing.

Versioned GitHub releases (Windows installer only; no Android):

1. `python3 tools/bump-version.py X.Y.Z` with `../fuwa-dev` and `../fuwa-core` beside this repo (same bump script as the other Fuwa apps).
2. Add a `CHANGELOG.md` section for that version.
3. On the release PC: `build-all.bat`, then `make-release.bat` (or `make-release.bat nobuild` after a fresh build). Both call `../fuwa-dev/tools/shared/sign-sums.bat`; the minisign secret stays in `signing\fuwa-release.key`, never in git.
4. If the suite release train also lists Hub in fuwa-dev, update whatsNew there when that repo documents.

Never commit, log, or print signing keys, keystores, passwords, or minisign secrets. **Do not create a new keystore.**

Agents do not run full release builds or signing in cloud CI unless explicitly asked.

## Conventions

- **Docs and comments:** Plain, exact English (see module headers in `lib.rs`, `apps.rs`, README). Prefer explaining user-visible behavior over implementation jargon.
- **Commits:** Short imperative subject; body when the change needs context (see git history, e.g. hub 0.1.0 feature commit). Reference related fuwa-dev PRs in the body when relevant.
- **PRs:** Small, focused diffs; run `npm run verify` in `app/` before opening. No merge bots unless requested.
- **TypeScript:** Svelte 5, strict checking via `npm run check`. Keep view logic in `hub.ts` testable without Tauri.
- **Rust:** `windows-sys` only under `cfg(windows)`; release profile favors fast rebuilds (`lto = false`, `opt-level = 2`). Use `cargo fmt` before Rust changes.
- **Guard scripts:** Sibling Fuwa app repos use Android JNI / R8 guard scripts; **this repo has none.** Do not add JNI or Proguard rules here.

## Gotchas

- Keep `paths.json` compatible with older flat app path maps. Check overrides before PATH and the platform install directory.
- App summaries can be stale or truncated. Only offer operations that the receiving app supports.
- Dev server port **1450** is fixed in `tauri.conf.json`. Avoid clashes with Fuwa apps’ ports in sibling repos.

When install commands, directory layout, or release steps change, update this file in the same PR.