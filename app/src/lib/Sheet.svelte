<script lang="ts">
  import { onMount } from 'svelte';
  import type { Snippet } from 'svelte';
  import Icon from './Icon.svelte';

  let { title, close, busy = false, children }: {
    title: string; close: () => void; busy?: boolean; children: Snippet
  } = $props();

  let dialog: HTMLDialogElement;
  onMount(() => {
    dialog.showModal();
    dialog.querySelector('input')?.focus();
    return () => dialog.close();
  });
</script>

<dialog bind:this={dialog} aria-label={title} oncancel={(e) => { e.preventDefault(); if (!busy) close(); }}>
  <div class="spread">
    <h2>{title}</h2>
    <button class="icon" aria-label="Close" disabled={busy} onclick={close}><Icon name="close" /></button>
  </div>
  {@render children()}
</dialog>
