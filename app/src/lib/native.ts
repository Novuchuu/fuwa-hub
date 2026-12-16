import { invoke } from '@tauri-apps/api/core';
import { hubReadToday, hubWriteCommand, inApp } from '@fuwa/core/native';

export { inApp, hubReadToday, hubWriteCommand };

export type LaunchOpts = { study?: boolean };

export async function launchApp(hub: string, opts?: LaunchOpts): Promise<boolean> {
  if (!inApp()) return false;
  try {
    await invoke('launch_app', { hub, study: opts?.study === true });
    return true;
  } catch {
    return false;
  }
}

export type SyncStripNote = { detail: string; at: number };

export async function runSuiteSync(): Promise<{ ran: number; notes: SyncStripNote[] }> {
  if (!inApp()) return { ran: 0, notes: [] };
  try {
    return await invoke<{ ran: number; notes: SyncStripNote[] }>('sync_suite');
  } catch {
    return { ran: 0, notes: [] };
  }
}

export async function syncStrip(): Promise<SyncStripNote[]> {
  if (!inApp()) return [];
  try {
    const list = await invoke<SyncStripNote[]>('sync_strip');
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}

export type SuiteAwayState = { path: string; on: boolean };

export async function getSuiteAwayFolder(): Promise<SuiteAwayState> {
  if (!inApp()) return { path: '', on: false };
  try {
    return await invoke<SuiteAwayState>('get_suite_away_folder');
  } catch {
    return { path: '', on: false };
  }
}

export async function setSuiteAwayFolder(path: string | null): Promise<void> {
  if (!inApp()) return;
  await invoke('set_suite_away_folder', { path });
}

export async function pickFuwaRootFolder(): Promise<string | null> {
  if (!inApp()) return null;
  try {
    const { open } = await import('@tauri-apps/plugin-dialog');
    const picked = await open({ directory: true, multiple: false, title: 'Fuwa folder' });
    if (picked == null) return null;
    const p = Array.isArray(picked) ? picked[0] : picked;
    return typeof p === 'string' ? p : null;
  } catch {
    return null;
  }
}