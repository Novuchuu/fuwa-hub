/** Hub theme family + light/dark (manual or system). */
export type HubFamily = 'fuwa' | 'dango';
export type ToneMode = 'system' | 'light' | 'dark';

const KEY_FAMILY = 'fuwa-hub:theme';
const KEY_MODE = 'fuwa-hub:mode';

export function loadFamily(): HubFamily {
  try {
    const v = localStorage.getItem(KEY_FAMILY);
    return v === 'dango' ? 'dango' : 'fuwa';
  } catch {
    return 'fuwa';
  }
}

export function saveFamily(f: HubFamily): void {
  try {
    localStorage.setItem(KEY_FAMILY, f);
  } catch {
    /* */
  }
}

export function loadToneMode(): ToneMode {
  try {
    const v = localStorage.getItem(KEY_MODE);
    if (v === 'light' || v === 'dark' || v === 'system') return v;
  } catch {
    /* */
  }
  return 'system';
}

export function saveToneMode(m: ToneMode): void {
  try {
    localStorage.setItem(KEY_MODE, m);
  } catch {
    /* */
  }
}

export function cycleToneMode(mode: ToneMode): ToneMode {
  const order: ToneMode[] = ['system', 'light', 'dark'];
  const i = order.indexOf(mode);
  return order[(i + 1) % order.length]!;
}

function prefersDark(): boolean {
  return typeof matchMedia !== 'undefined' && matchMedia('(prefers-color-scheme: dark)').matches;
}

/** Apply `data-hub-theme`, `data-skin`, and `data-hub-tone` on `<html>`. */
export function applyHubTheme(family: HubFamily, mode: ToneMode): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  root.dataset.hubTheme = family;
  root.dataset.hubTone = mode;
  const dark = mode === 'dark' || (mode === 'system' && prefersDark());
  if (family === 'fuwa') {
    root.dataset.skin = dark ? 'night' : 'bouquet';
  } else {
    root.dataset.skin = dark ? 'dango-dark' : 'dango-light';
  }
}

export function toneLabel(mode: ToneMode): string {
  if (mode === 'system') return 'auto';
  return mode;
}