import type { TodayApplied, TodayFile } from '@fuwa/core/hub';
import type { QuickApp } from './apps';
import type { PendingItem } from './commands';

function appliedRow(today: TodayFile | null, cmdId: string): TodayApplied | undefined {
  return today?.applied?.find((a) => a?.id === cmdId);
}

export function reconcilePending(
  items: PendingItem[],
  todayByApp: Partial<Record<QuickApp, TodayFile | null>>,
): PendingItem[] {
  return items
    .map((p) => {
      const today = todayByApp[p.app] ?? null;
      const row = appliedRow(today, p.id);
      if (!row) return p;
      if (row.ok === false) {
        return { ...p, status: 'error' as const, err: row.err ?? 'apply failed' };
      }
      return null;
    })
    .filter((p): p is PendingItem => p !== null);
}

export function pendingForItem(items: PendingItem[], eid: string): PendingItem | undefined {
  return items.find((p) => p.eid === eid && (p.status === 'pending' || p.status === 'error'));
}

export function dropPendingId(items: PendingItem[], cmdId: string): PendingItem[] {
  return items.filter((p) => p.id !== cmdId);
}