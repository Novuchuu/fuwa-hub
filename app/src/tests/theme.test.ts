import { describe, expect, it } from 'vitest';
import { applyHubTheme, cycleToneMode } from '$lib/theme';

describe('hub theme', () => {
  it('cycles tone modes', () => {
    expect(cycleToneMode('system')).toBe('light');
    expect(cycleToneMode('dark')).toBe('system');
  });

  it('sets data attributes for fuwa night', () => {
    if (typeof document === 'undefined') return;
    applyHubTheme('fuwa', 'dark');
    expect(document.documentElement.dataset.hubTheme).toBe('fuwa');
    expect(document.documentElement.dataset.skin).toBe('night');
  });

  it('sets dango dark skin', () => {
    if (typeof document === 'undefined') return;
    applyHubTheme('dango', 'dark');
    expect(document.documentElement.dataset.skin).toBe('dango-dark');
  });
});