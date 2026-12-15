/**
 * Headless flow: Hub pending clears after a simulated app writes today with applied.
 */
import { describe, expect, it } from 'vitest';
import { reconcilePending } from '$lib/pending';
import type { PendingItem } from '$lib/commands';
import { recordApplied } from '@fuwa/core/hub';

describe('hub command flow (simulated apply)', () => {
  it('clears pending when today records the command id', () => {
    const pending: PendingItem[] = [
      { id: 'c-e2e', eid: 'line-1', app: 'note', text: 'from hub', at: Date.now(), status: 'pending' },
    ];
    const today = recordApplied({ app: 'note', lines: [{ id: 'line-1', text: 'from hub' }] }, 'c-e2e', {
      ok: true,
      eid: 'line-1',
    });
    expect(reconcilePending(pending, { note: today })).toEqual([]);
  });

  it('surfaces apply errors until undo drops the command', () => {
    const pending: PendingItem[] = [
      { id: 'c-bad', eid: 'x', app: 'focus', text: 't', at: 1, status: 'pending' },
    ];
    const today = recordApplied({ app: 'focus' }, 'c-bad', { ok: false, err: 'missing task' });
    const left = reconcilePending(pending, { focus: today });
    expect(left[0]?.status).toBe('error');
    expect(left[0]?.err).toContain('missing');
  });
});