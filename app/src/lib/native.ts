import { invoke } from '@tauri-apps/api/core';
import { inApp } from '@fuwa/core/native';
import type { QuickApp } from './apps';

export { inApp };

export type SyncNote = { detail: string; at: number };
type SyncResult = { ran: number; failed: number; notes: SyncNote[] };

function desktop<T>(command: string, args?: Record<string, unknown>) {
  if (!inApp()) throw new Error('Open Fuwa Hub on your desktop to use this action.');
  return invoke<T>(command, args);
}

export const launchApp = (hub: QuickApp, study = false) => desktop<void>('launch_app', { hub, study });
export const runSuiteSync = () => desktop<SyncResult>('sync_suite');
export const syncStrip = () => inApp() ? desktop<SyncNote[]>('sync_strip') : Promise.resolve([]);
export const getSuiteAwayFolder = () => desktop<string | null>('get_suite_away_folder');
export const setSuiteAwayFolder = (path: string | null) => desktop<void>('set_suite_away_folder', { path });

export async function pickFuwaRootFolder() {
  const { open } = await import('@tauri-apps/plugin-dialog');
  return open({ directory: true, multiple: false, title: 'Fuwa folder' });
}

export function message(error: unknown) {
  return error instanceof Error ? error.message : String(error);
}
