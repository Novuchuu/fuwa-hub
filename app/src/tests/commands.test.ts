import { describe, expect, it } from 'vitest';
import { targetEnabled } from '$lib/commands';

describe('command writer gates', () => {
  it('all quick-add targets are enabled when apps are wired', () => {
    expect(targetEnabled('note')).toBe(true);
    expect(targetEnabled('task')).toBe(true);
  });
});