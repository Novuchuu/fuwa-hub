import { parseTodayFile, wasApplied, type TodayFile } from '@fuwa/core/hub';
import { hubReadToday } from '@fuwa/core/native';
import type { QuickApp } from './apps';

export type NoteToday = TodayFile & {
  wordCount?: number;
  lineCount?: number;
  lines?: { id: string; text: string; mod?: number }[];
};

export async function readAppToday(app: QuickApp): Promise<NoteToday | null> {
  const raw = await hubReadToday(app);
  return parseTodayFile(raw) as NoteToday | null;
}

export function notePending(applied: TodayFile | null, cmdId: string): boolean {
  return !wasApplied(applied, cmdId);
}

export function mergeTimeline(notes: NoteToday | null): { id: string; text: string; app: 'note'; at?: string }[] {
  if (!notes?.lines?.length) return [];
  return notes.lines.map((l) => ({ id: l.id, text: l.text, app: 'note' as const }));
}