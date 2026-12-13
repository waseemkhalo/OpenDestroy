<script lang="ts">
  import { flip } from 'svelte/animate';
  import { fade } from 'svelte/transition';
  import { cubicOut } from 'svelte/easing';
  import { arrangeWords, liveTail, splitWords } from './liveWords';

  let {
    text = '',
    truncated = false,
    processing = false,
    settle = null,
  }: {
    text?: string;
    truncated?: boolean;
    processing?: boolean;
    settle?: { from: string; to: string } | null;
  } = $props();

  const reduced = typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  const ms = (value: number) => (reduced ? 0 : value);

  // Live stage: the most recent words, keyed by position in the transcript so
  // a revised word updates in place and only new words fade in.
  const tail = $derived(liveTail(text));
  const offset = $derived(splitWords(text).length - tail.words.length);

  // Rearrange stage: show the raw words with removals marked, then let the
  // surviving words glide into the final order.
  const arrangement = $derived(settle ? arrangeWords(settle.from, settle.to) : null);
  let settled = $state(false);
  $effect(() => {
    if (!arrangement) return;
    settled = false;
    const timer = setTimeout(() => (settled = true), ms(280));
    return () => clearTimeout(timer);
  });
  const shown = $derived(arrangement ? (settled ? arrangement.after : arrangement.before) : []);
</script>

{#if arrangement}
  <p class="words settle" aria-label={settle?.to}>
    {#each shown as word (word.key)}
      <span
        class="word {word.state}"
        class:settled
        animate:flip={{ duration: ms(420), easing: cubicOut }}
        in:fade={{ duration: ms(260), delay: ms(140) }}
        out:fade={{ duration: ms(200) }}
      >{word.text}</span>
    {/each}
  </p>
{:else}
  <p class="words live" class:processing aria-live="polite" aria-label="Words so far">
    {#if tail.clipped || truncated}<span class="word ellipsis" aria-hidden="true">…</span>{/if}
    {#each tail.words as word, index (offset + index)}
      <span class="word" in:fade={{ duration: ms(160) }}>{word}</span>
    {/each}
  </p>
{/if}

<style>
  .words {
    display: flex;
    flex-wrap: wrap;
    align-content: flex-end;
    gap: 2px 5px;
    height: 100%;
    margin: 0;
    overflow: hidden;
    color: #f1eee7;
    font: 400 13px/1.45 -apple-system, BlinkMacSystemFont, sans-serif;
  }
  .word { display: inline-block; white-space: pre; transition: color 300ms ease, opacity 300ms ease; }
  .ellipsis { color: #85847f; }
  .live.processing .word { color: #c7c3b9; }
  .settle { align-content: flex-start; }
  .word.removed { color: #e25345; text-decoration: line-through; opacity: 0.8; }
  .word.added { color: #f0cf7c; }
  .word.added.settled { animation: added-settle 900ms ease 300ms forwards; }
  @keyframes added-settle { to { color: #f1eee7; } }
  @media (prefers-reduced-motion: reduce) {
    .word { transition: none; }
    .word.added.settled { animation: none; color: #f1eee7; }
  }
</style>
