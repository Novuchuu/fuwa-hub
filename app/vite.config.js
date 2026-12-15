import { defineConfig } from "vite";
import { sveltekit } from "@sveltejs/kit/vite";

// https://vite.dev/config/
export default defineConfig(() => ({
  plugins: [sveltekit()],
  // `npm test` runs the files named *.test.ts with Vitest, in a simulated browser.
  test: { environment: "jsdom", include: ["src/**/*.test.ts"] },
  // For `tauri dev`: keep Rust errors visible, and a fixed port of its own (Fuwa Focus 1420, Fuwa Note 1430, Fuwa Dev 1440).
  clearScreen: false,
  server: { port: 1450, strictPort: true, watch: { ignored: ["**/src-tauri/**"] }, fs: { allow: ["..", "../../fuwa-core"] } },
}));
