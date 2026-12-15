import type { HubTarget } from './apps';

export type QuickPreview =
  | { kind: 'note'; text: string; day?: string }
  | { kind: 'event'; title: string; day: string; start?: string; end?: string }
  | { kind: 'plain'; text: string };

const DAY_NAMES = ['sun', 'mon', 'tue', 'wed', 'thu', 'fri', 'sat'];

/** Light natural-language parse for the quick-add bar. */
export function parseQuickAdd(input: string, target: HubTarget, today = '2026-12-15'): QuickPreview {
  const text = input.trim();
  if (!text) return { kind: 'plain', text: '' };
  if (target === 'note') return { kind: 'note', text };
  if (target === 'event') {
    const m = text.match(/^(.+?)\s+(mon|tue|wed|thu|fri|sat|sun)\w*\s+(\d{1,2})(?::(\d{2}))?\s*-\s*(\d{1,2})(?::(\d{2}))?\s*(am|pm)?/i);
    if (m) {
      const title = m[1].trim();
      const dow = m[2].toLowerCase().slice(0, 3);
      const day = nextWeekday(today, dow);
      const sh = Number(m[3]);
      const sm = m[4] ? Number(m[4]) : 0;
      const eh = Number(m[5]);
      const em = m[6] ? Number(m[6]) : 0;
      const ap = m[7]?.toLowerCase();
      let startH = sh;
      let endH = eh;
      if (ap === 'pm' && startH < 12) startH += 12;
      if (ap === 'pm' && endH < 12) endH += 12;
      return {
        kind: 'event',
        title,
        day,
        start: `${String(startH).padStart(2, '0')}:${String(sm).padStart(2, '0')}`,
        end: `${String(endH).padStart(2, '0')}:${String(em).padStart(2, '0')}`,
      };
    }
    return { kind: 'event', title: text, day: today };
  }
  return { kind: 'plain', text };
}

function nextWeekday(todayIso: string, dow: string): string {
  const d = new Date(todayIso + 'T12:00:00');
  const want = DAY_NAMES.indexOf(dow);
  if (want < 0) return todayIso;
  const cur = d.getDay();
  let add = want - cur;
  if (add <= 0) add += 7;
  d.setDate(d.getDate() + add);
  return d.toISOString().slice(0, 10);
}

export function previewLabel(p: QuickPreview): string {
  if (p.kind === 'note') return p.text ? `Note · ${p.text.slice(0, 60)}` : 'Note';
  if (p.kind === 'event') {
    const t = p.start && p.end ? ` ${p.start}–${p.end}` : '';
    return `Plan · ${p.title} · ${p.day}${t}`;
  }
  return p.text;
}