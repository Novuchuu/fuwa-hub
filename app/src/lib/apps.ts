export const APPS = [
  { hub: 'focus', name: 'Focus', exe: 'fuwa-focus' },
  { hub: 'plan', name: 'Plan', exe: 'fuwa-plan' },
  { hub: 'note', name: 'Note', exe: 'fuwa-note' },
  { hub: 'cards', name: 'Cards', exe: 'fuwa-cards' },
] as const;

export type HubTarget = 'task' | 'habit' | 'event' | 'note' | 'card';
export type QuickApp = (typeof APPS)[number]['hub'];
