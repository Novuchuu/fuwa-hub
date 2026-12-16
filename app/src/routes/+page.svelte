<script lang="ts">
  import { onMount } from 'svelte';
  import '../app.css';
  import { APPS, type HubTarget } from '$lib/apps';
  import { loadAllToday, waitingByApp, appDisplayName } from '$lib/today';
  import { anytimeTasks, mergeRail, type CardsToday, type FocusToday, type PlanToday, type RailItem } from '$lib/timeline';
  import { parseQuickAdd, previewLabel } from '$lib/quickadd';
  import { sendFromPreview, targetApp, targetHint, type PendingItem } from '$lib/commands';
  import { writeHubCommand } from '@fuwa/core/hub';
  import { launchApp, runSuiteSync, syncStrip, getSuiteAwayFolder, setSuiteAwayFolder, pickFuwaRootFolder } from '$lib/native';
  import { weekdayShort, monthShort, dateNum, today } from '@fuwa/core/dates';
  import { peekUndo, pushUndo, runUndo, cmdUndo, setUndoHook } from '$lib/undo';
  import { reconcilePending, dropPendingId, pendingForItem } from '$lib/pending';
  import { UI_GROUPS, nextGroup, type UiGroup } from '$lib/groups';
  import {
    applyHubTheme,
    cycleToneMode,
    loadFamily,
    loadToneMode,
    saveFamily,
    saveToneMode,
    toneLabel,
    type HubFamily,
    type ToneMode,
  } from '$lib/theme';
  import type { QuickApp } from '$lib/apps';
  import type { TodayFile } from '@fuwa/core/hub';

  const TARGETS: HubTarget[] = ['task', 'habit', 'event', 'note', 'card'];
  let theme = $state<HubFamily>(loadFamily());
  let toneMode = $state<ToneMode>(loadToneMode());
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
  let groupIx = $state(0);
  let editing = $state(false);
  let editText = $state('');
  let toast = $state('');
  let waiting = $state<Record<QuickApp, boolean>>({ focus: false, plan: false, note: false, cards: false });
  let todayRaw = $state<Partial<Record<QuickApp, TodayFile | null>>>({});
  let syncBusy = $state(false);
  let awayPath = $state('');
  let awayOn = $state(false);
  let awayNote = $state('');

  type NoteToday = import('$lib/timeline').NoteToday;

  const target = $derived(TARGETS[targetIx]);
  const preview = $derived(parseQuickAdd(quickText, target, today()));
  const headerDay = $derived(`${weekdayShort(today())} ${monthShort(today())} ${dateNum(today())}`);
  const half = $derived(!fullDay && typeof window !== 'undefined' && window.innerWidth < 1200);
  const allItems = $derived([...rail, ...anytime]);
  const focused = $derived(groupIx <= 1 ? (allItems[focusIx] ?? null) : null);
  const activeGroup = $derived(UI_GROUPS[groupIx] ?? 'rail');
  const undoLine = $derived(peekUndo()?.label ?? '');

  function nowMin() {
    const d = new Date();
    return d.getHours() * 60 + d.getMinutes();
  }

  function formatSyncLine(notes: { detail: string; at: number }[], ran: number): string {
    if (notes[0]) {
      const ago = Math.max(0, Math.round((Date.now() - notes[0].at) / 60_000));
      return `${notes[0].detail}${ago ? ` · ${ago} min ago` : ''}`;
    }
    if (ran > 0) return `Quiet sync finished for ${ran} app${ran === 1 ? '' : 's'}`;
    return 'No apps found to sync';
  }

  function snapFocusToGroup() {
    const g = UI_GROUPS[groupIx];
    if (g === 'rail') focusIx = 0;
    else if (g === 'anytime') focusIx = Math.min(rail.length, Math.max(0, allItems.length - 1));
    else focusIx = -1;
  }

  async function refresh() {
    const data = await loadAllToday();
    todayRaw = {
      focus: (data.focus as TodayFile | null) ?? null,
      plan: (data.plan as TodayFile | null) ?? null,
      note: (data.note as TodayFile | null) ?? null,
      cards: (data.cards as TodayFile | null) ?? null,
    };
    focus = data.focus;
    plan = data.plan;
    noteToday = data.note;
    cards = data.cards;
    pending = reconcilePending(pending, todayRaw);
    rail = mergeRail(nowMin(), plan, focus, cards, noteToday);
    anytime = anytimeTasks(focus);
    if (focusIx >= allItems.length) focusIx = Math.max(0, allItems.length - 1);
    waiting = await waitingByApp();
    const strip = await syncStrip();
    syncLine = formatSyncLine(strip, 0);
    const away = await getSuiteAwayFolder();
    awayOn = away.on;
    if (away.path) awayPath = away.path;
  }

  async function chooseAwayRoot() {
    awayNote = '';
    const picked = await pickFuwaRootFolder();
    if (!picked) {
      awayNote = 'No folder chosen.';
      return;
    }
    try {
      awayPath = picked;
      await setSuiteAwayFolder(picked);
      awayOn = true;
      awayNote =
        'Saved for Focus, Plan, Note and Cards. Each app keeps its locked files in its own subfolder under this Fuwa folder.';
    } catch (e) {
      awayNote = (e as Error).message || "Couldn't use that folder.";
    }
  }

  async function commitAwayPath() {
    awayNote = '';
    const trimmed = awayPath.trim();
    if (!trimmed) {
      awayNote = 'Choose a folder first, such as your Google Drive Fuwa folder.';
      return;
    }
    try {
      await setSuiteAwayFolder(trimmed);
      awayOn = true;
      awayNote = 'Saved for all hosted Fuwa apps.';
    } catch (e) {
      awayNote = (e as Error).message || "Couldn't use that folder.";
    }
  }

  async function clearAwayRoot() {
    try {
      await setSuiteAwayFolder(null);
      awayOn = false;
      awayNote = '';
    } catch (e) {
      awayNote = (e as Error).message || "Couldn't turn it off.";
    }
  }

  function trackPending(r: { id: string; eid: string }, app: QuickApp, text: string) {
    pending = [...pending.filter((p) => p.id !== r.id), { id: r.id, eid: r.eid, app, text, at: Date.now(), status: 'pending' }];
  }

  async function submitQuick() {
    const r = await sendFromPreview(preview, target);
    if (r?.ok) {
      trackPending(r, targetApp(target), quickText);
      quickText = '';
      quick = false;
      await refresh();
    }
  }

  async function removeFocused() {
    const it = focused;
    if (!it || it.id === 'now') return;
    const prev = it.title;
    const r = await writeHubCommand({ app: it.app, op: 'remove', entity: mapEntity(it), eid: it.id });
    if (r.ok) trackPending({ id: r.id, eid: r.eid }, it.app, prev);
    toast = 'Removed · u to undo';
    const cmdId = r.ok ? r.id : undefined;
    pushUndo({
      label: toast,
      cmdId,
      run: async () => {
        await cmdUndo({ app: it.app, op: 'restore', entity: mapEntity(it), eid: it.id, fields: { text: prev, name: prev, title: prev } });
        if (cmdId) pending = dropPendingId(pending, cmdId);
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
    const r = await writeHubCommand({ app: it.app, op: 'edit', entity: mapEntity(it), eid: it.id, fields: { text: editText, name: editText, title: editText } });
    if (r.ok) trackPending({ id: r.id, eid: r.eid }, it.app, editText);
    editing = false;
    await refresh();
  }

  async function runSync() {
    if (syncBusy) return;
    syncBusy = true;
    syncLine = 'Syncing…';
    const r = await runSuiteSync();
    syncLine = formatSyncLine(r.notes, r.ran);
    syncBusy = false;
    await refresh();
  }

  function onKey(e: KeyboardEvent) {
    const tag = (e.target as HTMLElement).closest('input, textarea');
    if (quick || editing || tag) {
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
    if (e.key === 'Tab') {
      e.preventDefault();
      groupIx = nextGroup(groupIx, e.shiftKey);
      snapFocusToGroup();
      return;
    }
    if (e.key === 'u' && !e.ctrlKey && !e.metaKey) {
      const id = peekUndo()?.cmdId;
      void runUndo().then((ok) => {
        if (ok && id) pending = dropPendingId(pending, id);
        if (ok) void refresh();
      });
      return;
    }
    const k = e.key.length === 1 ? e.key.toLowerCase() : e.key;
    if (k === 'a') {
      quick = true;
      return;
    }
    if (groupIx <= 1 && (k === 'j' || k === 'ArrowDown')) {
      e.preventDefault();
      const lo = groupIx === 0 ? 0 : rail.length;
      const hi = groupIx === 0 ? rail.length - 1 : allItems.length - 1;
      if (hi >= lo) focusIx = Math.min(hi, Math.max(lo, focusIx + 1));
    }
    if (groupIx <= 1 && (k === 'k' || k === 'ArrowUp')) {
      e.preventDefault();
      const lo = groupIx === 0 ? 0 : rail.length;
      focusIx = Math.max(lo, focusIx - 1);
    }
    if (k === 't' && !e.shiftKey) {
      theme = theme === 'fuwa' ? 'dango' : 'fuwa';
      saveFamily(theme);
    }
    if (k === 't' && e.shiftKey) {
      toneMode = cycleToneMode(toneMode);
      saveToneMode(toneMode);
    }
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
      void writeHubCommand({ app: focused.app, op: 'check', entity: mapEntity(focused), eid: focused.id, fields: { done: !focused.done } }).then(
        (r) => {
          if (r.ok) trackPending({ id: r.id, eid: r.eid }, focused.app, focused.title);
          void refresh();
        },
      );
    }
    if (k === 's' || k === 'S') void runSync();
    if (k === 'l' || k === 'L') void launchApp('focus');
    if (k === 'r' || k === 'R') void launchApp('cards', { study: true });
  }

  function pendingState(item: RailItem) {
    return pendingForItem(pending, item.id);
  }

  onMount(() => {
    applyHubTheme(theme, toneMode);
    setUndoHook(() => {
      const id = peekUndo()?.cmdId;
      if (id) pending = dropPendingId(pending, id);
    });
    const mq = matchMedia('(prefers-color-scheme: dark)');
    const onScheme = () => {
      if (toneMode === 'system') applyHubTheme(theme, toneMode);
    };
    mq.addEventListener('change', onScheme);
    void refresh();
    const t = setInterval(() => void refresh(), 2000);
    window.addEventListener('keydown', onKey);
    return () => {
      clearInterval(t);
      window.removeEventListener('keydown', onKey);
      mq.removeEventListener('change', onScheme);
      setUndoHook(null);
    };
  });

  $effect(() => {
    applyHubTheme(theme, toneMode);
  });
</script>

<svelte:head><title>Fuwa Hub</title></svelte:head>

<div class="hub" class:half={half} class:fullDay>
  <header>
    <h1>Good morning, Novu · {headerDay}</h1>
    <div class="header-chips">
      <button type="button" class="chip" onclick={() => { theme = theme === 'fuwa' ? 'dango' : 'fuwa'; saveFamily(theme); }}>
        T {theme === 'fuwa' ? 'Fuwa' : 'Dango'}
      </button>
      <button type="button" class="chip" onclick={() => { toneMode = cycleToneMode(toneMode); saveToneMode(toneMode); }}>
        ◐ {toneLabel(toneMode)}
      </button>
    </div>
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
    <section class="rail" class:group-active={activeGroup === 'rail'} aria-label="Today">
      <h2>Today</h2>
      <ul>
        {#each rail as item, i (item.id + i)}
          <li
            class:focused={activeGroup === 'rail' && i === focusIx}
            class:now={item.id === 'now'}
            class:err={pendingState(item)?.status === 'error'}
            style:--accent={APPS.find((a) => a.hub === item.app)?.color}
          >
            <span class="dot"></span>
            <span class="title">{item.title}</span>
            {#if item.sub}<span class="sub">{item.sub}</span>{/if}
            {#if waiting[item.app]}<span class="wait">waiting for {appDisplayName(item.app)}</span>{/if}
            {#if pendingState(item)?.status === 'error'}<span class="sub errtxt">{pendingState(item)?.err}</span>{/if}
            <span
              class="pending"
              class:show={pendingState(item)?.status === 'pending'}
              class:errdot={pendingState(item)?.status === 'error'}
            ></span>
          </li>
        {/each}
      </ul>
    </section>

    <section class="anytime" class:group-active={activeGroup === 'anytime'}>
      <h2>Anytime · Focus tasks</h2>
      <ul>
        {#each anytime as item, i (item.id)}
          {@const ix = rail.length + i}
          <li
            class:focused={activeGroup === 'anytime' && ix === focusIx}
            class:err={pendingState(item)?.status === 'error'}
            style:--accent={APPS.find((a) => a.hub === item.app)?.color}
          >
            <span class="title">{item.title}</span>
            {#if waiting[item.app]}<span class="wait">waiting for {appDisplayName(item.app)}</span>{/if}
            <span class="pending" class:show={pendingState(item)?.status === 'pending'} class:errdot={pendingState(item)?.status === 'error'}></span>
          </li>
        {/each}
      </ul>
    </section>

    <section class="cards" class:group-active={activeGroup.startsWith('card:')}>
      {#each APPS as app}
        {@const g = `card:${app.hub}` as UiGroup}
        <article class="card" class:group-active={activeGroup === g} style:--accent={app.color}>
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
            <button type="button" onclick={() => launchApp('cards', { study: true })}>Review due</button>
          {/if}
          {#if waiting[app.hub]}<p class="wait block">waiting for {app.name}</p>{/if}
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

  <section class="away-set" aria-label="Sync away folder">
    <p class="away-lead">
      <b>Sync away folder (optional)</b> — Optional, off by default. Fuwa locks each app&apos;s data with its sync key, then
      saves only the locked files in a folder you choose. Pick your Fuwa folder once here; Focus, Plan, Note and Cards each
      use their own subfolder. If that is a Google Drive folder, Drive copies those locked files to your other devices. Fuwa
      itself never goes online.
    </p>
    <div class="away-row">
      <input class="away-input" type="text" placeholder="Path to your Fuwa folder" aria-label="Fuwa folder path" bind:value={awayPath} />
      <button type="button" onclick={commitAwayPath}>Use path</button>
      <button type="button" onclick={chooseAwayRoot}>Choose folder…</button>
      {#if awayOn}<button type="button" onclick={clearAwayRoot}>Turn off</button>{/if}
    </div>
    {#if awayNote}<p class="away-note">{awayNote}</p>{/if}
  </section>

  <footer class="sync">{syncBusy ? 'Syncing…' : syncLine}</footer>
  <footer class="whichkeys">F P N C · a · + · e · x · u · Space · / · Tab groups · Shift+T tone · S sync · R review · ? keys</footer>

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
    <div class="keysheet">
      <pre>F P N C · a · + · e · Esc · x · u · Space · / · Tab · Shift+Tab · D · L · S · R study · T · Shift+T · ?</pre>
      <button onclick={() => (keysOpen = false)}>Close</button>
    </div>
  {/if}
</div>

<style>
  .hub { display: grid; grid-template-rows: auto auto 1fr auto auto auto; min-height: 100vh; padding: 16px 24px; gap: 10px; }
  .away-set { font-size: 0.85rem; color: var(--ink-soft, var(--soft)); border-top: 1px solid var(--rule); padding-top: 10px; }
  .away-lead { margin: 0 0 8px; line-height: 1.45; }
  .away-row { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .away-input { flex: 1; min-width: 200px; padding: 8px 12px; border-radius: 10px; border: 1px solid var(--rule); background: var(--card); font: inherit; }
  .away-note { margin: 6px 0 0; }
  header { display: flex; justify-content: space-between; align-items: center; gap: 12px; flex-wrap: wrap; }
  h1 { font-family: var(--font-head); font-size: 1.1rem; margin: 0; }
  .header-chips { display: flex; gap: 8px; }
  .chip { border-radius: 999px; border: 1px solid var(--rule); padding: 6px 14px; background: var(--card-solid, var(--card)); cursor: pointer; font: inherit; color: inherit; }
  main { display: grid; grid-template-columns: 1.2fr 0.8fr 1fr; gap: 12px; align-items: start; }
  .hub.half main { grid-template-columns: 1fr 1fr; }
  .hub.half .anytime { grid-column: 1 / -1; }
  .rail, .anytime, .cards { background: var(--card); border-radius: var(--radius); padding: 16px; box-shadow: var(--shadow); border: 2px solid transparent; transition: border-color 0.15s; }
  .group-active { border-color: color-mix(in srgb, var(--accent, #4c7d67) 55%, var(--rule)); }
  .cards { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; gap: 8px; align-items: center; padding: 8px 6px; border-bottom: 1px solid var(--rule); border-radius: 8px; flex-wrap: wrap; }
  li.focused { outline: 2px solid var(--accent, #aa22ee); outline-offset: 2px; }
  li.now { font-weight: 700; opacity: 0.85; }
  li.err { background: color-mix(in srgb, var(--danger, #b4534a) 12%, transparent); }
  .dot { width: 8px; height: 8px; border-radius: 50%; background: var(--accent, #6b5a9c); flex-shrink: 0; }
  .pending { width: 8px; height: 8px; border-radius: 50%; background: var(--accent); opacity: 0; margin-left: auto; flex-shrink: 0; }
  .pending.show { opacity: 0.75; animation: pulse 1.2s ease infinite; }
  .pending.errdot { background: var(--danger, #b4534a); opacity: 0.9; }
  @keyframes pulse { 50% { opacity: 0.35; } }
  .wait { font-size: 0.75rem; opacity: 0.75; margin-left: auto; }
  .wait.block { margin: 8px 0 0; font-size: 0.8rem; }
  .errtxt { color: var(--danger, #b4534a); font-size: 0.75rem; width: 100%; }
  .nextup { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .nextup article { background: var(--card); padding: 10px; border-radius: 12px; border-left: 4px solid var(--accent); }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .card { border: 1px solid var(--rule); border-radius: 12px; padding: 12px; }
  .card h3 { color: var(--accent); font-family: var(--font-head); margin: 0 0 6px; }
  .sync, .whichkeys { text-align: center; font-size: 0.85rem; color: var(--ink-soft, var(--soft)); }
  .quick, .inline-edit { position: fixed; left: 50%; transform: translateX(-50%); width: min(720px, 92vw); background: var(--card-solid, var(--card)); padding: 14px; border-radius: var(--radius); box-shadow: var(--shadow); z-index: 20; }
  .quick { top: 16%; }
  .inline-edit { bottom: 14%; display: flex; gap: 8px; }
  .quick input, .inline-edit input { flex: 1; font: inherit; padding: 8px; border-radius: 10px; border: 1px solid var(--rule); background: var(--card-solid, var(--card)); color: inherit; }
  .targets { display: flex; flex-wrap: wrap; gap: 6px; margin-bottom: 8px; }
  .targets button.active { outline: 2px solid var(--accent); }
  .toast { position: fixed; bottom: 72px; left: 50%; transform: translateX(-50%); background: var(--ink); color: var(--bg); padding: 8px 14px; border-radius: 999px; z-index: 25; }
  .keysheet { position: fixed; inset: 0; background: rgba(0,0,0,0.35); display: grid; place-items: center; z-index: 30; }
  h2 { font-family: var(--font-head); font-size: 0.95rem; margin: 0 0 8px; }
</style>