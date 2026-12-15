import type { QuickApp } from './apps';

export type UiGroup = 'rail' | 'anytime' | `card:${QuickApp}`;

export const UI_GROUPS: UiGroup[] = ['rail', 'anytime', 'card:focus', 'card:plan', 'card:note', 'card:cards'];

export function nextGroup(ix: number, back: boolean): number {
  const n = UI_GROUPS.length;
  return (ix + (back ? n - 1 : 1)) % n;
}

export function cardHubFromGroup(g: UiGroup): QuickApp | null {
  if (!g.startsWith('card:')) return null;
  return g.slice(5) as QuickApp;
}