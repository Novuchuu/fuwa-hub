import { describe, expect, it } from 'vitest';
import { parseTodayFile } from '@fuwa/core/hub';
import { notePending } from '$lib/today';
import { mergeRail } from '$lib/timeline';

describe('today reader helpers', () => {
  it('builds note rail items', () => {
    const t = mergeRail(600, null, null, null, { lines: [{ id: 'a', text: 'hi' }] });
    expect(t.some((x) => x.title === 'hi')).toBe(true);
  });

  it('detects pending commands', () => {
    const applied = parseTodayFile('{"app":"note","applied":[{"id":"c-1","ok":true}]}');
    expect(notePending(applied, 'c-2')).toBe(true);
    expect(notePending(applied, 'c-1')).toBe(false);
  });
});