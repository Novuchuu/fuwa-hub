// Which apps are showing, and what each shortcut does to that. Kept apart from the page so it can be tested
// without a window.
//
// `panes` is what's on screen: one app, or two side by side (left, right). `active` is the pane that has the
// keyboard. `recent` is every app in the order it was last used, newest first: Ctrl+Tab uses it to go back.

export const APPS = [
  { slug: "fuwa-focus", name: "Focus", color: "#4c7d67", tint: "#dcebe3" },
  { slug: "fuwa-note", name: "Note", color: "#6b5a9c", tint: "#e6e1f2" },
  { slug: "fuwa-plan", name: "Plan", color: "#9e5468", tint: "#f3e3e7" },
] as const;

export type Slug = (typeof APPS)[number]["slug"];

export interface View {
  panes: Slug[];
  active: number;
  recent: Slug[];
}

export const start: View = { panes: ["fuwa-focus"], active: 0, recent: ["fuwa-focus"] };

export const current = (v: View): Slug => v.panes[v.active];
export const split = (v: View): boolean => v.panes.length === 2;

function used(recent: Slug[], slug: Slug): Slug[] {
  return [slug, ...recent.filter((s) => s !== slug)];
}

/** A tab, or Ctrl+1/2/3. If the app is already showing, its pane gets the keyboard; else it replaces the active pane. */
export function open(v: View, slug: Slug): View {
  const at = v.panes.indexOf(slug);
  if (at >= 0) return { ...v, active: at, recent: used(v.recent, slug) };
  const panes = v.panes.slice();
  panes[v.active] = slug;
  return { ...v, panes, recent: used(v.recent, slug) };
}

/** Ctrl+Tab: side by side, hop to the other side; otherwise back to the app used before this one. */
export function last(v: View): View {
  if (split(v)) return { ...v, active: 1 - v.active, recent: used(v.recent, v.panes[1 - v.active]) };
  const before = v.recent.find((s) => s !== current(v));
  return before ? open(v, before) : v;
}

/** Ctrl+PgDn / PgUp: the next or previous tab in the active pane, skipping the one already on the other side. */
export function step(v: View, by: 1 | -1): View {
  const order = APPS.map((a) => a.slug);
  const other = split(v) ? v.panes[1 - v.active] : null;
  let i = order.indexOf(current(v));
  for (let n = 0; n < order.length; n++) {
    i = (i + by + order.length) % order.length;
    if (order[i] !== other) return open(v, order[i]);
  }
  return v;
}

/** Ctrl+\: side by side on or off. On: the app used before this one joins on the right. Off: the active one stays. */
export function toggleSplit(v: View): View {
  if (split(v)) return { ...v, panes: [current(v)], active: 0 };
  const now = current(v);
  const other = v.recent.find((s) => s !== now) ?? APPS.map((a) => a.slug).find((s) => s !== now)!;
  return { ...v, panes: [now, other], active: 0 };
}

/** Ctrl+Shift+\: swap the two sides. The keyboard stays with the same app. */
export function swap(v: View): View {
  if (!split(v)) return v;
  return { ...v, panes: [v.panes[1], v.panes[0]], active: 1 - v.active };
}

/** The pane showing `slug` was clicked: it gets the keyboard. */
export function clicked(v: View, slug: string): View {
  const at = v.panes.indexOf(slug as Slug);
  return at < 0 || at === v.active ? v : { ...v, active: at, recent: used(v.recent, v.panes[at]) };
}

/** A shortcut by the name the hub's keyboard watcher sends (see keys.rs). "help" is handled by the page. */
export function shortcut(v: View, name: string): View {
  switch (name) {
    case "last":
      return last(v);
    case "next":
      return step(v, 1);
    case "prev":
      return step(v, -1);
    case "1":
    case "2":
    case "3":
      return open(v, APPS[Number(name) - 1].slug);
    case "split":
      return toggleSplit(v);
    case "swap":
      return swap(v);
    default:
      return v;
  }
}

/** The same shortcut from a key press the page itself sees (when no app has the keyboard, or outside Windows). */
export function keyName(e: { key: string; code: string; ctrlKey: boolean; shiftKey: boolean; altKey: boolean }): string | null {
  if (!e.ctrlKey || e.altKey) return null;
  if (e.key === "Tab") return "last";
  if (e.key === "PageDown") return "next";
  if (e.key === "PageUp") return "prev";
  if (!e.shiftKey && ["Digit1", "Digit2", "Digit3"].includes(e.code)) return e.code.slice(5);
  if (e.code === "Backslash") return e.shiftKey ? "swap" : "split";
  if (e.code === "Slash") return "help";
  return null;
}
