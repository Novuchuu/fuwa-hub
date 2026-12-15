import { parseTodayFile, wasApplied, type TodayFile } from '@fuwa/core/hub';
import { hubInboxList, hubReadToday } from '@fuwa/core/native';
import type { CardsToday, FocusToday, NoteToday, PlanToday } from './timeline';
import type { QuickApp } from './apps';

export type { NoteToday } from './timeline';

export async function readAppToday<T>(app: QuickApp): Promise<T | null> {
  const raw = await hubReadToday(app);
  return parseTodayFile(raw) as T | null;
}

export async function loadAllToday(): Promise<{
  focus: FocusToday | null;
  plan: PlanToday | null;
  note: NoteToday | null;
  cards: CardsToday | null;
}> {
  const [focus, plan, note, cards] = await Promise.all([
    readAppToday<FocusToday>('focus'),
    readAppToday<PlanToday>('plan'),
    readAppToday<NoteToday>('note'),
    readAppToday<CardsToday>('cards'),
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

const HUB_APPS: QuickApp[] = ['focus', 'plan', 'note', 'cards'];

export async function waitingByApp(): Promise<Record<QuickApp, boolean>> {
  const pairs = await Promise.all(HUB_APPS.map(async (app) => [app, await waitingForApp(app)] as const));
  return Object.fromEntries(pairs) as Record<QuickApp, boolean>;
}

export function appDisplayName(app: QuickApp): string {
  const names: Record<QuickApp, string> = { focus: 'Focus', plan: 'Plan', note: 'Note', cards: 'Cards' };
  return names[app];
}