<script lang="ts">
  import { CircleAlert, Check } from '@lucide/svelte'
  import { fly } from 'svelte/transition'
  import { dur, ease } from '../motion'
  import { app } from '../stores/app.svelte'
</script>

<div class="pointer-events-none fixed right-6 bottom-6 z-50 flex flex-col gap-2" aria-live="polite">
  {#each app.toasts as t (t.id)}
    <div
      class="flex items-center gap-2.5 rounded-card border border-line bg-card py-2.5 pr-4 pl-3 text-sm text-fg shadow-float"
      in:fly={{ y: 8, duration: dur(260), easing: ease }}
      out:fly={{ y: 4, duration: dur(160), easing: ease }}
    >
      {#if t.tone === 'error'}
        <CircleAlert size={16} strokeWidth={1.5} class="text-neg" />
      {:else}
        <Check size={16} strokeWidth={1.5} class="text-pos" />
      {/if}
      {t.text}
    </div>
  {/each}
</div>
