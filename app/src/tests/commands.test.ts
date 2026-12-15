import { describe, expect, it } from 'vitest';
import { targetEnabled, targetHint } from '$lib/commands';

describe('command writer gates', () => {
  it('only note is enabled in this run', () => {
    expect(targetEnabled('note')).toBe(true);
    expect(targetEnabled('task')).toBe(false);
    expect(targetHint('task')).toMatch(/Coming soon/);
  });
});