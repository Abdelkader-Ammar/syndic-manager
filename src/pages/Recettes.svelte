<script lang="ts">
  import { Building2, Search } from '@lucide/svelte'
  import EmptyState from '../lib/components/EmptyState.svelte'
  import Segmented from '../lib/components/Segmented.svelte'

  let view = $state<'plan' | 'proprietaires' | 'journal'>('plan')
</script>

<div class="mb-4 flex items-center justify-between gap-4">
  <Segmented
    label="Affichage"
    bind:value={view}
    options={[
      { value: 'plan', label: 'Plan' },
      { value: 'proprietaires', label: 'Propriétaires' },
      { value: 'journal', label: 'Journal' },
    ]}
  />
  <label class="relative block w-72">
    <span class="sr-only">Rechercher</span>
    <Search size={16} strokeWidth={1.5} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-fg-3" />
    <input
      disabled
      placeholder="Logement, propriétaire, n° de reçu"
      class="h-9 w-full rounded-control border border-line-strong bg-card pr-3 pl-9 text-sm placeholder:text-fg-3 disabled:opacity-60"
    />
  </label>
</div>

<div class="rounded-card border border-line bg-card shadow-sm">
  <EmptyState
    icon={Building2}
    title="Aucun logement pour l'instant"
    text="Les logements apparaîtront ici, regroupés par catégorie et par bloc, avec leur statut de paiement pour l'exercice"
  />
</div>
