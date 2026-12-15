import { describe, expect, it } from 'vitest';
import { mergeTimeline, notePending } from '$lib/today';

describe('today reader helpers', () => {
  it('builds note rail items', () => {
    const t = mergeTimeline({
      app: 'note',
      lines: [{ id: 'a', text: 'hi' }],
    });
    expect(t[0].text).toBe('hi');
  });

  it('detects pending commands', () => {
    expect(notePending({ app: 'note', applied: [{ id: 'c-1', ok: true }] }, 'c-2')).toBe(true);
    expect(notePending({ app: 'note', applied: [{ id: 'c-1', ok: true }] }, 'c-1')).toBe(false);
  });
});