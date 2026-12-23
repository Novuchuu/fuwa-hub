import type { QuickApp as HubApp } from './apps';

export type RailKind = 'task' | 'now' | 'event' | 'session' | 'habit' | 'card' | 'note' | 'due';

export type RailItem = {
  id: string;
  app: HubApp;
  kind: RailKind;
  title: string;
  sub?: string;
  at?: string;
  minutes?: number;
  done?: boolean;
};

export type FocusToday = {
  tasks?: { open?: { id: string; name: string; minutes?: number; onTimer?: boolean }[] };
  minutesToday?: number;
  streak?: number;
  session?: { running?: boolean; task?: string; minutes?: number };
  habits?: { id: string; name: string; doneToday?: boolean }[];
};

export type PlanToday = {
  items?: { id: string; title: string; start?: string; end?: string; day?: string; kind?: string }[];
  next?: { id: string; title: string; inMin?: number };
  dueWeek?: { id: string; title: string; day: string }[];
};

export type CardsToday = {
  due?: number;
  decks?: { id: string; name: string; due: number }[];
  streak?: number;
};

export type NoteToday = {
  lines?: { id: string; text: string }[];
  wordCount?: number;
};

function hmToMin(hm?: string): number {
  if (!hm || !/^\d{2}:\d{2}$/.test(hm)) return 24 * 60;
  const [h, m] = hm.split(':').map(Number);
  return h * 60 + m;
}

export function mergeRail(
  nowMin: number,
  plan: PlanToday | null,
  focus: FocusToday | null,
  cards: CardsToday | null,
  note: NoteToday | null,
): RailItem[] {
  const out: RailItem[] = [];
  for (const it of plan?.items ?? []) {
    out.push({
      id: it.id,
      app: 'plan',
      kind: it.kind === 'due' ? 'due' : 'event',
      title: it.title,
      at: it.start,
      sub: it.start && it.end ? `${it.start}–${it.end}` : it.start,
    });
  }
  if (focus?.session?.running) {
    out.push({
      id: 'focus-run',
      app: 'focus',
      kind: 'session',
      title: focus.session.task ?? 'Focus',
      minutes: focus.session.minutes,
    });
  }
  for (const h of focus?.habits ?? []) {
    out.push({ id: h.id, app: 'focus', kind: 'habit', title: h.name, done: h.doneToday });
  }
  if ((cards?.due ?? 0) > 0) {
    out.push({ id: 'cards-due', app: 'cards', kind: 'card', title: `${cards?.due} ${cards?.due === 1 ? 'card' : 'cards'} due`, sub: 'Review' });
  }
  for (const l of (note?.lines ?? []).slice(-4)) {
    out.push({ id: l.id, app: 'note', kind: 'note', title: l.text });
  }
  out.sort((a, b) => hmToMin(a.at) - hmToMin(b.at));
  const idx = out.findIndex((x) => hmToMin(x.at) >= nowMin);
  if (idx > 0) out.splice(idx, 0, { id: 'now', app: 'plan', kind: 'now', title: 'Now', at: '' });
  return out;
}

export function anytimeTasks(focus: FocusToday | null): RailItem[] {
  return (focus?.tasks?.open ?? []).map((t) => ({
    id: t.id,
    app: 'focus',
    kind: 'task',
    title: t.name,
    minutes: t.minutes,
    sub: t.onTimer ? 'on timer' : undefined,
  }));
}
