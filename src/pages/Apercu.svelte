<script lang="ts">
  import { ArrowRight, Check } from '@lucide/svelte'
  import { api, type Category } from '../lib/api'
  import StatCard from '../lib/components/StatCard.svelte'
  import { app, type SettingsSection } from '../lib/stores/app.svelte'

  let categories = $state<Category[]>([])
  let unitCount = $state(0)

  $effect(() => {
    const year = app.year
    Promise.all([api.listCategories(year), api.listUnits()]).then(([c, u]) => {
      categories = c
      unitCount = u.length
    })
  })

  const steps = $derived<{ label: string; text: string; done: boolean; section: SettingsSection | null }[]>([
    {
      label: 'Renseigner la résidence',
      text: 'Nom, adresse, RIB, logo et couleur utilisés sur les reçus',
      done: !!app.settings.community_name?.trim(),
      section: 'communaute',
    },
    {
      label: `Fixer les cotisations ${app.year}`,
      text: 'Montant annuel par catégorie de logement',
      done: categories.length > 0 && categories.every((c) => c.fee !== null),
      section: 'categories',
    },
    {
      label: 'Ajouter les logements et les propriétaires',
      text: unitCount ? `${unitCount} logements enregistrés` : 'Saisie directe ou collage depuis Excel',
      done: unitCount > 0,
      section: 'logements',
    },
    {
      label: 'Ou importer une base existante',
      text: "Reprend les paiements et les numéros de reçus de l'ancienne application",
      done: false,
      section: null,
    },
  ])
</script>

<div class="grid grid-cols-4 gap-4">
  <StatCard label="Encaissé" value="—" meta={`Exercice ${app.year}`} />
  <StatCard label="Reste à encaisser" value="—" meta={unitCount ? `${unitCount} logements` : 'Aucun logement'} />
  <StatCard label="Solde" value="—" meta="Report inclus" />
  <StatCard label="Arriérés" value="—" meta="Exercices précédents" />
</div>

<section class="mt-6 rounded-card border border-line bg-card shadow-sm">
  <header class="border-b border-line px-5 py-4">
    <h2 class="text-[15px] font-medium text-fg">Pour commencer</h2>
    <p class="mt-0.5 text-sm text-fg-2">Les encaissements s'afficheront ici avec la saisie des paiements, dans la prochaine version</p>
  </header>
  <ol>
    {#each steps as s, i (s.label)}
      <li class="flex items-center gap-4 border-b border-line px-5 py-3.5 last:border-b-0">
        <span
          class="grid size-6 shrink-0 place-items-center rounded-full font-mono text-xs tabular-nums
            {s.done ? 'bg-accent text-on-accent' : 'border border-line-strong text-fg-3'}"
        >
          {#if s.done}<Check size={14} strokeWidth={2} />{:else}{i + 1}{/if}
        </span>
        <div class="min-w-0 flex-1">
          <div class="text-sm {s.done ? 'text-fg-2' : 'text-fg'}">{s.label}</div>
          <div class="text-[13px] text-fg-3">{s.text}</div>
        </div>
        {#if s.section}
          <button class="link flex items-center gap-1 text-sm font-medium text-accent-ink" onclick={() => app.openSettings(s.section!)}>
            {s.done ? 'Modifier' : 'Ouvrir'} <ArrowRight size={16} strokeWidth={1.5} />
          </button>
        {:else}
          <span class="text-xs text-fg-3">Prochaine version</span>
        {/if}
      </li>
    {/each}
  </ol>
</section>

<style>
  .link:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
</style>
