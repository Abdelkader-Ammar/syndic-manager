<script lang="ts">
  import { Check, ChevronDown } from '@lucide/svelte'
  import { fly } from 'svelte/transition'
  import { t } from '../i18n/index.svelte'
  import { dur, ease } from '../motion'
  import { app } from '../stores/app.svelte'

  let open = $state(false)
  let root: HTMLDivElement

  function choose(y: number) {
    app.year = y
    open = false
  }

  function onWindowClick(e: MouseEvent) {
    if (open && !root.contains(e.target as Node)) open = false
  }

  function onKey(e: KeyboardEvent) {
    if (!open) return
    if (e.key === 'Escape') open = false
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault()
      const i = app.years.indexOf(app.year)
      const next = e.key === 'ArrowDown' ? Math.min(app.years.length - 1, i + 1) : Math.max(0, i - 1)
      app.year = app.years[next]
    }
    if (e.key === 'Enter') open = false
  }
</script>

<svelte:window onclick={onWindowClick} onkeydown={onKey} />

<div class="relative" bind:this={root}>
  <button
    class="trigger flex h-9 items-center gap-2 rounded-control border border-line-strong bg-card pr-2.5 pl-3 text-sm shadow-sm hover:bg-raised"
    aria-haspopup="listbox"
    aria-expanded={open}
    onclick={() => (open = !open)}
  >
    <span class="hidden text-fg-2 @lg:inline">{t('topbar.fiscal_year')}</span>
    <span class="font-mono font-medium tabular-nums text-fg">{app.year}</span>
    <ChevronDown size={16} strokeWidth={1.5} class="text-fg-3" />
  </button>

  {#if open}
    <ul
      role="listbox"
      aria-label={t('topbar.fiscal_year')}
      class="absolute right-0 z-20 mt-1.5 min-w-44 rounded-card border border-line bg-card p-1 shadow-float"
      transition:fly={{ y: -4, duration: dur(180), easing: ease }}
    >
      {#each app.years as y (y)}
        <li role="presentation">
          <button
            role="option"
            aria-selected={y === app.year}
            class="row flex h-8 w-full items-center justify-between rounded-[6px] px-2.5 text-sm hover:bg-raised
              {y === app.year ? 'text-fg' : 'text-fg-2'}"
            onclick={() => choose(y)}
          >
            <span class="font-mono tabular-nums">{y}</span>
            {#if y === app.year}<Check size={16} strokeWidth={1.5} class="text-accent-ink" />{/if}
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .trigger,
  .row {
    transition: background-color var(--dur-fast) var(--ease-out);
  }
</style>
