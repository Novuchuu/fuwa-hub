import { parseTodayFile, wasApplied, type TodayFile } from '@fuwa/core/hub';
import { hubInboxList, hubReadToday } from '@fuwa/core/native';
import type { CardsToday, FocusToday, NoteToday, PlanToday } from './timeline';
import { APPS, type QuickApp } from './apps';

export type { NoteToday } from './timeline';

export function currentSummary(app: QuickApp, raw: string | null, day: string) {
  const data = parseTodayFile(raw);
  if (data?.app !== app || (data.day && data.day !== day)) return null;
  const tasks = data.tasks as FocusToday['tasks'];
  for (const rows of [data.items, data.lines, data.decks, data.habits, tasks?.open, data.dueWeek]) {
    if (rows != null && (!Array.isArray(rows) || rows.some(row => !row || typeof row.id !== 'string'))) return null;
  }
  return data;
}

async function readAppToday<T>(app: QuickApp, day: string) {
  return currentSummary(app, await hubReadToday(app), day) as (T & TodayFile) | null;
}

export async function loadAllToday(day: string) {
  const [focus, plan, note, cards] = await Promise.all([
    readAppToday<FocusToday>('focus', day),
    readAppToday<PlanToday>('plan', day),
    readAppToday<NoteToday>('note', day),
    readAppToday<CardsToday>('cards', day),
  ]);
  return { focus, plan, note, cards };
}

export function notePending(applied: TodayFile | null, cmdId: string): boolean {
  return !wasApplied(applied, cmdId);
}

export async function waitingForApp(app: QuickApp): Promise<boolean> {
  const inbox = await hubInboxList(app);
  return inbox.length > 0;
}

export async function waitingByApp(): Promise<Record<QuickApp, boolean>> {
  const pairs = await Promise.all(APPS.map(async ({ hub }) => [hub, await waitingForApp(hub)] as const));
  return Object.fromEntries(pairs) as Record<QuickApp, boolean>;
}

export function appDisplayName(app: QuickApp): string {
  return APPS.find(a => a.hub === app)?.name ?? app;
}
