// @ts-nocheck
import path from "path";
import { fileURLToPath } from "url";
import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";

const appDir = path.dirname(fileURLToPath(import.meta.url));
const hubNodeModules = path.join(appDir, "node_modules");

// fuwa-core is a sibling path alias, not an npm package. Its .ts files import @tauri-apps/*
// like a normal app would, but under Nix there is no fuwa-core/node_modules — only the hub's.
const coreTauriPkgs = [
  "@tauri-apps/api",
  "@tauri-apps/plugin-notification",
  "@tauri-apps/plugin-haptics",
  "@tauri-apps/plugin-clipboard-manager",
];

const hubTauriAlias = coreTauriPkgs.map((pkg) => ({
  find: pkg,
  replacement: path.join(hubNodeModules, pkg),
}));

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [sveltekit()],
  build: { assetsInlineLimit: 0 }, // Keep local fonts compatible with the self-only font policy.
  resolve: { dedupe: coreTauriPkgs, alias: hubTauriAlias },
  // `npm test` runs the files named *.test.ts with Vitest, in a simulated browser.
  test: { environment: "jsdom", include: ["src/**/*.test.ts"] },
  // For `tauri dev`: keep Rust errors visible, and a fixed port of its own (Fuwa Focus 1420, Fuwa Note 1430, Fuwa Dev 1440).
  clearScreen: false,
  server: { port: 1450, strictPort: true, watch: { ignored: ["**/src-tauri/**"] }, fs: { allow: ["..", "../../fuwa-core"] } },
}));
