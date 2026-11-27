import { describe, expect, it } from "vitest";
import { clicked, current, keyName, last, open, shortcut, split, start, step, swap, toggleSplit } from "$lib/hub";

describe("one app at a time", () => {
  it("Ctrl+Tab goes back and forth between the last two apps", () => {
    let v = open(start, "fuwa-note");
    v = open(v, "fuwa-plan");
    expect(current(last(v))).toBe("fuwa-note");
    expect(current(last(last(v)))).toBe("fuwa-plan");
  });

  it("Ctrl+Tab with nothing used before does nothing", () => {
    expect(last(start)).toEqual(start);
  });

  it("Ctrl+PgDn and PgUp go round the tabs", () => {
    expect(current(step(start, 1))).toBe("fuwa-note");
    expect(current(step(start, -1))).toBe("fuwa-plan");
  });

  it("Ctrl+1/2/3 open the tab", () => {
    expect(current(shortcut(start, "3"))).toBe("fuwa-plan");
  });
});

describe("side by side", () => {
  const both = toggleSplit(open(open(start, "fuwa-plan"), "fuwa-note"));

  it("brings in the app used before", () => {
    expect(both.panes).toEqual(["fuwa-note", "fuwa-plan"]);
    expect(current(both)).toBe("fuwa-note");
  });

  it("Ctrl+Tab hops between the sides", () => {
    expect(current(last(both))).toBe("fuwa-plan");
    expect(last(both).panes).toEqual(both.panes);
  });

  it("a tab already showing just takes the keyboard; another replaces the active side", () => {
    expect(open(both, "fuwa-plan")).toMatchObject({ panes: ["fuwa-note", "fuwa-plan"], active: 1 });
    expect(open(both, "fuwa-focus")).toMatchObject({ panes: ["fuwa-focus", "fuwa-plan"], active: 0 });
  });

  it("Ctrl+PgDn skips the app on the other side", () => {
    expect(step(both, 1).panes).toEqual(["fuwa-focus", "fuwa-plan"]);
  });

  it("swap keeps the keyboard with the same app", () => {
    const s = swap(both);
    expect(s.panes).toEqual(["fuwa-plan", "fuwa-note"]);
    expect(current(s)).toBe("fuwa-note");
  });

  it("turning it off keeps the active app", () => {
    const off = toggleSplit(last(both));
    expect(split(off)).toBe(false);
    expect(current(off)).toBe("fuwa-plan");
  });

  it("clicking a side gives it the keyboard", () => {
    expect(current(clicked(both, "fuwa-plan"))).toBe("fuwa-plan");
    expect(clicked(both, "nope")).toBe(both);
  });

  it("works from a fresh start too", () => {
    expect(toggleSplit(start).panes).toEqual(["fuwa-focus", "fuwa-note"]);
  });
});

describe("key presses the page sees", () => {
  const press = (key: string, code: string, mods: Partial<{ ctrlKey: boolean; shiftKey: boolean; altKey: boolean }> = {}) =>
    keyName({ key, code, ctrlKey: true, shiftKey: false, altKey: false, ...mods });

  it("match the hub's shortcuts", () => {
    expect(press("Tab", "Tab")).toBe("last");
    expect(press("2", "Digit2")).toBe("2");
    expect(press("\\", "Backslash")).toBe("split");
    expect(press("|", "Backslash", { shiftKey: true })).toBe("swap");
    expect(press("/", "Slash")).toBe("help");
  });

  it("leave everything else alone", () => {
    expect(press("a", "KeyA")).toBeNull();
    expect(press("Tab", "Tab", { ctrlKey: false })).toBeNull();
    expect(press("2", "Digit2", { altKey: true })).toBeNull();
  });
});
