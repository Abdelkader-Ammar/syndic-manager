<script lang="ts">
  import { ChartPie, Cloud, CloudAlert, CloudOff, PanelLeftClose, PanelLeftOpen, ReceiptText, Settings, Wallet } from '@lucide/svelte'
  import { t, type Key } from '../i18n/index.svelte'
  import { app, SIDEBAR, type Page } from '../stores/app.svelte'
  import { communityName, initials } from '../text'

  const nav: { id: Page; label: Key; icon: typeof ChartPie }[] = [
    { id: 'apercu', label: 'nav.overview', icon: ChartPie },
    { id: 'recettes', label: 'nav.income', icon: Wallet },
    { id: 'depenses', label: 'nav.expenses', icon: ReceiptText },
  ]

  const collapsed = $derived(app.sidebarShownCollapsed)
  // During a drag the width lives here and is applied once per frame; the store is written on release.
  let dragWidth = $state<number | null>(null)
  const width = $derived(collapsed ? SIDEBAR.collapsed : (dragWidth ?? app.sidebarWidth))
  const name = $derived(communityName(app.settings, t('community.fallback')))
  const place = $derived(app.settings.city?.trim() || t('community.tagline'))

  // ---- drag to resize; dragging well below the minimum collapses it
  let dragging = $state(false)
  function startDrag(e: PointerEvent) {
    if (app.narrow) return
    dragging = true
    const handle = e.currentTarget as HTMLElement
    handle.setPointerCapture(e.pointerId)
    let x = e.clientX
    let frame = 0
    const apply = () => {
      frame = 0
      if (x < SIDEBAR.min - 60) {
        if (!app.sidebarCollapsed) app.toggleSidebar(true)
        dragWidth = null
      } else {
        if (app.sidebarCollapsed) app.toggleSidebar(false)
        dragWidth = Math.min(SIDEBAR.max, Math.max(SIDEBAR.min, Math.round(x)))
      }
    }
    const move = (ev: PointerEvent) => {
      x = ev.clientX
      if (!frame) frame = requestAnimationFrame(apply)
    }
    const up = () => {
      if (frame) cancelAnimationFrame(frame)
      if (dragWidth !== null) app.setSidebarWidth(dragWidth)
      dragWidth = null
      dragging = false
      handle.removeEventListener('pointermove', move)
      handle.removeEventListener('pointerup', up)
    }
    handle.addEventListener('pointermove', move)
    handle.addEventListener('pointerup', up)
  }

  function onHandleKey(e: KeyboardEvent) {
    if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      e.preventDefault()
      if (app.sidebarCollapsed) return app.toggleSidebar(false)
      app.setSidebarWidth(app.sidebarWidth + (e.key === 'ArrowRight' ? 16 : -16))
    }
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      app.toggleSidebar()
    }
  }
</script>

{#snippet item(id: Page, label: string, Icon: typeof ChartPie)}
  <button
    class="nav-row flex h-9 w-full items-center gap-2.5 rounded-control text-left text-sm
      {collapsed ? 'justify-center px-0' : 'px-2.5'}
      {app.page === id ? 'active bg-card font-medium text-fg' : 'text-fg-2 hover:bg-raised hover:text-fg'}"
    aria-current={app.page === id ? 'page' : undefined}
    aria-label={collapsed ? label : undefined}
    title={collapsed ? label : undefined}
    onclick={() => app.navigate(id)}
  >
    <Icon size={18} strokeWidth={1.5} class="shrink-0 {app.page === id ? 'text-accent-ink' : 'text-fg-3'}" />
    {#if !collapsed}<span class="truncate">{label}</span>{/if}
  </button>
{/snippet}

<aside
  class="sidebar relative flex h-full shrink-0 flex-col border-r border-line bg-sidebar pt-4 pb-3 {collapsed ? 'px-2' : 'px-3'}"
  class:dragging
  style="width:{width}px"
>
  <div class="flex items-center gap-3 pb-6 {collapsed ? 'justify-center' : 'px-1.5'}">
    {#if app.logo}
      <div
        class="grid shrink-0 place-items-center overflow-hidden rounded-[10px] border border-line bg-card {collapsed
          ? 'size-11'
          : 'size-12'}"
      >
        <img src={app.logo} alt="" width="48" height="48" class="size-full object-contain p-1" />
      </div>
    {:else}
      <div
        class="monogram grid shrink-0 place-items-center rounded-[10px] bg-accent text-[15px] font-semibold text-on-accent {collapsed
          ? 'size-11'
          : 'size-12'}"
        aria-hidden="true"
      >
        {initials(name)}
      </div>
    {/if}
    {#if !collapsed}
      <div class="min-w-0">
        <div class="truncate text-sm font-medium text-fg" title={name}>{name}</div>
        <div class="truncate text-xs text-fg-3">{place}</div>
      </div>
    {/if}
  </div>

  <nav class="flex flex-col gap-0.5" aria-label={t('nav.main')}>
    {#each nav as n (n.id)}
      {@render item(n.id, t(n.label), n.icon)}
    {/each}
  </nav>

  <div class="mt-auto flex flex-col gap-0.5">
    {#if app.sync?.shared}
      {@const Icon = app.syncState === 'offline' ? CloudOff : app.syncState === 'error' ? CloudAlert : Cloud}
      {@const since = app.syncTime && app.syncState !== 'ok' && app.syncState !== 'syncing' ? ` · ${app.syncTime}` : ''}
      <button
        class="nav-row flex h-9 w-full items-center gap-2.5 rounded-control text-left text-sm text-fg-3 hover:bg-raised hover:text-fg
          {collapsed ? 'justify-center px-0' : 'px-2.5'}"
        aria-label={app.syncLabel + since}
        title={app.syncError ?? t('sync.synced_at', { time: app.syncTime ?? '—' })}
        onclick={() => app.openSettings('donnees')}
      >
        <Icon size={18} strokeWidth={1.5} class="shrink-0 {app.syncState === 'error' ? 'text-neg' : ''}" />
        {#if !collapsed}<span class="truncate">{app.syncLabel}{since}</span>{/if}
      </button>
    {/if}
    {@render item('parametres', t('nav.settings'), Settings)}
    {#if !app.narrow}
      <button
        class="nav-row flex h-9 w-full items-center gap-2.5 rounded-control text-left text-sm text-fg-3 hover:bg-raised hover:text-fg
          {collapsed ? 'justify-center px-0' : 'px-2.5'}"
        aria-label={collapsed ? t('nav.expand') : t('nav.collapse')}
        title={`${collapsed ? t('nav.expand') : t('nav.collapse')} (Ctrl B)`}
        onclick={() => app.toggleSidebar()}
      >
        {#if collapsed}
          <PanelLeftOpen size={18} strokeWidth={1.5} />
        {:else}
          <PanelLeftClose size={18} strokeWidth={1.5} />
          <span class="truncate">{t('nav.collapse')}</span>
        {/if}
      </button>
    {/if}
    {#if !collapsed}<div class="px-2.5 pt-2 font-mono text-[11px] text-fg-3">v{app.info?.version ?? ''}</div>{/if}
  </div>

  {#if !app.narrow}
    <!-- WAI-ARIA window splitter: a focusable separator is the documented pattern for resizable panes. -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div
      role="separator"
      aria-orientation="vertical"
      aria-label={t('nav.resize')}
      aria-valuemin={SIDEBAR.min}
      aria-valuemax={SIDEBAR.max}
      aria-valuenow={collapsed ? SIDEBAR.collapsed : app.sidebarWidth}
      tabindex="0"
      class="handle absolute top-0 -right-1 z-10 h-full w-2 cursor-col-resize"
      onpointerdown={startDrag}
      onkeydown={onHandleKey}
      ondblclick={() => app.toggleSidebar()}
    ></div>
  {/if}
</aside>

<style>
  .sidebar.dragging {
    user-select: none;
  }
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
  .handle::after {
    content: '';
    position: absolute;
    inset: 0 3px;
    background: var(--accent);
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease-out);
  }
  .handle:hover::after,
  .handle:focus-visible::after,
  .dragging .handle::after {
    opacity: 0.6;
  }
  .handle:focus-visible {
    outline: none;
  }
</style>
