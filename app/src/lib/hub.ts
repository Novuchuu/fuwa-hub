import { APPS, type QuickApp } from './apps';
import type { loadAllToday } from './today';

type TodaySummaries = Pick<Awaited<ReturnType<typeof loadAllToday>>, 'focus' | 'plan' | 'note' | 'cards'>;

export function summaries(data: TodaySummaries): Record<QuickApp, string> {
  const { focus, plan, note, cards } = data;
  const words = note?.wordCount ?? 0;
  return {
    focus: focus ? (focus.minutesToday ?? 0) + ' min focused' : 'Start a session',
    plan: plan?.next?.title ?? (plan ? (plan.dueWeek?.length ?? 0) + ' due this week' : 'View schedule'),
    note: note ? words + (words === 1 ? ' word today' : ' words today') : 'Open notebook',
    cards: cards ? (cards.due ?? 0) + ' due today' : 'Open decks'
  };
}

export function shortcutKey(e: KeyboardEvent) {
  if (e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.isComposing) return null;
  if (e.target instanceof Element && e.target.closest('input, textarea, select, [contenteditable]')) return null;
  const key = e.key.toLowerCase();
  if (e.repeat && !['j', 'k', 'arrowdown', 'arrowup'].includes(key)) return null;
  return key;
}

export function launchTarget(key: string) {
  if (key === 'l') return 'focus';
  return APPS.find(a => a.hub[0] === key)?.hub;
}

export function syncSummary(ran: number, failed: number) {
  if (failed) return failed === 1 ? 'One sync process failed' : failed + ' sync processes failed';
  if (!ran) return 'No installed apps found';
  return 'Background check finished for ' + ran + (ran === 1 ? ' app' : ' apps');
}
