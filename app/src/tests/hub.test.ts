import { describe, expect, it } from 'vitest';
import { launchTarget, shortcutKey, summaries, syncSummary } from '$lib/hub';

describe('dashboard shortcuts', () => {
  it.each(['ctrlKey', 'altKey', 'metaKey', 'isComposing', 'repeat'])('leaves %s to the system', flag => {
    expect(shortcutKey(new KeyboardEvent('keydown', { key: 'x', [flag]: true }))).toBeNull();
  });

  it('preserves repeated navigation and normalizes shifted keys', () => {
    expect(shortcutKey(new KeyboardEvent('keydown', { key: 'ArrowDown', repeat: true }))).toBe('arrowdown');
    expect(shortcutKey(new KeyboardEvent('keydown', { key: 'T', shiftKey: true }))).toBe('t');
  });

  it('does not intercept typing', () => {
    const input = document.createElement('input');
    let result: string | null = '';
    input.onkeydown = event => { result = shortcutKey(event); };
    input.dispatchEvent(new KeyboardEvent('keydown', { key: 'a' }));
    expect(result).toBeNull();
  });

  it('launches all four apps by initial', () => {
    expect(['f', 'p', 'n', 'c'].map(launchTarget)).toEqual(['focus', 'plan', 'note', 'cards']);
    expect(launchTarget('Enter')).toBeUndefined();
  });
});

describe('dashboard status', () => {
  it('distinguishes a missing summary from a real zero', () => {
    const result = summaries({ focus: null, note: { app: 'note', wordCount: 0 }, plan: null, cards: null });
    expect(result.focus).toBe('Start a session');
    expect(result.note).toBe('0 words today');
    expect(result.cards).toBe('Open decks');
  });

  it('uses open labels when summaries are missing', () => {
    const result = summaries({ focus: null, note: null, plan: null, cards: null });
    expect(result.note).toBe('Open notebook');
    expect(result.cards).toBe('Open decks');
  });

  it('reports launch failures without promising a data transfer', () => {
    expect(syncSummary(0, 0)).toContain('No Fuwa apps');
    expect(syncSummary(3, 1)).toContain('failed');
    expect(syncSummary(1, 0)).toContain('Checked 1');
  });
});
