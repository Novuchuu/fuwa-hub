import { writeHubCommand } from '@fuwa/core/hub';
import type { HubTarget } from './apps';
import type { QuickPreview } from './quickadd';

export type PendingItem = {
  id: string;
  eid: string;
  app: 'focus' | 'plan' | 'note' | 'cards';
  text: string;
  at: number;
  status: 'pending' | 'waiting' | 'error' | 'done';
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

export function targetEnabled(_t: HubTarget): boolean {
  return true;
}

export function targetHint(_t: HubTarget): string {
  return '';
}

const APP_FOR: Record<HubTarget, 'focus' | 'plan' | 'note' | 'cards'> = {
  task: 'focus',
  habit: 'focus',
  event: 'plan',
  note: 'note',
  card: 'cards',
};

const ENTITY_FOR: Record<HubTarget, 'task' | 'habit' | 'event' | 'line' | 'card'> = {
  task: 'task',
  habit: 'habit',
  event: 'event',
  note: 'line',
  card: 'card',
};

export function targetApp(t: HubTarget) {
  return APP_FOR[t];
}

export function targetEntity(t: HubTarget) {
  return ENTITY_FOR[t];
}

export async function sendFromPreview(p: QuickPreview, target: HubTarget): Promise<ReturnType<typeof writeHubCommand> | null> {
  const app = targetApp(target);
  const entity = targetEntity(target);
  if (p.kind === 'note' && p.text.trim()) {
    return writeHubCommand({ app: 'note', op: 'add', entity: 'line', fields: { text: p.text.trim() } });
  }
  if (p.kind === 'event' && p.title.trim()) {
    return writeHubCommand({
      app: 'plan',
      op: 'add',
      entity: 'event',
      fields: { title: p.title, day: p.day, start: p.start, end: p.end, kind: 'event' },
    });
  }
  if (p.kind === 'plain' && p.text.trim()) {
    return writeHubCommand({ app, op: 'add', entity, fields: { text: p.text.trim(), name: p.text.trim(), title: p.text.trim() } });
  }
  return null;
}