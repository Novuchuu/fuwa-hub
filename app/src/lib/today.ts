import { parseTodayFile, wasApplied, type TodayFile } from '@fuwa/core/hub';
import { hubInboxList, hubReadToday } from '@fuwa/core/native';
import type { CardsToday, FocusToday, NoteToday, PlanToday } from './timeline';
import { APPS, type QuickApp } from './apps';

export function pendingTodayFile(app: QuickApp, raw: string | null): TodayFile | null {
  const data = parseTodayFile(raw);
  if (!data || data.app !== app || !Array.isArray(data.applied)) return null;
  return { app, applied: data.applied };
}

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

export async function loadAllToday(day: string) {
  const rows = await Promise.all(
    APPS.map(async ({ hub }) => {
      const raw = await hubReadToday(hub);
      return [
        hub,
        currentSummary(hub, raw, day),
        pendingTodayFile(hub, raw),
      ] as const;
    }),
  );
  const pendingToday = Object.fromEntries(rows.map(([hub, , pending]) => [hub, pending])) as Record<
    QuickApp,
    TodayFile | null
  >;
  const byHub = Object.fromEntries(rows.map(([hub, summary]) => [hub, summary]));
  return {
    focus: byHub.focus as (FocusToday & TodayFile) | null,
    plan: byHub.plan as (PlanToday & TodayFile) | null,
    note: byHub.note as (NoteToday & TodayFile) | null,
    cards: byHub.cards as (CardsToday & TodayFile) | null,
    pendingToday,
  };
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
