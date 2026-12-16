<script lang="ts">
  import { ChartPie, ReceiptText, Settings, Wallet } from '@lucide/svelte'
  import { app, type Page } from '../stores/app.svelte'
  import { communityName, initials } from '../text'

  const nav: { id: Page; label: string; icon: typeof ChartPie }[] = [
    { id: 'apercu', label: 'Aperçu', icon: ChartPie },
    { id: 'recettes', label: 'Recettes', icon: Wallet },
    { id: 'depenses', label: 'Dépenses', icon: ReceiptText },
  ]

  const name = $derived(communityName(app.settings))
  const place = $derived(app.settings.city?.trim() || 'Gestion du syndic')
</script>

{#snippet item(id: Page, label: string, Icon: typeof ChartPie)}
  <button
    class="nav-row flex h-9 w-full items-center gap-2.5 rounded-control px-2.5 text-left text-sm
      {app.page === id ? 'active bg-card font-medium text-fg' : 'text-fg-2 hover:bg-raised hover:text-fg'}"
    aria-current={app.page === id ? 'page' : undefined}
    onclick={() => (app.page = id)}
  >
    <Icon size={16} strokeWidth={1.5} class={app.page === id ? 'text-accent-ink' : 'text-fg-3'} />
    {label}
  </button>
{/snippet}

<aside class="flex h-full w-[248px] shrink-0 flex-col border-r border-line bg-sidebar px-3 pt-4 pb-3">
  <div class="flex items-center gap-3 px-1.5 pb-6">
    {#if app.logo}
      <div class="grid size-9 shrink-0 place-items-center overflow-hidden rounded-control border border-line bg-card">
        <img src={app.logo} alt="" class="size-full object-contain p-0.5" />
      </div>
    {:else}
      <div
        class="monogram grid size-9 shrink-0 place-items-center rounded-control bg-accent text-[13px] font-semibold text-on-accent"
        aria-hidden="true"
      >
        {initials(name)}
      </div>
    {/if}
    <div class="min-w-0">
      <div class="truncate text-sm font-medium text-fg" title={name}>{name}</div>
      <div class="truncate text-xs text-fg-3">{place}</div>
    </div>
  </div>

  <nav class="flex flex-col gap-0.5" aria-label="Navigation principale">
    {#each nav as n (n.id)}
      {@render item(n.id, n.label, n.icon)}
    {/each}
  </nav>

  <div class="mt-auto flex flex-col gap-0.5">
    {@render item('parametres', 'Paramètres', Settings)}
    <div class="px-2.5 pt-3 font-mono text-[11px] text-fg-3">v{app.info?.version ?? ''}</div>
  </div>
</aside>

<style>
  .nav-row {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .nav-row.active {
    box-shadow:
      0 0 0 1px var(--line),
      var(--shadow-sm);
  }
  .monogram {
    transition: background-color var(--dur-enter) var(--ease-out), color var(--dur-enter) var(--ease-out);
  }
</style>
