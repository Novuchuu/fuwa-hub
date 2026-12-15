import { writeHubCommand } from '@fuwa/core/hub';
import type { HubTarget } from './apps';
import type { QuickPreview } from './quickadd';

export type PendingItem = {
  id: string;
  eid: string;
  app: 'note';
  text: string;
  at: number;
  status: 'pending' | 'waiting' | 'error';
  err?: string;
};

const WAIT_MS = 10_000;

export async function sendQuickNote(text: string, onPending: (p: PendingItem) => void): Promise<void> {
  const r = await writeHubCommand({
    app: 'note',
    op: 'add',
    entity: 'line',
    fields: { text },
  });
  if (!r.ok) return;
  const item: PendingItem = { id: r.id, eid: r.eid, app: 'note', text, at: Date.now(), status: 'pending' };
  onPending(item);
  window.setTimeout(() => {
    /* page polls today.json; status updated in UI */
  }, WAIT_MS);
}

export function targetEnabled(t: HubTarget): boolean {
  return t === 'note';
}

export function targetHint(t: HubTarget): string {
  if (targetEnabled(t)) return '';
  return 'Coming soon';
}

export async function sendFromPreview(p: QuickPreview): Promise<ReturnType<typeof writeHubCommand> | null> {
  if (p.kind === 'note' && p.text.trim()) {
    return writeHubCommand({ app: 'note', op: 'add', entity: 'line', fields: { text: p.text.trim() } });
  }
  return null;
}