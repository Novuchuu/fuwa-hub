<script lang="ts">
  import { onMount } from 'svelte';
  import { getSuiteAwayFolder, setSuiteAwayFolder, pickFuwaRootFolder, message } from './native';
  import Sheet from './Sheet.svelte';

  let { close, saved }: { close: () => void; saved: (note: string) => void } = $props();
  let path = $state('');
  let enabled = $state(false);
  let error = $state('');
  let busy = $state(false);
  let ready = $state(false);

  async function run(action: () => Promise<void>) {
    if (busy) return;
    busy = true;
    error = '';
    try { await action(); }
    catch (e) { error = message(e); }
    finally { busy = false; }
  }

  onMount(() => {
    void run(async () => {
      path = (await getSuiteAwayFolder()) ?? '';
      enabled = !!path;
      ready = true;
    });
  });

  function save(next: string | null) {
    void run(async () => {
      await setSuiteAwayFolder(next);
      saved(next ? 'Away folder saved for all four apps.' : 'Away folder turned off.');
      close();
    });
  }
</script>

<Sheet title="Away folder" {close} {busy}>
  <p>Choose one Fuwa folder for all four apps. Each app keeps its encrypted files in a separate subfolder. A service like Drive can copy them between devices.</p>
  <form onsubmit={(e) => { e.preventDefault(); if (ready && path.trim()) save(path.trim()); }}>
    <input aria-label="Fuwa folder path" placeholder="Path to your Fuwa folder" disabled={busy || !ready} bind:value={path} />
    {#if error}<div role="alert">{error}</div>{/if}
    <div class="actions">
      <button type="button" disabled={busy || !ready} onclick={() => run(async () => { path = await pickFuwaRootFolder() ?? path; })}>Choose folder…</button>
      {#if enabled}<button type="button" disabled={busy} onclick={() => save(null)}>Turn off</button>{/if}
      <button class="primary" disabled={busy || !ready || !path.trim()}>Save folder</button>
    </div>
  </form>
</Sheet>
