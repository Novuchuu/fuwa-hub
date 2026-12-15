import { invoke } from '@tauri-apps/api/core';
import { hubReadToday, hubWriteCommand, inApp } from '@fuwa/core/native';

export { inApp, hubReadToday, hubWriteCommand };

export async function launchApp(hub: string): Promise<boolean> {
  if (!inApp()) return false;
  try {
    await invoke('launch_app', { hub });
    return true;
  } catch {
    return false;
  }
}

export type SyncStripNote = { detail: string; at: number };

export async function syncStrip(): Promise<SyncStripNote[]> {
  if (!inApp()) return [];
  try {
    const list = await invoke<SyncStripNote[]>('sync_strip');
    return Array.isArray(list) ? list : [];
  } catch {
    return [];
  }
}