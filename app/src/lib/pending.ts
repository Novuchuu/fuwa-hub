import type { TodayApplied, TodayFile } from '@fuwa/core/hub';
import type { QuickApp } from './apps';
import type { PendingItem } from './commands';

function appliedRow(today: TodayFile | null, cmdId: string): TodayApplied | undefined {
  return Array.isArray(today?.applied) ? today.applied.find((a) => a?.id === cmdId) : undefined;
}

export function reconcilePending(
  items: PendingItem[],
  todayByApp: Partial<Record<QuickApp, TodayFile | null>>,
  inbox?: Partial<Record<QuickApp, boolean>>,
): PendingItem[] {
  return items
    .map((p) => {
      const today = todayByApp[p.app] ?? null;
      const row = appliedRow(today, p.id);
      if (!row) {
        if (p.status === 'pending' && inbox?.[p.app] === false && Date.now() - p.at > 15_000) {
          return { ...p, status: 'error' as const, err: 'No confirmation received. Check the app before trying again.' };
        }
        return p;
      }
      if (row.ok === false) {
        return { ...p, status: 'error' as const, err: row.err ?? 'apply failed' };
      }
      return null;
    })
    .filter((p): p is PendingItem => p !== null);
}

export function pendingForItem(items: PendingItem[], app: QuickApp, eid: string): PendingItem | undefined {
  return items.find((p) => p.app === app && p.eid === eid && p.status === 'pending');
}

export function dropPendingId(items: PendingItem[], cmdId: string): PendingItem[] {
  return items.filter((p) => p.id !== cmdId);
}
