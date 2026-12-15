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