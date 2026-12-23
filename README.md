# Fuwa Hub

A personal desktop dashboard for Fuwa Focus, Plan, Note and Cards on Linux and Windows. Open each app once to populate its daily summary. Each app keeps its own data and handles its own sync.

## Using the dashboard

- Click an app tile to launch it. **Today** combines scheduled items, habits, the current session, card reviews and recent note previews. **Anytime** lists open Focus tasks.
- **Quick add** queues a task, habit, event, note or card on this computer. An event like `Class Fri 2-4pm` shows a date and time preview. For a card, select a deck and enter both sides.
- **Waiting for** means an app has changes to process. Open the app and check that Hub commands are enabled. Review notes in Note to see their full text.
- **Sync** runs the installed apps’ background checks. Each app respects its background sync setting. The footer shows the latest recorded sync message when available.
- **Away folder** optionally configures the same root folder for all four apps. Each keeps its encrypted files in a separate subfolder. To copy them to another device, use a folder already synced by your file provider.
- Press **?** for shortcuts. Press **T** to switch between Fuwa and Dango, or **Shift+T** to change the light, dark or automatic setting.

## Install and develop

Keep `fuwa-core` beside `fuwa-hub`. On Windows, use **Install Fuwa Hub.bat** or **Update desktop app.bat** with Node.js and Rust installed. On x86-64 Linux with flakes enabled, run `nix run .` in this repository.

For development, run `npm ci` in `../fuwa-core` and in `app`. From `app`, use `npm run tauri dev` for desktop features or `npm run dev` for a browser preview. Run `npm run verify` for frontend checks and `cargo test` in `app/src-tauri` for native tests.

**Releases:** daily Windows installs use the `.bat` updaters above. A tagged GitHub release uses `build-all.bat` and `make-release.bat` with `../fuwa-dev` and a `CHANGELOG.md` section for that version (`AGENTS.md` Release).

Hub looks for executables on PATH, then in `~/.local/bin` on Linux or the app’s folder under `%LOCALAPPDATA%` on Windows. Custom absolute paths in the Hub data folder’s `paths.json` take precedence. Use the `apps` object with keys such as `fuwa-focus` and `fuwa-cards`.
