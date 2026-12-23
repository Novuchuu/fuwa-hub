<script lang="ts">
  import { onMount } from 'svelte';
  import '../app.css';
  import { dayOf } from '@fuwa/core/dates';
  import { writeHubCommand } from '@fuwa/core/hub';
  import { APPS, type HubTarget, type QuickApp } from '$lib/apps';
  import { appDisplayName, loadAllToday, waitingByApp } from '$lib/today';
  import { anytimeTasks, mergeRail, type RailItem } from '$lib/timeline';
  import { itemCommand, type Command, type PendingItem } from '$lib/commands';
  import { inApp, launchApp, message, runSuiteSync, syncStrip, type SyncNote } from '$lib/native';
  import { reconcilePending, dropPendingId, pendingForItem } from '$lib/pending';
  import { applyHubTheme, cycleToneMode, loadFamily, loadToneMode, saveFamily, saveToneMode, toneLabel } from '$lib/theme';
  import { summaries, shortcutKey, launchTarget, syncSummary } from '$lib/hub';
  import Icon from '$lib/Icon.svelte';
  import Editor from '$lib/Editor.svelte';
  import Sheet from '$lib/Sheet.svelte';
  import AwayFolder from '$lib/AwayFolder.svelte';

  type Modal = { type: 'editor'; target: HubTarget; item?: RailItem } | { type: 'keys' | 'folder' };
  const shortcuts = [
    ['A / +', 'Quick add'], ['/', 'New note'], ['J / K', 'Next or previous item'], ['E', 'Edit selected item'],
    ['Space', 'Check selected item'], ['X / U', 'Remove or undo in Focus'], ['D', 'Expand or collapse today'],
    ['F P N C', 'Open Focus, Plan, Note or Cards'], ['R', 'Review cards'], ['S', 'Sync apps'],
    ['T / Shift T', 'Change theme or tone'], ['?', 'Keyboard shortcuts'], ['Esc', 'Close dialog']
  ];
  let theme = $state(loadFamily());
  let tone = $state(loadToneMode());
  let now = $state(new Date());
  let data = $state<Awaited<ReturnType<typeof loadAllToday>>>({
    focus: null, plan: null, note: null, cards: null,
    pendingToday: { focus: null, plan: null, note: null, cards: null },
  });
  let waiting = $state<Partial<Record<QuickApp, boolean>>>({});
  let pending = $state<PendingItem[]>([]);
  let modal = $state<Modal | null>(null);
  let expanded = $state(false);
  let syncing = $state(false);
  let writing = $state(false);
  let latest = $state<SyncNote>();
  let syncResult = $state('');
  let syncPinned = $state(false);
  let toast = $state('');
  let undo = $state<{ id: string; item: RailItem }>();
  let hideToast: ReturnType<typeof setTimeout>;
  let hideUndo: ReturnType<typeof setTimeout>;
  const day = $derived(dayOf(now));
  const greeting = $derived(now.getHours() < 12 ? 'morning' : now.getHours() < 18 ? 'afternoon' : 'evening');
  const date = $derived(now.toLocaleDateString('en-US', { weekday: 'long', month: 'long', day: 'numeric' }));
  const rail = $derived(mergeRail(now.getHours() * 60 + now.getMinutes(), data.plan, data.focus, data.cards, data.note));
  const tasks = $derived(anytimeTasks(data.focus));
  const sections = $derived([
    { title: 'Today', items: rail, target: 'event', icon: 'calendar', empty: 'Your day is open' },
    { title: 'Anytime', items: tasks, target: 'task', icon: 'tasks', empty: 'No open tasks' }
  ] as const);
  const stats = $derived(summaries(data));

  function switchTheme() {
    theme = theme === 'fuwa' ? 'dango' : 'fuwa';
    saveFamily(theme);
  }

  function switchTone() {
    tone = cycleToneMode(tone);
    saveToneMode(tone);
  }

  $effect(() => applyHubTheme(theme, tone));

  function notify(text: string) {
    clearTimeout(hideToast);
    toast = text;
    hideToast = setTimeout(() => toast = '', 5000);
  }

  async function launch(app: QuickApp, study = false) {
    try { await launchApp(app, study); }
    catch (e) { notify(message(e)); }
  }

  async function sync() {
    if (syncing) return;
    syncing = true;
    try {
      const { notes, ran, failed } = await runSuiteSync();
      latest = notes[0];
      syncResult = syncSummary(ran, failed);
      syncPinned = failed > 0;
    } catch (e) {
      syncResult = message(e);
      syncPinned = true;
    } finally {
      syncing = false;
    }
  }

  onMount(() => {
    let disposed = false;
    let timer: ReturnType<typeof setTimeout>;
    const mq = matchMedia('(prefers-color-scheme: dark)');
    const scheme = () => applyHubTheme(theme, tone);
    mq.addEventListener('change', scheme);
    async function refresh() {
      now = new Date();
      try {
        const [next, inbox, notes] = await Promise.all([loadAllToday(day), waitingByApp(), syncStrip()]);
        if (disposed) return;
        data = next;
        pending = reconcilePending(pending, next.pendingToday, inbox);
        if (undo && pending.some(p => p.id === undo?.id && p.status === 'error')) undo = undefined;
        waiting = inbox;
        if (!syncing && notes[0] && notes[0].at > (latest?.at ?? 0)) {
          latest = notes[0];
          if (!syncPinned) syncResult = '';
        }
      } catch (e) {
        notify(message(e));
      } finally {
        if (!disposed) timer = setTimeout(refresh, 2000);
      }
    }
    void refresh();
    return () => {
      disposed = true;
      clearTimeout(timer);
      clearTimeout(hideToast);
      clearTimeout(hideUndo);
      mq.removeEventListener('change', scheme);
    };
  });

  function close() { modal = null; }
  function add(target: HubTarget = 'note') { modal = { type: 'editor', target }; }

  async function send(cmd: Command, text: string, item?: RailItem) {
    if (!inApp()) throw new Error('Open Fuwa Hub on your desktop to save changes.');
    if (writing) throw new Error('Another change is being saved. Try again.');
    writing = true;
    try {
      const result = await writeHubCommand(cmd);
      if (!result.ok) throw new Error('Could not queue this change. Please try again.');
      pending = [...pending, { ...result, app: cmd.app, text, at: Date.now(), status: 'pending' }];
      if (cmd.op === 'remove' && item) {
        toast = '';
        clearTimeout(hideUndo);
        undo = { item, id: result.id };
        hideUndo = setTimeout(() => undo = undefined, 8000);
      } else notify('Sent to ' + appDisplayName(cmd.app));
    } finally {
      writing = false;
    }
  }

  function edit(item: RailItem) {
    if (item.kind === 'note' || item.kind === 'card' || item.kind === 'session') {
      void launch(item.app, item.kind === 'card');
    } else if (item.kind !== 'now') {
      modal = { type: 'editor', target: item.kind === 'due' ? 'event' : item.kind, item };
    }
  }

  async function change(item: RailItem, op: 'check' | 'remove' | 'restore') {
    if (writing || (op !== 'restore' && pendingForItem(pending, item.app, item.id))) return;
    const cmd = itemCommand(item, op, day);
    if (!cmd) return;
    try {
      await send(cmd, item.title, item);
      if (op === 'restore') undo = undefined;
    } catch (e) { notify(message(e)); }
  }

  function onKey(e: KeyboardEvent) {
    const key = shortcutKey(e);
    if (modal || !key) return;
    const target = e.target as HTMLElement;
    const rows = Array.from(document.querySelectorAll<HTMLButtonElement>('.row-title:not(:disabled)'));
    const row = target.closest?.('li')?.querySelector<HTMLButtonElement>('.row-title');
    if (['j','k','arrowdown','arrowup'].includes(key) && rows.length) {
      e.preventDefault();
      const delta = key === 'j' || key === 'arrowdown' ? 1 : -1;
      const i = row ? rows.indexOf(row) : delta > 0 ? -1 : rows.length;
      rows[Math.min(rows.length - 1, Math.max(0, i + delta))].focus();
      return;
    }
    if (row && key === ' ' && row === target && row.closest('li')?.querySelector('.check')) {
      e.preventDefault();
      row.closest('li')?.querySelector<HTMLButtonElement>('.check')?.click();
    } else if (key === 'e') row?.click();
    else if (key === 'x' || key === 'delete') row?.closest('li')?.querySelector<HTMLButtonElement>('.remove')?.click();
    else if (key === 'u' && undo) void change(undo.item, 'restore');
    else if (key === 's') void sync();
    else if (key === 't') e.shiftKey ? switchTone() : switchTheme();
    else if (key === 'd') expanded = !expanded;
    else if (key === '?') modal = { type: 'keys' };
    else if (key === 'a' || key === '/' || key === '+') {
      e.preventDefault();
      const group = row?.closest('section')?.dataset.target;
      add(key === '+' && (group === 'event' || group === 'task') ? group : 'note');
    } else if (key === 'r') void launch('cards', true);
    else {
      const app = launchTarget(key);
      if (app) void launch(app);
    }
  }
</script>

<svelte:head><title>Fuwa Hub</title></svelte:head>
<svelte:window onkeydown={onKey} />
<div class="hub">
  <header class="spread">
    <div class="brand"><img src="/apps/fuwa-hub.png" alt="" />Fuwa Hub</div>
    <nav aria-label="Preferences">
      <button title="Switch theme (T)" onclick={switchTheme}><Icon name="palette" />{theme === 'fuwa' ? 'Fuwa' : 'Dango'}</button>
      <button title="Switch tone (Shift T)" onclick={switchTone}><Icon name="tone" />{toneLabel(tone)}</button>
      <button class="icon" aria-label="Keyboard shortcuts" title="Keyboard shortcuts (?)" onclick={() => modal = { type: 'keys' }}><Icon name="keys" size={21} /></button>
    </nav>
  </header>

  <main>
    <div class="welcome spread">
      <div>
        <div class="date">{date}</div>
        <h1>Good {greeting}, Novu<span>.</span></h1>
      </div>
      <div class="actions">
        <button class="soft" onclick={sync} disabled={syncing}><Icon name="sync" />{syncing ? 'Syncing…' : 'Sync'}</button>
        <button class="primary" onclick={() => add()}><Icon name="add" />Quick add</button>
      </div>
    </div>

    <nav class="apps" aria-label="Open apps">
      {#each APPS as app}
        {@const queued = waiting[app.hub] || pending.some(p => p.app === app.hub && p.status === 'pending')}
        <button class="tile" data-app={app.hub} title={'Open ' + app.name} onclick={() => launch(app.hub)}>
          <img src={'/apps/' + app.exe + '.png'} alt="" />
          <span class="summary"><strong>{app.name}</strong>
            <small>{queued ? 'Waiting for ' + app.name : stats[app.hub]}</small>
          </span>
          <Icon name="open" size={16} />
        </button>
      {/each}
    </nav>

    {#each pending.filter(p => p.status === 'error') as p (p.id)}
      <div class="spread notice" role="alert">
        <span>{appDisplayName(p.app)} has not confirmed “{p.text}” · {p.err}</span>
        <button onclick={() => pending = dropPendingId(pending, p.id)}>Dismiss</button>
      </div>
    {/each}

    <div class="panels">
      {#each sections as section}
        {@const { title, items, target } = section}
        <section aria-label={title} data-target={target}>
          <div class="spread head">
            <h2><Icon name={section.icon} size={21} />{title}</h2>
            <button class="add" onclick={() => add(target)}><Icon name="add" size={16} />Add {target}</button>
          </div>
          {#if items.length}
            <ul>
              {#each expanded ? items : items.slice(0, 6) as item, i (item.app + item.kind + item.id + i)}
                {#if item.kind === 'now'}
                  <li class="now">Now</li>
                {:else}
                  {@const queued = !!pendingForItem(pending, item.app, item.id)}
                  {@const readOnly = ['card', 'note', 'session'].includes(item.kind)}
                  <li class:done={item.done} data-app={item.app}>
                    {#if itemCommand(item, 'check', day)}
                      <button class="check" aria-label={(item.done ? 'Uncheck ' : 'Check ') + item.title}
                        aria-pressed={!!item.done} disabled={queued} onclick={() => change(item, 'check')}>
                        {#if item.done}<Icon name="check" size={16} />{/if}
                      </button>
                    {:else}<span class="dot"></span>{/if}
                    <button class="row-title" disabled={queued} onclick={() => edit(item)}>
                      <span>{item.title}</span>
                      <small>{queued ? 'Pending' : item.sub || (item.minutes ? item.minutes + ' min' : item.kind)}</small>
                      <Icon name={readOnly ? 'open' : 'edit'} size={15} />
                    </button>
                    {#if itemCommand(item, 'remove', day)}
                      <button class="icon remove" disabled={queued} aria-label={'Remove ' + item.title}
                        onclick={() => change(item, 'remove')}><Icon name="trash" size={16} /></button>
                    {/if}
                  </li>
                {/if}
              {/each}
            </ul>
          {:else}
            <div class="empty">
              <svg viewBox="0 0 110 80" width="106" aria-hidden="true">
                <ellipse cx="55" cy="70" rx="37" ry="4" fill="currentColor" opacity=".1"/>
                <g stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none">
                  <path d="M12 39h10m-5-5v10m70-23h10m-5-5v10M33 9v4m-2-2h4" />
                  {#if target === 'event'}
                    <circle cx="61" cy="31" r="17" fill="#f6cd83" stroke="none"/>
                    <path d="M36 59a10 10 0 1 1 1-20 18 18 0 0 1 34 1 10 10 0 1 1 2 19Z" fill="var(--card-solid)"/>
                    <path d="M48 48q2 3 5 0m6 0q2 3 5 0"/>
                  {:else}
                    <path d="M55 46Q49 24 68 14Q71 31 55 36M53 42Q52 23 32 24Q33 41 53 42" fill="var(--accent-soft)"/>
                    <path d="M36 44h38l-5 20q-1 4-5 4H46q-4 0-5-4Z" fill="var(--card-solid)"/>
                    <path d="M49 55q2 3 4 0m5 0q2 3 4 0"/>
                  {/if}
                </g>
              </svg>
              <h3>{section.empty}</h3>
              <small>{target === 'event' ? 'Events, habits and notes appear here.' : 'Add a task to pick up when you’re ready.'}</small>
            </div>
          {/if}
          {#if items.length > 6}
            <button class="more" aria-expanded={expanded} onclick={() => expanded = !expanded}>{expanded ? 'Show less' : 'Show full day'}</button>
          {/if}
        </section>
      {/each}
    </div>
  </main>

  <footer class="spread">
    <div role="status">
      <span>{syncing ? 'Checking apps…' : syncResult || (inApp() ? 'Local dashboard' : 'Desktop preview')}</span>
      {#if latest}<small>{latest.detail} · {new Date(latest.at).toLocaleString([], {dateStyle: 'short', timeStyle: 'short'})}</small>{/if}
    </div>
    <button onclick={() => modal = { type: 'folder' }}><Icon name="folder" />Away folder</button>
  </footer>
</div>

{#if modal?.type === 'editor'}
  <Editor initial={modal.target} item={modal.item} {day} decks={data.cards?.decks ?? []} {send} {close} />
{:else if modal?.type === 'folder'}
  <AwayFolder {close} saved={notify} />
{:else if modal?.type === 'keys'}
  <Sheet title="Keyboard shortcuts" {close}>
    {#each shortcuts as [key, description]}
      <div class="spread shortcut"><span>{description}</span><kbd>{key}</kbd></div>
    {/each}
  </Sheet>
{/if}
{#if undo || toast}
  <div class="toast" role="status">
    {#if undo}
      Removal sent to Focus <button disabled={writing} onclick={() => undo && change(undo.item, 'restore')}>Undo</button>
    {:else}{toast}{/if}
  </div>
{/if}
