import { describe, expect, it } from 'vitest';
import { reconcilePending, dropPendingId } from '$lib/pending';
import type { PendingItem } from '$lib/commands';

const base: PendingItem = {
  id: 'c-1',
  eid: 'e-1',
  app: 'note',
  text: 'hi',
  at: 1,
  status: 'pending',
};

describe('pending reconciliation', () => {
  it('drops an item when today marks the command applied', () => {
    const next = reconcilePending([base], {
      note: { app: 'note', applied: [{ id: 'c-1', ok: true }] },
    });
    expect(next).toEqual([]);
  });

  it('marks error when apply failed', () => {
    const next = reconcilePending([base], {
      note: { app: 'note', applied: [{ id: 'c-1', ok: false, err: 'nope' }] },
    });
    expect(next[0]?.status).toBe('error');
    expect(next[0]?.err).toBe('nope');
  });

  it('drops pending by command id for undo', () => {
    expect(dropPendingId([base, { ...base, id: 'c-2' }], 'c-1')).toHaveLength(1);
  });

  it('clears pending from applied even when the day summary is stale', () => {
    const today = { app: 'note' as const, day: '2026-12-16', applied: [{ id: 'c-1', ok: true }] };
    expect(reconcilePending([base], { note: today })).toEqual([]);
  });

  it('flags a missing acknowledgement only after the command leaves the inbox', () => {
    expect(reconcilePending([base], {}, { note: true })[0].status).toBe('pending');
    expect(reconcilePending([base], {}, { note: false })[0].status).toBe('error');
  });
});
