<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { fly } from 'svelte/transition'
  import BankDialog from './lib/components/BankDialog.svelte'
  import Button from './lib/components/Button.svelte'
  import Dialog from './lib/components/Dialog.svelte'
  import DocumentViewer from './lib/components/DocumentViewer.svelte'
  import ExpenseDialog from './lib/components/ExpenseDialog.svelte'
  import UpdateBanner from './lib/components/UpdateBanner.svelte'
  import PaymentDialog from './lib/components/PaymentDialog.svelte'
  import Sidebar from './lib/components/Sidebar.svelte'
  import Toasts from './lib/components/Toasts.svelte'
  import TopBar from './lib/components/TopBar.svelte'
  import { t, type Key } from './lib/i18n/index.svelte'
  import { dur, ease } from './lib/motion'
  import { app, type Page } from './lib/stores/app.svelte'
  import Apercu from './pages/Apercu.svelte'
  import Depenses from './pages/Depenses.svelte'
  import Parametres from './pages/Parametres.svelte'
  import Recettes from './pages/Recettes.svelte'
  import Setup from './pages/Setup.svelte'

  const TITLES: Record<Page, Key> = {
    apercu: 'nav.overview',
    recettes: 'nav.income',
    depenses: 'nav.expenses',
    parametres: 'nav.settings',
  }
  const PAGES = { apercu: Apercu, recettes: Recettes, depenses: Depenses, parametres: Parametres }
  const Current = $derived(PAGES[app.page])

  // Below this viewport width (CSS px, so it follows zoom) the sidebar is forced to icons only.
  const NARROW = 900
  let viewport = $state(window.innerWidth)
  $effect(() => {
    app.narrow = viewport < NARROW
  })

  // The boot screen (index.html) stays long enough to be read as an opening, then fades out while
  // the first page comes in with its animations.
  const BOOT_MS = 450
  let opened = $state(false)
  $effect(() => {
    if (app.ready || app.fatal) open()
  })

  async function open() {
    const boot = document.getElementById('boot')
    if (!boot) return
    await Promise.allSettled([document.fonts.load("1em 'DM Sans Variable'"), new Promise((done) => setTimeout(done, BOOT_MS))])
    opened = true
    await tick()
    boot.classList.add('done')
    setTimeout(() => boot.remove(), 400)
  }

  let leaveOpen = $state(false)
  $effect(() => {
    leaveOpen = app.pendingLeave !== null
  })

  onMount(() => {
    app.init()
    // Registered by hand: Svelte's wheel listeners are passive, and preventDefault is needed here.
    window.addEventListener('wheel', onWheel, { passive: false })
    return () => window.removeEventListener('wheel', onWheel)
  })

  function onKey(e: KeyboardEvent) {
    if (!e.ctrlKey || e.altKey) return
    if (e.key === '=' || e.key === '+') {
      e.preventDefault()
      app.zoomStep(1)
    } else if (e.key === '-') {
      e.preventDefault()
      app.zoomStep(-1)
    } else if (e.key === '0') {
      e.preventDefault()
      app.setZoom(1)
    } else if (e.key.toLowerCase() === 'n' && app.ready && app.setupDone) {
      e.preventDefault()
      if (app.page === 'depenses') app.recordExpense()
      else if (app.unitCount > 0) app.recordPayment()
    } else if (e.key.toLowerCase() === 'b' && app.ready && app.setupDone) {
      e.preventDefault()
      app.toggleSidebar()
    }
  }

  function onWheel(e: WheelEvent) {
    if (!e.ctrlKey) return
    e.preventDefault()
    app.zoomStep(e.deltaY < 0 ? 1 : -1)
  }
</script>

<svelte:window bind:innerWidth={viewport} onkeydown={onKey} />

{#if app.info?.test}
  <div
    class="pointer-events-none fixed bottom-0 left-1/2 z-50 -translate-x-1/2 rounded-t-control bg-warn px-3 py-0.5 text-xs font-medium text-bg"
    role="note"
  >
    {t('app.test_version')}
  </div>
{/if}

{#if !opened}
  <!-- The boot screen from index.html stays up until this point. -->
{:else if app.fatal}
  <div class="grid h-full place-items-center p-8">
    <div class="max-w-md rounded-card border border-line bg-card p-6 shadow-sm" role="alert">
      <h1 class="text-[15px] font-medium text-fg">{t('app.fatal_title')}</h1>
      <p class="mt-2 font-mono text-[13px] break-all text-fg-2">{app.fatal}</p>
    </div>
  </div>
{:else if !app.setupDone || app.wizardActive}
  <Setup />
  <Toasts />
{:else}
  <div class="flex h-full">
    <Sidebar />
    <div class="flex min-w-0 flex-1 flex-col">
      <TopBar title={t(TITLES[app.page])} />
      <main class="@container min-h-0 flex-1 overflow-y-auto">
        {#key app.page}
          <div class="mx-auto max-w-[1440px] px-5 py-6 @3xl:px-8 @3xl:py-7" in:fly={{ y: 8, duration: dur(300), easing: ease }}>
            <Current />
          </div>
        {/key}
      </main>
    </div>
  </div>
  <Toasts />
  <PaymentDialog />
  <ExpenseDialog />
  <BankDialog />
  <DocumentViewer />
  <UpdateBanner />
  <Dialog bind:open={leaveOpen} title={t('common.leave_title')} onclose={() => app.cancelLeave()}>
    <p class="text-sm text-fg-2">{t('common.leave_text')}</p>
    {#snippet footer()}
      <Button variant="ghost" onclick={() => app.cancelLeave()}>{t('common.stay')}</Button>
      <Button variant="primary" onclick={() => app.confirmLeave()}>{t('common.leave')}</Button>
    {/snippet}
  </Dialog>
{/if}
