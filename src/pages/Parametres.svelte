<script lang="ts">
  import { Building2, CalendarRange, Database, FileText, Info, Landmark, Monitor, Tags } from '@lucide/svelte'
  import type { Component } from 'svelte'
  import { t, type Key } from '../lib/i18n/index.svelte'
  import { app, type SettingsSection } from '../lib/stores/app.svelte'
  import APropos from './settings/APropos.svelte'
  import Affichage from './settings/Affichage.svelte'
  import Categories from './settings/Categories.svelte'
  import Communaute from './settings/Communaute.svelte'
  import Documents from './settings/Documents.svelte'
  import Donnees from './settings/Donnees.svelte'
  import Exercices from './settings/Exercices.svelte'
  import Logements from './settings/Logements.svelte'

  const SECTIONS: { id: SettingsSection; label: Key; icon: typeof Tags; component: Component<any> }[] = [
    { id: 'communaute', label: 'settings.residence', icon: Landmark, component: Communaute },
    { id: 'categories', label: 'settings.categories', icon: Tags, component: Categories },
    { id: 'logements', label: 'settings.units', icon: Building2, component: Logements },
    { id: 'exercices', label: 'settings.years', icon: CalendarRange, component: Exercices },
    { id: 'documents', label: 'settings.documents', icon: FileText, component: Documents },
    { id: 'affichage', label: 'settings.display', icon: Monitor, component: Affichage },
    { id: 'donnees', label: 'settings.data', icon: Database, component: Donnees },
    { id: 'apropos', label: 'settings.about', icon: Info, component: APropos },
  ]

  const Current = $derived(SECTIONS.find((s) => s.id === app.settingsSection)!.component)
</script>

<div class="flex flex-col gap-6 @4xl:flex-row @4xl:gap-8">
  <nav
    class="flex shrink-0 gap-0.5 overflow-x-auto @4xl:sticky @4xl:top-0 @4xl:w-56 @4xl:flex-col @4xl:self-start @4xl:overflow-visible"
    aria-label={t('settings.sections')}
  >
    {#each SECTIONS as s (s.id)}
      <button
        class="sub flex h-8 shrink-0 items-center gap-2.5 rounded-control px-2.5 text-left text-sm whitespace-nowrap
          {app.settingsSection === s.id ? 'bg-raised font-medium text-fg' : 'text-fg-2 hover:bg-raised hover:text-fg'}"
        aria-current={app.settingsSection === s.id ? 'page' : undefined}
        onclick={() => app.openSection(s.id)}
      >
        <s.icon size={16} strokeWidth={1.5} class="text-fg-3" />
        {t(s.label)}
      </button>
    {/each}
  </nav>

  <div class="min-w-0 flex-1">
    {#key app.settingsSection}<Current />{/key}
  </div>
</div>

<style>
  .sub {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
</style>
