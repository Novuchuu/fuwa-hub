<script lang="ts">
  // The hub's window: a top bar with the app tabs, and one or two panes below it. The panes on this page are only
  // placeholders: the apps' real windows are laid exactly over them (see place()), so what you see and use in a
  // pane is the app itself.
  import "../app.css";
  import { onMount, untrack } from "svelte";
  import * as api from "$lib/api";
  import { APPS, clicked, current, keyName, open, shortcut, split, start, toggleSplit, type Slug, type View } from "$lib/hub";

  type Status = "opening" | "ready" | "missing" | "failed" | "closed";

  let view = $state<View>(start);
  let status = $state<Record<string, Status>>({});
  let problem = $state<Record<string, string>>({});
  let docking = $state(true);
  let help = $state(false);
  let note = $state("");
  let panesEl = $state<HTMLElement>();
  const paneEls: HTMLElement[] = $state([]);

  const app = (slug: string) => APPS.find((a) => a.slug === slug)!;

  // The pane that should get the keyboard after the next placing (only after you change something, not on resize).
  let giveKeyboard = false;

  function act(next: View) {
    giveKeyboard = true;
    view = next;
  }

  function key(name: string) {
    if (name === "help") help = !help;
    else if (!help) act(shortcut(view, name));
  }

  // Lay the docked windows over their panes. Sizes are in physical pixels (a 150% screen has 1.5 per CSS pixel).
  async function placeNow() {
    if (help) return api.hideAll();
    const ratio = window.devicePixelRatio || 1;
    const inset = split(view) ? 3 : 0; // side by side, leave room for the active pane's outline
    const panes = view.panes.flatMap((slug, i) => {
      const el = paneEls[i];
      if (!el || status[slug] !== "ready") return [];
      const r = el.getBoundingClientRect();
      return [{ slug, x: Math.round((r.left + inset) * ratio), y: Math.round((r.top + inset) * ratio), w: Math.round((r.width - 2 * inset) * ratio), h: Math.round((r.height - 2 * inset) * ratio) }];
    });
    const focus = giveKeyboard ? current(view) : null;
    giveKeyboard = false;
    await api.place(panes, focus);
  }

  async function bring(slug: Slug) {
    if (status[slug] === "ready" || status[slug] === "opening") return;
    status[slug] = "opening";
    try {
      await api.ensure(slug);
      status[slug] = "ready";
    } catch (e) {
      const text = String(e);
      status[slug] = text === "missing" ? "missing" : "failed";
      problem[slug] = text;
    }
    placeNow();
  }

  async function findIt(slug: Slug) {
    try {
      if (await api.findIt(slug)) {
        delete status[slug];
        bring(slug);
      }
    } catch (e) {
      problem[slug] = String(e);
      status[slug] = "failed";
    }
  }

  function again(slug: Slug) {
    delete status[slug];
    bring(slug);
  }

  async function dev() {
    try {
      await api.openDev();
    } catch (e) {
      note = String(e);
      setTimeout(() => (note = ""), 4000);
    }
  }

  // Whenever what's showing changes: open what's needed, then place.
  $effect(() => {
    void help;
    const showing = view.panes.slice();
    // untrack: bring() reads and writes `status`, which must not re-run this (a missing app would retry forever).
    if (docking) untrack(() => showing.forEach(bring));
    requestAnimationFrame(() => placeNow());
  });

  onMount(() => {
    const offs = [api.on<string>("hub-key", key), api.on<string>("hub-click", (slug) => (view = clicked(view, slug)))];
    api.canDock().then((ok) => (docking = ok));
    const resized = new ResizeObserver(() => placeNow());
    if (panesEl) resized.observe(panesEl);
    // Notice an app that was closed from inside (its window is gone), so its pane offers to open it again.
    const watch = setInterval(async () => {
      for (const a of await api.appsState()) if (status[a.slug] === "ready" && !a.docked) status[a.slug] = "closed";
    }, 3000);
    return () => {
      resized.disconnect();
      clearInterval(watch);
      offs.forEach((p) => p.then((off) => off()));
    };
  });

  // Keys the page sees itself (the top bar has the keyboard, or not on Windows). On Windows, keys that go to an app
  // are caught by the hub before the app (keys.rs) and arrive as "hub-key" instead.
  function onkeydown(e: KeyboardEvent) {
    const name = keyName(e);
    if (name) {
      e.preventDefault();
      key(name);
    } else if (e.key === "Escape" && help) help = false;
  }
</script>

<svelte:window {onkeydown} />

<div class="hub">
  <header>
    <div class="brand">
      <svg width="20" height="20" viewBox="0 0 24 24" aria-hidden="true"
        ><g fill="var(--mark)"
          >{#each [0, 72, 144, 216, 288] as a (a)}<ellipse cx="12" cy="6.4" rx="3.4" ry="4.4" transform="rotate({a} 12 12)" />{/each}</g
        ><circle cx="12" cy="12" r="2.2" fill="var(--card)" /></svg
      >
      <h1>Fuwa</h1>
    </div>

    <nav aria-label="Apps">
      {#each APPS as a, i (a.slug)}
        {@const at = view.panes.indexOf(a.slug)}
        <button
          class="tab"
          class:showing={at >= 0}
          class:keyed={at === view.active}
          style="--c: {a.color}; --t: {a.tint}"
          aria-current={at >= 0 ? "page" : undefined}
          title="{a.name} · Ctrl {i + 1}"
          onclick={() => act(open(view, a.slug))}
        >
          <img src="/apps/{a.slug}.png" alt="" />{a.name}
        </button>
      {/each}
    </nav>

    <div class="tools">
      {#if note}<span class="note" role="status">{note}</span>{/if}
      <button class="split" aria-pressed={split(view)} title="Side by side · Ctrl \" onclick={() => act(toggleSplit(view))}>
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"
          ><rect x="3" y="5" width="18" height="14" rx="2.5" /><path d="M12 5v14" /></svg
        >
        Side by side
      </button>
      <button class="round" aria-label="Fuwa Dev" title="Fuwa Dev" onclick={dev}><img src="/apps/fuwa-dev.png" alt="" /></button>
      <button class="round" aria-label="Shortcuts" title="Shortcuts · Ctrl /" onclick={() => (help = true)}>
        <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" aria-hidden="true"
          ><rect x="2.5" y="6" width="19" height="12" rx="2.5" /><path d="M6 10h1M9.5 10h1M13 10h1M16.5 10h1M7.5 14h9" /></svg
        >
      </button>
    </div>
  </header>

  <main class="panes" class:two={split(view)} bind:this={panesEl}>
    {#each view.panes as slug, i (slug)}
      {@const a = app(slug)}
      <section class="pane" class:keyed={split(view) && i === view.active} style="--c: {a.color}; --t: {a.tint}" bind:this={paneEls[i]} aria-label={a.name}>
        <div class="waiting">
          <img src="/apps/{slug}.png" alt="" />
          {#if !docking}
            <p class="sub">Holding the apps only works on Windows.</p>
          {:else if status[slug] === "missing"}
            <p>Fuwa {a.name} isn't installed where the hub looks.</p>
            <button class="btn go" onclick={() => findIt(slug)}>Find it…</button>
          {:else if status[slug] === "failed"}
            <p>{problem[slug]}</p>
            <button class="btn" onclick={() => again(slug)}>Try again</button>
          {:else if status[slug] === "closed"}
            <p class="sub">Fuwa {a.name} was closed.</p>
            <button class="btn go" onclick={() => again(slug)}>Open it</button>
          {:else}
            <p class="sub">Opening Fuwa {a.name}…</p>
          {/if}
        </div>
      </section>
    {/each}
  </main>
</div>

{#if help}
  <div class="scrim" role="presentation" onclick={(e) => e.target === e.currentTarget && (help = false)}>
    <div class="sheet" role="dialog" aria-modal="true" aria-labelledby="keys-title">
      <div class="sheet-top">
        <h2 id="keys-title">Shortcuts</h2>
        <button class="round" aria-label="Close" onclick={() => (help = false)}>
          <svg width="12" height="12" viewBox="0 0 12 12" aria-hidden="true"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7" stroke="currentColor" stroke-width="1.4" /></svg>
        </button>
      </div>
      <dl>
        <dt>Back to the last app</dt><dd><kbd>Ctrl</kbd><kbd>Tab</kbd></dd>
        <dt>Next app</dt><dd><kbd>Ctrl</kbd><kbd>PgDn</kbd></dd>
        <dt>Previous app</dt><dd><kbd>Ctrl</kbd><kbd>PgUp</kbd></dd>
        <dt>Focus · Note · Plan</dt><dd><kbd>Ctrl</kbd><kbd>1</kbd><kbd>2</kbd><kbd>3</kbd></dd>
        <dt>Side by side on or off</dt><dd><kbd>Ctrl</kbd><kbd>\</kbd></dd>
        <dt>Swap sides</dt><dd><kbd>Ctrl</kbd><kbd>Shift</kbd><kbd>\</kbd></dd>
        <dt>This list</dt><dd><kbd>Ctrl</kbd><kbd>/</kbd></dd>
      </dl>
    </div>
  </div>
{/if}

<style>
  .hub { height: 100vh; display: flex; flex-direction: column; background: radial-gradient(circle at 50% 0%, #fff 0, rgb(255 255 255 / 0) 45%), radial-gradient(circle at 100% 100%, #e9efec 0, rgb(233 239 236 / 0) 50%), var(--bg); }

  header { flex: none; display: flex; align-items: center; gap: 12px; padding: 8px 16px; background: var(--card); border-bottom: 1px solid var(--rule); }
  .brand { flex: 1 1 0; display: flex; align-items: center; gap: 8px; }
  .brand h1 { font-size: 18px; }
  .tools { flex: 1 1 0; display: flex; justify-content: flex-end; align-items: center; gap: 6px; }

  nav { display: flex; gap: 4px; padding: 4px; border: 1px solid var(--rule); border-radius: 999px; background: var(--bg); }
  .tab { display: flex; align-items: center; gap: 8px; height: 40px; padding: 0 16px 0 6px; border: 0; border-radius: 999px; background: transparent; font-size: 14px; transition: background .15s, color .15s; }
  .tab img { width: 28px; height: 28px; border-radius: 999px; background: var(--t); }
  .tab:hover { background: var(--card); }
  .tab.showing { background: var(--card); box-shadow: inset 0 0 0 1px var(--c); color: var(--c); }
  .tab.keyed { font-weight: 700; }

  .split { display: flex; align-items: center; gap: 6px; height: 40px; padding: 0 12px; border: 1px solid var(--rule); border-radius: 999px; background: var(--card); color: var(--ink-soft); font-size: 13px; font-weight: 700; margin-right: 4px; }
  .split[aria-pressed="true"] { border-color: var(--accent); background: var(--accent-soft); color: var(--accent); }
  .round { width: 40px; height: 40px; padding: 0; border: 1px solid transparent; border-radius: 999px; background: transparent; color: var(--ink-soft); display: grid; place-items: center; }
  .round:hover { background: var(--accent-soft); }
  .round img { width: 26px; height: 26px; }
  .note { font-size: 13px; color: var(--ink-soft); margin-right: 6px; }

  .panes { flex: 1; min-height: 0; display: flex; }
  .panes.two { gap: 8px; padding: 8px; }
  .pane { flex: 1 1 0; min-width: 0; position: relative; display: grid; place-items: center; }
  .panes.two .pane { background: var(--card); border: 1px solid var(--rule); border-radius: 4px; }
  .panes.two .pane.keyed { border-color: var(--c); box-shadow: 0 0 0 2px var(--t); }
  .waiting { display: flex; flex-direction: column; align-items: center; gap: 12px; text-align: center; padding: 16px; }
  .waiting img { width: 72px; height: 72px; border-radius: 22px; background: var(--t); }
  .waiting p { margin: 0; max-width: 320px; }

  .scrim { position: fixed; inset: 0; background: rgb(44 43 54 / .25); display: grid; place-items: center; }
  .sheet { width: min(480px, calc(100vw - 32px)); background: var(--card); border: 1px solid var(--rule); border-radius: 16px; padding: 20px 24px 12px; box-shadow: 0 10px 30px rgb(44 43 54 / .12); }
  .sheet-top { display: flex; justify-content: space-between; align-items: center; margin-bottom: 6px; }
  .sheet-top h2 { font-size: 20px; }
  .sheet .round { border-color: var(--rule); }
  dl { display: grid; grid-template-columns: 1fr auto; margin: 0; }
  dt, dd { margin: 0; padding: 11px 0; border-bottom: 1px solid var(--rule); display: flex; align-items: center; gap: 4px; }
  dt:nth-last-of-type(1), dd:last-of-type { border-bottom: 0; }
  kbd { min-width: 30px; height: 30px; line-height: 28px; padding: 0 9px; border: 1px solid var(--rule); border-bottom-width: 2px; border-radius: 8px; background: var(--bg); font-family: var(--body); font-size: 13px; font-weight: 700; text-align: center; }
</style>
