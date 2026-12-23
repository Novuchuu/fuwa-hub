import { expect, it } from 'vitest';
import { currentSummary, pendingTodayFile } from '$lib/today';
import { pendingForItem } from '$lib/pending';
import { parseQuickAdd } from '$lib/quickadd';

const day = '2026-12-17';
it('ignores old, misfiled and malformed summaries', () => {
  for (const data of [{app: 'note'}, {app: 'plan', day: '2026-12-16'}, {app: 'plan', items: [null]}]) {
    expect(currentSummary('plan', JSON.stringify(data), day)).toBeNull();
  }
});
it('keeps applied rows when the visible summary is rejected', () => {
  const raw = JSON.stringify({ app: 'note', day: '2026-12-16', applied: [{ id: 'c-1', ok: true }] });
  expect(currentSummary('note', raw, day)).toBeNull();
  expect(pendingTodayFile('note', raw)?.applied?.[0]?.id).toBe('c-1');
});
it('keeps pending changes local to one app', () => {
  expect(pendingForItem([{app: 'focus', eid: 'same', id: 'a', status: 'pending', at: 1, text: ''}], 'plan', 'same')).toBeUndefined();
});
it('parses a local Friday over noon and rejects impossible times', () => {
  expect(parseQuickAdd('Class Fri 9-12pm', 'event', day)).toEqual({
    kind: 'event', title: 'Class', day: '2026-12-18', start: '09:00', end: '12:00'
  });
  expect(parseQuickAdd('Class Fri 17:00-25:00', 'event', day).kind).toBe('plain');
});
