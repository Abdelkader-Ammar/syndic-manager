<script lang="ts">
  import { Building2, CalendarRange, Database, FileText, Info, Landmark, Monitor, ReceiptText, Tags } from '@lucide/svelte'
  import type { Component } from 'svelte'
  import { fly } from 'svelte/transition'
  import { i18n, t, type Key } from '../lib/i18n/index.svelte'
  import { dur, ease } from '../lib/motion'
  import { app, type SettingsSection } from '../lib/stores/app.svelte'
  import APropos from './settings/APropos.svelte'
  import Affichage from './settings/Affichage.svelte'
  import Categories from './settings/Categories.svelte'
  import Communaute from './settings/Communaute.svelte'
  import Documents from './settings/Documents.svelte'
  import Donnees from './settings/Donnees.svelte'
  import Exercices from './settings/Exercices.svelte'
  import Logements from './settings/Logements.svelte'
  import TypesDepenses from './settings/TypesDepenses.svelte'

  const SECTIONS: { id: SettingsSection; label: Key; icon: typeof Tags; component: Component<any> }[] = [
    { id: 'communaute', label: 'settings.residence', icon: Landmark, component: Communaute },
    { id: 'categories', label: 'settings.categories', icon: Tags, component: Categories },
    { id: 'logements', label: 'settings.units', icon: Building2, component: Logements },
    { id: 'depenses', label: 'nav.expenses', icon: ReceiptText, component: TypesDepenses },
    { id: 'exercices', label: 'settings.years', icon: CalendarRange, component: Exercices },
    { id: 'documents', label: 'settings.documents', icon: FileText, component: Documents },
    { id: 'affichage', label: 'settings.display', icon: Monitor, component: Affichage },
    { id: 'donnees', label: 'settings.data', icon: Database, component: Donnees },
    { id: 'apropos', label: 'settings.about', icon: Info, component: APropos },
  ]

  const Current = $derived(SECTIONS.find((s) => s.id === app.settingsSection)!.component)

  // One highlight that slides to the open section. `navWidth`: the list turns into a row in a narrow window.
  let nav = $state<HTMLElement>()
  let navWidth = $state(0)
  let mark = $state<{ x: number; y: number; width: number } | null>(null)
  $effect(() => {
    void [navWidth, i18n.locale]
    const open = nav?.querySelector<HTMLElement>(`[data-section="${app.settingsSection}"]`)
    if (open) mark = { x: open.offsetLeft, y: open.offsetTop, width: open.offsetWidth }
  })
</script>

<div class="flex flex-col gap-6 @4xl:flex-row @4xl:gap-8">
  <nav
    bind:this={nav}
    bind:clientWidth={navWidth}
    class="relative flex shrink-0 gap-0.5 overflow-x-auto @4xl:sticky @4xl:top-0 @4xl:w-56 @4xl:flex-col @4xl:self-start @4xl:overflow-visible"
    aria-label={t('settings.sections')}
  >
    {#if mark}
      <span
        class="mark absolute top-0 left-0 h-8 rounded-control bg-raised"
        style="width:{mark.width}px;transform:translate({mark.x}px,{mark.y}px)"
        aria-hidden="true"
      ></span>
    {/if}
    {#each SECTIONS as s (s.id)}
      <button
        class="sub relative flex h-8 shrink-0 items-center gap-2.5 rounded-control px-2.5 text-left text-sm whitespace-nowrap
          {app.settingsSection === s.id ? 'font-medium text-fg' : 'text-fg-2 hover:bg-raised hover:text-fg'}"
        data-section={s.id}
        aria-current={app.settingsSection === s.id ? 'page' : undefined}
        onclick={() => app.openSection(s.id)}
      >
        <s.icon size={16} strokeWidth={1.5} class="text-fg-3" />
        {t(s.label)}
      </button>
    {/each}
  </nav>

  <div class="min-w-0 flex-1">
    {#key app.settingsSection}
      <div in:fly={{ y: 8, duration: dur(300), easing: ease }}><Current /></div>
    {/key}
  </div>
</div>

<style>
  .mark {
    transition: transform var(--dur-menu) var(--ease-out);
  }
  .sub {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
</style>
