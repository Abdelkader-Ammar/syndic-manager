<script lang="ts">
  import { onMount } from 'svelte'
  import { fly } from 'svelte/transition'
  import Sidebar from './lib/components/Sidebar.svelte'
  import Toasts from './lib/components/Toasts.svelte'
  import TopBar from './lib/components/TopBar.svelte'
  import { dur, ease } from './lib/motion'
  import { app, type Page } from './lib/stores/app.svelte'
  import Apercu from './pages/Apercu.svelte'
  import Depenses from './pages/Depenses.svelte'
  import Parametres from './pages/Parametres.svelte'
  import Recettes from './pages/Recettes.svelte'
  import Setup from './pages/Setup.svelte'

  const TITLES: Record<Page, string> = {
    apercu: 'Aperçu',
    recettes: 'Recettes',
    depenses: 'Dépenses',
    parametres: 'Paramètres',
  }
  const PAGES = { apercu: Apercu, recettes: Recettes, depenses: Depenses, parametres: Parametres }
  const Current = $derived(PAGES[app.page])

  onMount(() => app.init())
</script>

{#if app.fatal}
  <div class="grid h-full place-items-center p-8">
    <div class="max-w-md rounded-card border border-line bg-card p-6 shadow-sm">
      <h1 class="text-[15px] font-medium text-fg">Impossible d'ouvrir les données</h1>
      <p class="mt-2 font-mono text-[13px] break-all text-fg-2">{app.fatal}</p>
    </div>
  </div>
{:else if app.ready && !app.setupDone}
  <Setup />
  <Toasts />
{:else if app.ready}
  <div class="flex h-full">
    <Sidebar />
    <div class="flex min-w-0 flex-1 flex-col">
      <TopBar title={TITLES[app.page]} />
      <main class="min-h-0 flex-1 overflow-y-auto">
        {#key app.page}
          <div class="mx-auto max-w-[1440px] px-8 py-7" in:fly={{ y: 8, duration: dur(300), easing: ease }}>
            <Current />
          </div>
        {/key}
      </main>
    </div>
  </div>
  <Toasts />
{/if}
