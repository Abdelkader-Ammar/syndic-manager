<script lang="ts">
  import { CalendarRange, Building2, Info, Landmark, Tags } from '@lucide/svelte'
  import APropos from './settings/APropos.svelte'
  import Categories from './settings/Categories.svelte'
  import Communaute from './settings/Communaute.svelte'
  import Exercices from './settings/Exercices.svelte'
  import Logements from './settings/Logements.svelte'
  import { app } from '../lib/stores/app.svelte'

  const SECTIONS = [
    { id: 'communaute', label: 'Communauté', icon: Landmark, component: Communaute },
    { id: 'categories', label: 'Catégories et cotisations', icon: Tags, component: Categories },
    { id: 'logements', label: 'Logements', icon: Building2, component: Logements },
    { id: 'exercices', label: 'Exercices', icon: CalendarRange, component: Exercices },
    { id: 'apropos', label: 'À propos', icon: Info, component: APropos },
  ] as const

  const Current = $derived(SECTIONS.find((s) => s.id === app.settingsSection)!.component)
</script>

<div class="flex gap-8">
  <nav class="sticky top-0 flex w-56 shrink-0 flex-col gap-0.5 self-start" aria-label="Sections des paramètres">
    {#each SECTIONS as s (s.id)}
      <button
        class="sub flex h-8 items-center gap-2.5 rounded-control px-2.5 text-left text-sm
          {app.settingsSection === s.id ? 'bg-raised font-medium text-fg' : 'text-fg-2 hover:bg-raised hover:text-fg'}"
        aria-current={app.settingsSection === s.id ? 'page' : undefined}
        onclick={() => (app.settingsSection = s.id)}
      >
        <s.icon size={16} strokeWidth={1.5} class="text-fg-3" />
        {s.label}
      </button>
    {/each}
  </nav>

  <div class="min-w-0 flex-1">
    {#key app.settingsSection}<Current />{/key}
  </div>
</div>

<style>
  .sub {
    transition: background-color var(--dur-fast) var(--ease-out), color var(--dur-fast) var(--ease-out);
  }
</style>
