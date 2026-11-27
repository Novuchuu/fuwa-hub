# Fuwa Hub: where things stand (27 November 2026)

Written so that anyone picking this up, you or an assistant, can carry on without the earlier chats. The design is
the "Fuwa Hub: launcher vs hub" canvas, row "Picked": tabs on top plus side by side.

| Piece | State |
| --- | --- |
| Page (SvelteKit 5 + TypeScript) | Built. Type check, 14 tests and the production build pass. |
| Native (Rust, Tauri 2) | Compiles for Windows (checked from Linux with `cargo check --target x86_64-pc-windows-gnu`, clippy clean). The `apps.rs` and `keys.rs` tests pass. |
| On Windows | **Not run yet.** Nothing here has been tried on a real PC. |

## Try first

1. `Install Fuwa Hub.bat`, then open it. Focus should open inside the hub within a few seconds.
2. Click Note and Plan, then **Side by side**. Try every shortcut while an app has the cursor.
3. Close the hub: the apps should come back as their own windows (minimized).

## Known risks (it's a Windows trick, good enough for one PC)

- If the hub crashes or is killed, Windows closes the windows it was holding, which closes those apps. The updater
  closes the hub gently first so this doesn't happen during an update. Focus and Note recover drafts and timers.
- Some apps draw oddly or lose keyboard focus as child windows. If an app looks wrong, resizing the hub usually
  redraws it.
- The apps' own minimum sizes may fight a narrow side-by-side pane.
- Plan has no Windows installer yet, so its tab shows **Find it…** until it does.
