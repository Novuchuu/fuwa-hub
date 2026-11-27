// The hub's commands (src-tauri/src/lib.rs), typed. Outside the app (a plain browser while designing) they do
// nothing, so the page still draws.
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export const inApp = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface AppState {
  slug: string;
  name: string;
  found: boolean;
  docked: boolean;
}

export interface Pane {
  slug: string;
  x: number;
  y: number;
  w: number;
  h: number;
}

const call = <T>(cmd: string, args?: Record<string, unknown>, otherwise?: T): Promise<T> =>
  inApp ? invoke<T>(cmd, args) : Promise.resolve(otherwise as T);

export const appsState = () => call<AppState[]>("apps_state", {}, []);
export const canDock = () => call<boolean>("can_dock", {}, false);
export const ensure = (slug: string) => call<void>("ensure", { slug });
export const place = (panes: Pane[], focus: string | null) => call<void>("place", { panes, focus });
export const hideAll = () => call<void>("hide_all");
export const findIt = (slug: string) => call<boolean>("find_it", { slug }, false);
export const openDev = () => call<void>("open_dev");

export function on<T>(event: string, f: (payload: T) => void): Promise<UnlistenFn> {
  return inApp ? listen<T>(event, (e) => f(e.payload)) : Promise.resolve(() => {});
}
