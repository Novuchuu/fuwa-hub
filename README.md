# Fuwa Hub ✿

One gentle window for **Focus**, **Plan**, **Note**, and **Cards** on your PC. Open each app once and Hub learns today’s summary; your notes, decks, and timers still live in the apps themselves.

<p align="center">
  <img src="docs/images/hub-hero-promo.jpg" alt="Fuwa Hub — Focus, Plan, Note, and Cards in one soft dashboard" width="900" />
</p>

<p align="center">
  <img src="docs/images/hub-dashboard.png" alt="Fuwa Hub dashboard — app tiles, Today and Anytime panels" width="900" />
</p>

*Screenshot from the Hub UI with sample today summaries (Focus, Plan, Note, Cards); your install fills these from the apps on your PC.*

Hub is **local-first**: no account, no cloud backend, no telemetry. It reads summary files the apps write on this machine and queues commands they can pick up when you open them.

## What you can do here

| | |
| --- | --- |
| **Open an app** | Click a tile — Focus, Plan, Note, or Cards — to launch it. |
| **Today** | Scheduled items, habits, the current Focus session, card reviews, and recent note previews on one rail. |
| **Anytime** | Open Focus tasks that are not tied to a time slot. |
| **Quick add** | Queue a task, habit, event, note, or card on this computer. Something like `Class Fri 2-4pm` shows a date and time preview; for a card, pick a deck and both sides. |
| **Waiting for…** | An app has Hub changes still to process. Open it and make sure Hub commands are enabled. Open Note for full note text. |
| **Sync** | Runs each installed app’s background sync (respecting its own setting). The footer shows the latest sync message when there is one. |
| **Away folder** | Optionally point all four apps at the same root folder; each keeps encrypted data in its own subfolder. Use a path your file sync already mirrors to move between devices. |

<p align="center">
  <img src="docs/images/hub-quick-add.png" alt="Quick add — task, habit, event, note, or card" width="720" />
</p>

**Shortcuts:** press **?** in the app for the full list. **T** switches Fuwa ↔ Dango; **Shift+T** cycles light, dark, or follow-system.

## Install and develop

Keep **`fuwa-core`** in a folder next to **`fuwa-hub`** (same layout as the other Fuwa apps).

- **Windows** — with Node.js and Rust installed, double-click **Install Fuwa Hub.bat** or **Update desktop app.bat**. The updaters expect `fuwa-core` as a sibling folder; if it is missing and you have the GitHub CLI, they can clone `Novuchuu/fuwa-core` for you.
- **Linux (x86-64, flakes enabled)** — from this repo: `nix run .`

**Development:** `npm ci` in `../fuwa-core` and in `app`. From `app`, use `npm run tauri dev` for the full desktop loop or `npm run dev` for a browser preview on [http://localhost:1450](http://localhost:1450). Before a PR: `npm run verify` here and `cargo test` in `app/src-tauri`.

**Releases:** daily Windows installs use the `.bat` updaters above. A tagged GitHub release uses `build-all.bat` and `make-release.bat` with `../fuwa-dev` and a `CHANGELOG.md` section for that version (`AGENTS.md` Release).

### Finding your apps

Hub looks for executables on **PATH**, then `~/.local/bin` on Linux or each app’s folder under `%LOCALAPPDATA%` on Windows. Custom absolute paths in the Hub data folder’s **`paths.json`** take precedence. Use the `apps` object with keys such as `fuwa-focus` and `fuwa-cards`.

## Where things live

    Install Fuwa Hub.bat    build and install (Windows)
    Update desktop app.bat  rebuild after code changes
    build-all.bat           Windows installer into release\<version>\ (signed SHA256SUMS)
    make-release.bat        publish a tagged GitHub release from the release PC
    app/                    dashboard UI and Tauri shell
    tools/updater.ps1       what the .bat files call
    flake.nix, nix/         Nix package for Linux
    CHANGELOG.md            version history
    AGENTS.md               commands, release steps, architecture

Made for Novu’s Fuwa suite — soft tools that stay on your machine.
