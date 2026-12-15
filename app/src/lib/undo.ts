import { writeHubCommand } from '@fuwa/core/hub';
import type { HubApp, HubEntity, HubOp } from '@fuwa/core/hub';

export type UndoEntry = {
  at: number;
  label: string;
  run: () => Promise<void>;
};

const TOAST_MS = 8000;
let undo: UndoEntry | null = null;
let timer: ReturnType<typeof setTimeout> | undefined;

export function peekUndo(): UndoEntry | null {
  return undo;
}

export function pushUndo(entry: Omit<UndoEntry, 'at'>): void {
  if (timer) clearTimeout(timer);
  undo = { ...entry, at: Date.now() };
  timer = setTimeout(() => {
    undo = null;
  }, TOAST_MS);
}

export async function runUndo(): Promise<boolean> {
  if (!undo) return false;
  const e = undo;
  undo = null;
  if (timer) clearTimeout(timer);
  await e.run();
  return true;
}

export async function cmdUndo(opts: {
  app: HubApp;
  op: HubOp;
  entity: HubEntity;
  eid: string;
  fields?: Record<string, unknown>;
}): Promise<void> {
  await writeHubCommand(opts);
}