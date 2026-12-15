<script lang="ts">
  import { onMount } from 'svelte';
  import '../app.css';
  import { APPS, type HubTarget } from '$lib/apps';
  import { readAppToday, mergeTimeline, notePending, type NoteToday } from '$lib/today';
  import { parseQuickAdd, previewLabel } from '$lib/quickadd';
  import { sendFromPreview, targetEnabled, targetHint, type PendingItem } from '$lib/commands';
  import { hubInboxList } from '@fuwa/core/native';
  import { launchApp, syncStrip } from '$lib/native';
  import { weekdayShort, monthShort, dateNum, today } from '@fuwa/core/dates';

  const TARGETS: HubTarget[] = ['task', 'habit', 'event', 'note', 'card'];
  let theme = $state<'fuwa' | 'dango'>('fuwa');
  let half = $state(false);
  let fullDay = $state(false);
  let quick = $state(false);
  let targetIx = $state(3);
  let quickText = $state('');
  let noteToday = $state<NoteToday | null>(null);
  let pending = $state<PendingItem[]>([]);
  let syncLine = $state('Synced locally');
  let keysOpen = $state(false);

  const target = $derived(TARGETS[targetIx]);
  const preview = $derived(parseQuickAdd(quickText, target));
  const headerDay = $derived(`${weekdayShort(today())} ${monthShort(today())} ${dateNum(today())}`);

  async function refresh() {
    noteToday = await readAppToday('note');
    for (const p of pending) {
      if (notePending(noteToday, p.id)) p.status = 'pending';
      else p.status = 'done' as unknown as PendingItem['status'];
    }
    pending = pending.filter((p) => p.status === 'pending' || Date.now() - p.at < 8000);
    const strip = await syncStrip();
    if (strip[0]) {
      const mins = Math.round((Date.now() - strip[0].at) / 60_000);
      syncLine = `${strip[0].detail} · ${mins} min ago`;
    }
    const inbox = await hubInboxList('note');
    if (inbox.length && pending.some((p) => p.status === 'pending' && Date.now() - p.at > 10_000)) {
      pending = pending.map((p) => (p.status === 'pending' && Date.now() - p.at > 10_000 ? { ...p, status: 'waiting' } : p));
    }
  }

  async function submitQuick() {
    const r = await sendFromPreview(preview);
    if (r?.ok) {
      pending = [...pending, { id: r.id, eid: r.eid, app: 'note', text: quickText, at: Date.now(), status: 'pending' }];
      quickText = '';
      quick = false;
      await refresh();
    }
  }

  function onKey(e: KeyboardEvent) {
    if (quick || (e.target as HTMLElement).closest('input, textarea')) {
      if (e.key === 'Escape') quick = false;
      if (quick && e.key === 'Tab') {
        e.preventDefault();
        targetIx = (targetIx + (e.shiftKey ? TARGETS.length - 1 : 1)) % TARGETS.length;
      }
      if (quick && e.key === 'Enter') void submitQuick();
      return;
    }
    const k = e.key.toLowerCase();
    if (k === 'a') {
      quick = true;
      return;
    }
    if (k === 't') theme = theme === 'fuwa' ? 'dango' : 'fuwa';
    if (k === 'd') fullDay = !fullDay;
    if (k === '?') keysOpen = !keysOpen;
    if (k === 'n') void launchApp('note');
    if (k === 'f') void launchApp('focus');
    if (k === 'p') void launchApp('plan');
    if (k === 'c') void launchApp('cards');
    if (k === '/') {
      quick = true;
      targetIx = 3;
    }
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

<div class="hub" class:half={half || fullDay} class:fullDay>
  <header>
    <h1>Good morning, Novu · {headerDay}</h1>
    <button type="button" class="chip" onclick={() => (theme = theme === 'fuwa' ? 'dango' : 'fuwa')}>T {theme === 'fuwa' ? 'Fuwa' : 'Dango'}</button>
  </header>

  <main>
    <section class="rail" aria-label="Today">
      <h2>Today</h2>
      <ul>
        {#each mergeTimeline(noteToday) as item (item.id)}
          <li class="note">
            <span class="dot note"></span>
            {item.text}
            {#if pending.some((p) => p.eid === item.id || p.text === item.text)}
              <span class="pending" title="Pending"></span>
            {/if}
          </li>
        {/each}
      </ul>
      <p class="muted anytime">Anytime · Focus tasks <span class="soon">coming soon</span></p>
    </section>

    <section class="cards">
      {#each APPS as app}
        <article class="card" style:--accent={app.color} style:--tint={app.tint}>
          <h3>{app.name}</h3>
          {#if app.hub === 'note'}
            <p class="big">{noteToday?.wordCount ?? 0} words</p>
            <p class="snippet">{(noteToday?.lines?.at(-1)?.text ?? '—').slice(0, 80)}</p>
            <button type="button" onclick={() => launchApp('note')}>Open</button>
          {:else}
            <p class="soon">Coming soon</p>
          {/if}
        </article>
      {/each}
    </section>
  </main>

  <footer class="sync">{syncLine}</footer>
  <footer class="whichkeys">a add · / capture · F P N C apps · T theme · ? keys</footer>

  {#if quick}
    <div class="quick" role="dialog" aria-label="Quick add">
      <div class="targets">
        {#each TARGETS as t, i}
          <button type="button" class:active={i === targetIx} disabled={!targetEnabled(t)} onclick={() => (targetIx = i)}>{t}{targetHint(t)}</button>
        {/each}
      </div>
      <input bind:value={quickText} placeholder="Type naturally…" />
      <p class="preview">{previewLabel(preview)}</p>
    </div>
  {/if}

  {#if keysOpen}
    <div class="keysheet" role="dialog"><pre>F P N C open apps · a quick add · / note · D full day · S sync · Esc close</pre><button onclick={() => (keysOpen = false)}>Close</button></div>
  {/if}
</div>

<style>
  .hub { display: grid; grid-template-rows: auto 1fr auto auto; min-height: 100vh; padding: 16px 24px; gap: 12px; background: var(--bg); color: var(--ink); font-family: var(--font-body); }
  header { display: flex; justify-content: space-between; align-items: center; }
  h1 { font-family: var(--font-head); font-size: 1.1rem; font-weight: 500; margin: 0; }
  .chip { border-radius: 999px; border: 1px solid var(--rule); padding: 6px 14px; background: var(--card); cursor: pointer; }
  main { display: grid; grid-template-columns: 1fr 1fr; gap: 20px; }
  .hub.half main { grid-template-columns: 1fr; }
  .rail, .cards { background: var(--card); border-radius: var(--radius); padding: 16px; box-shadow: var(--shadow); }
  .cards { display: grid; grid-template-columns: 1fr 1fr; gap: 12px; }
  ul { list-style: none; padding: 0; margin: 0; }
  li { padding: 8px 0; border-bottom: 1px solid var(--rule); display: flex; gap: 8px; align-items: center; }
  .dot { width: 8px; height: 8px; border-radius: 50%; }
  .dot.note { background: #6b5a9c; }
  .pending { width: 6px; height: 6px; border-radius: 50%; background: var(--accent); opacity: 0.6; margin-left: auto; }
  .soon { opacity: 0.65; font-size: 0.85em; }
  .card { border: 1px solid var(--rule); border-radius: calc(var(--radius) - 4px); padding: 12px; background: var(--card-solid, var(--card)); }
  .card h3 { margin: 0 0 8px; color: var(--accent); font-family: var(--font-head); }
  .sync, .whichkeys { font-size: 0.85rem; color: var(--soft, var(--ink-soft)); text-align: center; }
  .quick { position: fixed; left: 50%; top: 18%; transform: translateX(-50%); width: min(720px, 92vw); background: var(--card); padding: 16px; border-radius: var(--radius); box-shadow: var(--shadow); z-index: 20; }
  .quick input { width: 100%; font: inherit; padding: 10px; border-radius: 12px; border: 1px solid var(--rule); margin-top: 8px; }
  .targets { display: flex; flex-wrap: wrap; gap: 6px; }
  .targets button.active { outline: 2px solid var(--accent); }
  .preview { font-size: 0.9rem; opacity: 0.85; }
  .keysheet { position: fixed; inset: 0; background: rgba(0,0,0,0.35); display: grid; place-items: center; z-index: 30; }
  .keysheet pre { background: var(--card); padding: 20px; border-radius: 16px; max-width: 90vw; }
</style>