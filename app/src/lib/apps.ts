/** Per-app colors (from each app's fuwa-app.json). */
export const APPS = [
  { slug: 'focus', hub: 'focus' as const, name: 'Focus', color: '#9e5468', tint: '#f3e3e7', exe: 'fuwa-focus' },
  { slug: 'plan', hub: 'plan' as const, name: 'Plan', color: '#9e5468', tint: '#f3e3e7', exe: 'fuwa-plan' },
  { slug: 'note', hub: 'note' as const, name: 'Note', color: '#6b5a9c', tint: '#e6e1f2', exe: 'fuwa-note' },
  { slug: 'cards', hub: 'cards' as const, name: 'Cards', color: '#4c7d67', tint: '#dcebe3', exe: 'fuwa-cards' },
] as const;

export type HubTarget = 'task' | 'habit' | 'event' | 'note' | 'card';
export type QuickApp = (typeof APPS)[number]['hub'];