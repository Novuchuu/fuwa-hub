import type { writeHubCommand } from '@fuwa/core/hub';
import type { HubTarget, QuickApp } from './apps';
import type { QuickPreview } from './quickadd';
import type { RailItem } from './timeline';

export type Command = Parameters<typeof writeHubCommand>[0];
export type PendingItem = {
  id: string;
  eid: string;
  app: QuickApp;
  text: string;
  at: number;
  status: 'pending' | 'error';
  err?: string;
};

export const targets = ['task', 'habit', 'event', 'note', 'card'] as const;

export function addCommand(target: HubTarget, preview: QuickPreview, day: string, deck = '', back = ''): Command | null {
  const text = preview.kind === 'event' ? preview.title : preview.text;
  if (!text.trim()) return null;
  switch (target) {
    case 'card':
      if (!deck || !back.trim()) return null;
      return { app: 'cards', op: 'add', entity: 'card', fields: { front: text, back: back.trim(), deck } };
    case 'event':
      if (preview.kind !== 'event') return null;
      return { app: 'plan', op: 'add', entity: 'event',
        fields: { title: text, day: preview.day, start: preview.start, end: preview.end } };
    case 'note':
      return { app: 'note', op: 'add', entity: 'line', fields: { text, day } };
    default:
      return { app: 'focus', op: 'add', entity: target, fields: { name: text } };
  }
}

// Note lines are shortened previews. Plan's restore command requires more than the summary contains.
export function itemCommand(item: RailItem, op: 'edit' | 'check' | 'remove' | 'restore', day: string, title = ''): Command | null {
  const { app, id: eid, kind: entity } = item;
  if (entity === 'card' || entity === 'session' || entity === 'note' || entity === 'now') return null;
  if (op === 'check') {
    if (entity === 'event' || entity === 'due') return null;
    return { app, eid, entity, op, fields: { done: !item.done, ...(entity === 'habit' ? { day } : {}) } };
  }
  if (op === 'edit') {
    if (!title.trim()) return null;
    return { app, eid, entity, op, fields: app === 'plan' ? { title: title.trim() } : { name: title.trim() } };
  }
  return app === 'focus' ? { app, eid, entity, op } : null;
}
