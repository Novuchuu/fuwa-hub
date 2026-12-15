import { describe, expect, it } from 'vitest';
import { parseQuickAdd, previewLabel } from '$lib/quickadd';

describe('quick add parser', () => {
  it('parses plan shift style preview', () => {
    const p = parseQuickAdd('Shift Fri 2-10pm', 'event', '2026-12-15');
    expect(p.kind).toBe('event');
    if (p.kind === 'event') {
      expect(p.title).toBe('Shift');
      expect(p.start).toBe('14:00');
      expect(p.end).toBe('22:00');
    }
    expect(previewLabel(p)).toContain('Plan');
  });

  it('note capture is direct', () => {
    const p = parseQuickAdd('buy milk', 'note');
    expect(p.kind).toBe('note');
    if (p.kind === 'note') expect(p.text).toBe('buy milk');
  });
});