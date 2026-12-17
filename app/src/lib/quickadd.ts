import { today as localDay, addDays, dateOf } from '@fuwa/core/dates';
import type { HubTarget } from './apps';

export type QuickPreview =
  | { kind: 'note'; text: string; day?: string }
  | { kind: 'event'; title: string; day: string; start?: string; end?: string }
  | { kind: 'plain'; text: string };

const DAY_NAMES = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];

/** Light natural-language parse for the quick-add bar. */
export function parseQuickAdd(input: string, target: HubTarget, today = localDay()): QuickPreview {
  const text = input.trim();
  if (!text) return { kind: 'plain', text: '' };
  if (target === 'note') return { kind: 'note', text };
  if (target === 'event') {
    const m = text.match(/^(.+?)\s+(mon(?:day)?|tue(?:sday)?|wed(?:nesday)?|thu(?:rsday)?|fri(?:day)?|sat(?:urday)?|sun(?:day)?)\s+(\d{1,2})(?::(\d{2}))?\s*-\s*(\d{1,2})(?::(\d{2}))?\s*(am|pm)?$/i);
    if (m) {
      const title = m[1].trim();
      const dow = m[2].toLowerCase().slice(0, 3);
      const day = nextWeekday(today, dow);
      const sh = Number(m[3]);
      const sm = m[4] ? Number(m[4]) : 0;
      const eh = Number(m[5]);
      const em = m[6] ? Number(m[6]) : 0;
      const ap = m[7]?.toLowerCase();
      if (sm > 59 || em > 59 || [sh, eh].some(h => ap ? h < 1 || h > 12 : h > 23)) {
        return { kind: 'plain', text };
      }
      const hour = (h: number) => ap ? h % 12 + (ap === 'pm' ? 12 : 0) : h;
      let startH = hour(sh);
      const endH = hour(eh);
      if (ap === 'pm' && startH > endH) startH -= 12;
      if (startH * 60 + sm >= endH * 60 + em) return { kind: 'plain', text };
      return {
        kind: 'event',
        title,
        day,
        start: `${String(startH).padStart(2, '0')}:${String(sm).padStart(2, '0')}`,
        end: `${String(endH).padStart(2, '0')}:${String(em).padStart(2, '0')}`,
      };
    }
    return { kind: 'event', title: text, day: today, start: '09:00', end: '10:00' };
  }
  return { kind: 'plain', text };
}

function nextWeekday(todayIso: string, dow: string): string {
  const distance = (DAY_NAMES.indexOf(dow) - dateOf(todayIso).getDay() + 7) % 7;
  return addDays(todayIso, distance || 7);
}

export function previewLabel(p: QuickPreview): string {
  if (p.kind === 'note') return p.text ? `Note · ${p.text.slice(0, 60)}` : 'Note';
  if (p.kind === 'event') {
    const t = p.start && p.end ? ` ${p.start}–${p.end}` : '';
    return `Plan · ${p.title} · ${p.day}${t}`;
  }
  return p.text;
}
