import { describe, expect, it } from 'vitest';
import { anytimeTasks, mergeRail } from '$lib/timeline';

describe('timeline merge', () => {
  it('includes plan and note items', () => {
    const items = mergeRail(600, { items: [{ id: '1', title: 'Shift', start: '14:00' }] }, null, null, { lines: [{ id: 'n', text: 'hi' }] });
    expect(items.some((x) => x.app === 'plan')).toBe(true);
    expect(items.some((x) => x.app === 'note')).toBe(true);
  });

  it('lists focus anytime tasks', () => {
    const t = anytimeTasks({ tasks: { open: [{ id: 't1', name: 'Quiz' }] } });
    expect(t[0].title).toBe('Quiz');
  });
});