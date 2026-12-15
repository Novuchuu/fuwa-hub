<script lang="ts">
  import { onMount } from 'svelte';
  import '../app.css';
  import { APPS, type HubTarget } from '$lib/apps';
  import { loadAllToday, waitingForApp, type NoteToday } from '$lib/today';
  import { anytimeTasks, mergeRail, type CardsToday, type FocusToday, type PlanToday, type RailItem } from '$lib/timeline';
  import { parseQuickAdd, previewLabel } from '$lib/quickadd';
  import { sendFromPreview, targetApp, targetHint, type PendingItem } from '$lib/commands';
  import { writeHubCommand } from '@fuwa/core/hub';
  import { launchApp, syncStrip } from '$lib/native';
  import { weekdayShort, monthShort, dateNum, today } from '@fuwa/core/dates';
  import { peekUndo, pushUndo, runUndo, cmdUndo } from '$lib/undo';

  const TARGETS: HubTarget[] = ['task', 'habit', 'event', 'note', 'card'];
  let theme = $state<'fuwa' | 'dango'>('fuwa');
  let fullDay = $state(false);
  let quick = $state(false);
  let targetIx = $state(3);
  let quickText = $state('');
  let focus = $state<FocusToday | null>(null);
  let plan = $state<PlanToday | null>(null);
  let noteToday = $state<NoteToday | null>(null);
  let cards = $state<CardsToday | null>(null);
  let pending = $state<PendingItem[]>([]);
  let syncLine = $state('Synced locally');
  let keysOpen = $state(false);
  let rail = $state<RailItem[]>([]);
  let anytime = $state<RailItem[]>([]);
  let focusIx = $state(0);
  let allItems = $state<RailItem[]>([]);
  let editing = $state(false);
  let editText = $state('');
  let toast = $state('');
  let waitNote = $state(false);

  const target = $derived(TARGETS[targetIx]);
  const preview = $derived(parseQuickAdd(quickText, target, today()));
  const headerDay = $derived(`${weekdayShort(today())} ${monthShort(today())} ${dateNum(today())}`);
  const half = $derived(!fullDay && typeof window !== 'undefined' && window.innerWidth < 1200);
  const focused = $derived(allItems[focusIx] ?? null);
  const undoLine = $derived(peekUndo()?.label ?? '');

  function nowMin() {
    const d = new Date();
    return d.getHours() * 60 + d.getMinutes();
  }

  async function refresh() {
    const data = await loadAllToday();
    focus = data.focus;
    plan = data.plan;
    noteToday = data.note;
    cards = data.cards;
    rail = mergeRail(nowMin(), plan, focus, cards, noteToday);
    anytime = anytimeTasks(focus);
    allItems = [...rail, ...anytime];
    if (focusIx >= allItems.length) focusIx = Math.max(0, allItems.length - 1);
    waitNote = await waitingForApp('note');
    const strip = await syncStrip();
    syncLine = strip[0] ? `${strip[0].detail} · ${Math.round((Date.now() - strip[0].at) / 60_000)} min ago` : 'Synced locally';
  }

  async function submitQuick() {
    const r = await sendFromPreview(preview, target);
    if (r?.ok) {
      pending = [...pending, { id: r.id, eid: r.eid, app: targetApp(target), text: quickText, at: Date.now(), status: 'pending' }];
      quickText = '';
      quick = false;
      await refresh();
    }
  }

  async function removeFocused() {
    const it = focused;
    if (!it || it.id === 'now') return;
    const prev = it.title;
    await writeHubCommand({ app: it.app, op: 'remove', entity: mapEntity(it), eid: it.id });
    toast = 'Removed · u to undo';
    pushUndo({
      label: toast,
      run: async () => {
        await cmdUndo({ app: it.app, op: 'restore', entity: mapEntity(it), eid: it.id, fields: { text: prev, name: prev, title: prev } });
        await refresh();
      },
    });
    await refresh();
  }

  function mapEntity(it: RailItem): 'line' | 'task' | 'event' | 'habit' | 'card' {
    if (it.kind === 'note') return 'line';
    if (it.kind === 'habit') return 'habit';
    if (it.app === 'plan') return 'event';
    if (it.app === 'cards') return 'card';
    return 'task';
  }

  async function saveEdit() {
    const it = focused;
    if (!it) return;
    await writeHubCommand({ app: it.app, op: 'edit', entity: mapEntity(it), eid: it.id, fields: { text: editText, name: editText, title: editText } });
    editing = false;
    await refresh();
  }

  function onKey(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement).closest('input, textarea');
    if (quick || tag) {
      if (e.key === 'Escape') {
        quick = false;
        editing = false;
      }
      if (quick && e.key === 'Tab') {
        e.preventDefault();
        targetIx = (targetIx + (e.shiftKey ? TARGETS.length - 1 : 1)) % TARGETS.length;
      }
      if ((quick || editing) && e.key === 'Enter') {
        e.preventDefault();
        if (editing) void saveEdit();
        else void submitQuick();
      }
      return;
    }
    if (e.key === 'u' && !e.ctrlKey && !e.metaKey) {
      void runUndo().then((ok) => {
        if (ok) void refresh();
      });
      return;
    }
    const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    if (k === 'a') {
      quick = true;
      return;
    }
    if (k === 'j' || k === 'ArrowDown') {
      e.preventDefault();
      focusIx = Math.min(allItems.length - 1, focusIx + 1);
    }
    if (k === 'k' || k === 'ArrowUp') {
      e.preventDefault();
      focusIx = Math.max(0, focusIx - 1);
    }
    if (k === 't') theme = theme === 'fuwa' ? 'dango' : 'fuwa';
    if (k === 'd' || k === 'D') fullDay = !fullDay;
    if (k === '?') keysOpen = !keysOpen;
    if (k === 'f' || k === 'F') void launchApp('focus');
    if (k === 'n' || k === 'N') void launchApp('note');
    if (k === 'p' || k === 'P') void launchApp('plan');
    if (k === 'c' || k === 'C') void launchApp('cards');
    if (k === '/') {
      quick = true;
      targetIx = 3;
    }
    if (k === '+' && focused) {
      quick = true;
      targetIx = focused.app === 'focus' ? 0 : TARGETS.indexOf('note');
    }
    if (k === 'e' || k === 'Enter') {
      if (!focused) return;
      editing = true;
      editText = focused.title;
    }
    if (k === 'x' || k === 'Delete') void removeFocused();
    if (k === ' ') {
      e.preventDefault();
      if (!focused) return;
      if (focused.app === 'focus')
        void writeHubCommand({ app: 'focus', op: 'check', entity: mapEntity(focused), eid: focused.id, fields: { done: !focused.done } }).then(refresh);
    }
    if (k === 's' || k === 'S') void refresh();
    if (k === 'l' || k === 'L') void launchApp('focus');
    if (k === 'r' || k === 'R') void launchApp('cards');
  }

  onMount(() => {
    document.documentElement.dataset.hubTheme = theme;
    void refresh();
    const t = setInterval(() => void refresh(), 2000);
    window.addEventListener('keydown', onKey);
    return () => {
      clearInterval(t);
      window.removeEventListener('keydown', onKey);
    };
  });

  $effect(() => {
    document.documentElement.dataset.hubTheme = theme;
    document.documentElement.dataset.skin = theme === 'fuwa' ? 'white-bouquet' : 'custom';
  });
</script>

<svelte:head><title>Fuwa Hub</title></svelte:head>

<div class="hub" class:half={half} class:fullDay>
  <header>
    <h1>Good morning, Novu · {headerDay}</h1>
    <button type="button" class="chip" onclick={() => (theme = theme === 'fuwa' ? 'dango' : 'fuwa')}>T {theme === 'fuwa' ? 'Fuwa' : 'Dango'}</button>
  </header>

  {#if half && !fullDay}
    <section class="nextup">
      {#each rail.slice(0, 4) as tile (tile.id)}
        <article style:--accent={APPS.find((a) => a.hub === tile.app)?.color}>{tile.title}</article>
      {/each}
    </section>
    <div class="chips">
      {#each anytime.slice(0, 6) as t (t.id)}
        <span class="chip">{t.title}</span>
      {/each}
    </div>
  {/if}

  <main>
    <section class="rail" aria-label="Today">
      <h2>{half && !fullDay ? 'Today' : 'Today'}</h2>
      <ul>
        {#each allItems as item, i (item.id + i)}
          <li class:focused={i === focusIx} class:now={item.id === 'now'} style:--accent={APPS.find((a) => a.hub === item.app)?.color}>
            <span class="dot"></span>
            <span class="title">{item.title}</span>
            {#if item.sub}<span class="sub">{item.sub}</span>{/if}
            {#if waitNote && item.app === 'note'}<span class="wait">waiting for Note</span>{/if}
            <span class="pending" class:show={pending.some((p) => p.eid === item.id)}></span>
          </li>
        {/each}
      </ul>
      <p class="muted">Anytime · Focus tasks ({anytime.length})</p>
    </section>

    <section class="cards">
      {#each APPS as app}
        <article class="card" style:--accent={app.color}>
          <h3>{app.name}</h3>
          {#if app.hub === 'focus'}
            <p class="big">{focus?.minutesToday ?? 0} min · streak {focus?.streak ?? 0}</p>
            <button type="button" onclick={() => launchApp('focus')}>Start / resume</button>
          {:else if app.hub === 'plan'}
            <p>{plan?.next?.title ?? '—'}</p>
            <p class="sub">{plan?.dueWeek?.length ?? 0} due this week</p>
          {:else if app.hub === 'note'}
            <p>{noteToday?.wordCount ?? 0} words</p>
            <p class="sub">{(noteToday?.lines?.at(-1)?.text ?? '').slice(0, 60)}</p>
          {:else}
            <p>{cards?.due ?? 0} due</p>
          {/if}
        </article>
      {/each}
    </section>
  </main>

  {#if editing && focused}
    <div class="inline-edit">
      <input bind:value={editText} />
      <button type="button" onclick={saveEdit}>Save</button>
      <button type="button" onclick={() => (editing = false)}>Esc</button>
    </div>
  {/if}

  <footer class="sync">{syncLine}</footer>
  <footer class="whichkeys">F P N C apps · a add · + inline · e edit · x remove · u undo · Space check · / capture · D day · T theme · S sync · ? keys</footer>

  {#if toast || undoLine}<div class="toast" role="status">{undoLine || toast}</div>{/if}

  {#if quick}
    <div class="quick" role="dialog">
      <div class="targets">
        {#each TARGETS as t, i}
          <button type="button" class:active={i === targetIx} onclick={() => (targetIx = i)}>{t}{targetHint(t)}</button>
        {/each}
      </div>
      <input bind:value={quickText} placeholder="Type naturally…" />
      <p class="preview">{previewLabel(preview)}</p>
    </div>
  {/if}

  {#if keysOpen}
    <div class="keysheet"><pre>F P N C · a · + · e Enter · Esc · x Del · u · Space · / · Tab · D · L · S · R · T · ?</pre><button onclick={() => (keysOpen = false)}>Close</button></div>
  {/if}
</div>

<style>
  .hub { display: grid; grid-template-rows: auto auto 1fr auto auto; min-height: 100vh; padding: 16px 24px; gap: 10px; background: var(--bg); color: var(--ink); font-family: var(--font-body); }
  header { display: flex; justify-content: space-between; align-items: center; }
  h1 { font-family: var(--font-head); font-size: 1.1rem; margin: 0; }
  .chip { border-radius: 999px; border: 1px solid var(--rule); padding: 6px 14px; background: var(--card); cursor: pointer; }
  main { display: grid; grid-template-columns: 1fr 1fr; gap: 16px; }
  .hub.half main { grid-template-columns: 1fr 1fr; }
  .rail, .cards { background: var(--card); border-radius: var(--radius); padding: 16px; box-shadow: var(--shadow); }
  .cards { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; gap: 8px; align-items: center; padding: 8px 6px; border-bottom: 1px solid var(--rule); border-radius: 8px; }
  li.focused { outline: 2px solid var(--accent, #aa22ee); outline-offset: 2px; }
  li.now { font-weight: 700; opacity: 0.85; }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent, #6b5a9c); flex-shrink: 0; }
  .pending { width: 6px; height: 6px; border-radius: 50%; background: var(--accent); opacity: 0; margin-left: auto; }
  .pending.show { opacity: 0.65; }
  .wait { font-size: 0.75rem; opacity: 0.7; margin-left: auto; }
  .nextup { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .nextup article { background: var(--card); padding: 10px; border-radius: 12px; border-left: 4px solid var(--accent); }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .card { border: 1px solid var(--rule); border-radius: 12px; padding: 12px; }
  .card h3 { color: var(--accent); font-family: var(--font-head); margin: 0 0 6px; }
  .sync, .whichkeys { text-align: center; font-size: 0.85rem; color: var(--ink-soft, var(--soft)); }
  .quick, .inline-edit { position: fixed; left: 50%; transform: translateX(-50%); width: min(720px, 92vw); background: var(--card); padding: 14px; border-radius: var(--radius); box-shadow: var(--shadow); z-index: 20; }
  .quick { top: 16%; }
  .inline-edit { bottom: 14%; display: flex; gap: 8px; }
  .quick input, .inline-edit input { flex: 1; font: inherit; padding: 8px; border-radius: 10px; border: 1px solid var(--rule); }
  .targets { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
  .targets button.active { outline: 2px solid var(--accent); }
  .toast { position: fixed; bottom: 72px; left: 50%; transform: translateX(-50%); background: var(--ink); color: var(--bg); padding: 8px 14px; border-radius: 999px; z-index: 25; }
  .keysheet { position: fixed; inset: 0; background: rgba(0,0,0,0.35); display: grid; place-items: center; z-index: 30; }
</style>