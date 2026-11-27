# Fuwa Hub

Fuwa Focus, Fuwa Note and Fuwa Plan in one window on the PC. Just for my own PC: not meant for release.

The hub is only a container. It opens the installed apps (or finds them if they're already open) and holds their
real windows inside its own. The apps don't change at all: each one keeps its own data, sync, ports and updates.

## Using it

- The tabs at the top switch apps. **Side by side** shows two at once; the side with the coloured outline has the
  keyboard (click a side to give it the keyboard).
- Closing the hub never closes an app: each gets its own window back, minimized.
- If an app isn't installed where the hub looks (`%LOCALAPPDATA%\<app name>\`), its pane offers **Find it…** to
  pick its `.exe` once. The choice is kept in `paths.json` in the hub's data folder.

| Shortcut | What it does |
| --- | --- |
| Ctrl+Tab | Back to the last app (side by side: the other side) |
| Ctrl+PgDn / Ctrl+PgUp | Next / previous app |
| Ctrl+1 / 2 / 3 | Focus / Note / Plan |
| Ctrl+\ | Side by side on or off |
| Ctrl+Shift+\ | Swap the sides |
| Ctrl+/ | The list of shortcuts |

The shortcuts only work while the hub is the window in front, so Ctrl+Tab still works normally in other programs.

## Install

Double-click **`Install Fuwa Hub.bat`**. The same small window as the Fuwa apps' updater builds the hub, installs it
and opens it. Run it (or **`Update desktop app.bat`**) again after changing the code. It needs Node.js and Rust,
like the Fuwa apps. Fuwa Dev can also do **Update this PC** for it, thanks to `fuwa-app.json`.

## How it works

| Piece | What it does |
| --- | --- |
| `app/src/routes/+page.svelte` | The window: top bar, panes, the shortcuts list. The panes are placeholders: each app's window is laid exactly over its pane. |
| `app/src/lib/hub.ts` | Which apps are showing and what each shortcut does to that (tested in `src/tests/hub.test.ts`). |
| `app/src-tauri/src/dock.rs` | Windows only. Finds an app's window by its program's path and adopts it as a child window with `SetParent`; watches the keyboard and mouse for the shortcuts and for clicks on a side. |
| `app/src-tauri/src/apps.rs` | Where each app is installed, and `paths.json`. |
| `app/src-tauri/src/keys.rs` | Which key presses are the hub's. |

Checks: `npm run verify` in `app` (type check, tests, build).
