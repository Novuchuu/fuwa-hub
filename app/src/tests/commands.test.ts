import { describe, expect, it } from 'vitest';
import { addCommand, itemCommand } from '$lib/commands';
import { parseQuickAdd } from '$lib/quickadd';
import type { RailItem } from '$lib/timeline';

const day = '2026-12-17';
describe('Hub commands', () => {
  it('requires both sides and a deck for Cards', () => {
    const front = parseQuickAdd('Sky', 'card');
    expect(addCommand('card', front, day, '', 'Blue')).toBeNull();
    expect(addCommand('card', front, day, 'd', ' ')).toBeNull();
    expect(addCommand('card', front, day, 'd', 'Blue')?.fields).toEqual({ deck: 'd', front: 'Sky', back: 'Blue' });
  });

  it('never edits summary-only rows or sends unsupported check operations', () => {
    const item: RailItem = { app: 'plan', kind: 'event', id: 'e', title: 'Meeting' };
    for (const kind of ['card', 'now', 'session', 'note'] as const) {
      expect(itemCommand({ ...item, kind }, 'edit', day, 'changed')).toBeNull();
    }
    expect(itemCommand(item, 'check', day)).toBeNull();
    expect(itemCommand(item, 'remove', day)).toBeNull();
    expect(itemCommand({ ...item, kind: 'due' }, 'check', day)?.entity).toBe('due');
  });
});
