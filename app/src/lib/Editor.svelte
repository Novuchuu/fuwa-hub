<script lang="ts">
  import { untrack } from "svelte";
  import { addCommand, itemCommand, targets, type Command } from './commands';
  import type { HubTarget } from './apps';
  import { parseQuickAdd, previewLabel } from './quickadd';
  import type { CardsToday, RailItem } from './timeline';
  import { message } from './native';
  import Sheet from './Sheet.svelte';

  let { initial, item, day, decks, send, close }: {
    initial: HubTarget; item?: RailItem; day: string; decks: NonNullable<CardsToday['decks']>;
    send: (command: Command, text: string) => Promise<void>; close: () => void;
  } = $props();

  const hints = { task: 'What needs doing?', habit: 'Daily habit', event: 'Shift Fri 2-10pm', note: 'A line for today…', card: 'Front of card' };
  const editTitle = $derived(item?.kind === 'due' ? 'Edit item' : item ? 'Edit ' + item.kind : 'Quick add');
  let target = $state<HubTarget>(untrack(() => initial));
  let text = $state(untrack(() => item?.title ?? ''));
  let back = $state('');
  let deck = $state('');
  let busy = $state(false);
  let error = $state('');
  let input: HTMLInputElement;
  const preview = $derived(parseQuickAdd(text, target, day));
  const command = $derived(item ? itemCommand(item, 'edit', day, text)
    : addCommand(target, preview, day, decks.some(d => d.id === deck) ? deck : '', back));

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (!command || busy) return;
    busy = true;
    try {
      await send(command, text.trim());
      close();
    } catch (e) {
      error = message(e);
    } finally {
      busy = false;
    }
  }
</script>

<Sheet title={editTitle} {close} {busy}>
  <form onsubmit={submit}>
    {#if !item}
      <div class="targets">
        {#each targets as type}
          <button type="button" aria-pressed={target === type} disabled={busy}
            onclick={() => { target = type; error = ''; input.focus(); }}>{type}</button>
        {/each}
      </div>
    {/if}
    <input aria-label={target === 'card' ? 'Front' : 'Text'} bind:this={input} required bind:value={text}
      disabled={busy} placeholder={hints[target]} />
    {#if !item && target === 'card'}
      <input aria-label="Back" required bind:value={back} disabled={busy} placeholder="Back of card" />
      <select aria-label="Deck" bind:value={deck} required disabled={busy}>
        <option value="">Choose a deck</option>
        {#each decks as d}<option value={d.id}>{d.name}</option>{/each}
      </select>
      {#if !decks.length}<small>Create a deck in Cards first.</small>{/if}
    {:else if !item && target === 'event' && text.trim()}
      <small>{preview.kind === 'event' ? previewLabel(preview) : 'Try a time range like Fri 9-12pm.'}</small>
    {/if}
    {#if error}<div role="alert">{error}</div>{/if}
    <button class="primary" disabled={!command || busy}>{item ? 'Save' : 'Add ' + target}</button>
  </form>
</Sheet>
