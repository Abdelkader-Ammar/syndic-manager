<script lang="ts">
  import { ArrowLeft, ArrowRight, Building2, Check, DatabaseBackup } from '@lucide/svelte'
  import { onDestroy } from 'svelte'
  import { fly } from 'svelte/transition'
  import { api, type Category, type ImportSummary } from '../lib/api'
  import Button from '../lib/components/Button.svelte'
  import Field from '../lib/components/Field.svelte'
  import LogoPicker from '../lib/components/LogoPicker.svelte'
  import PastePanel from '../lib/components/PastePanel.svelte'
  import { dur, ease } from '../lib/motion'
  import { app } from '../lib/stores/app.svelte'
  import { normalizeHex } from '../lib/theme/accent'
  import { applyTheme } from '../lib/theme/theme'
  import Categories from './settings/Categories.svelte'

  const STEPS = ['Bienvenue', 'Identité', 'Catégories et cotisations', 'Logements', 'Terminé'] as const
  let step = $state(0)

  // identity draft
  let name = $state(app.settings.community_name ?? '')
  let city = $state(app.settings.city ?? '')
  let accent = $state(app.settings.accent_color || '#2F55D4')
  const ACCENTS = ['#2F55D4', '#E8772E', '#1F7A55', '#0F6E7A', '#9F2D3A', '#B7791F', '#475569', '#6D3F8C']
  $effect(() => applyTheme({ accent_color: accent, theme: app.settings.theme }))
  // Leaving the wizard (including "Configurer plus tard") must show the saved accent, not the draft.
  onDestroy(() => applyTheme(app.settings))

  let categories = $state<Category[]>([])
  let unitCount = $state(0)
  let lastImport = $state<ImportSummary | null>(null)

  async function refreshUnits() {
    unitCount = (await api.listUnits()).length
  }

  async function next() {
    if (step === 1) await app.saveSettings({ community_name: name.trim(), city: city.trim(), accent_color: normalizeHex(accent) ?? '#2F55D4' })
    if (step === 3) await refreshUnits()
    step = Math.min(step + 1, STEPS.length - 1)
  }

  async function finish() {
    await app.completeSetup()
    app.page = 'apercu'
  }

  const canContinue = $derived(step !== 1 || name.trim().length > 0)
</script>

<div class="flex h-full">
  <aside class="flex w-[280px] shrink-0 flex-col border-r border-line bg-sidebar px-6 py-8">
    <div class="text-sm font-medium text-fg">Syndic Manager</div>
    <div class="text-xs text-fg-3">Configuration de la résidence</div>
    <ol class="mt-10 flex flex-col gap-1">
      {#each STEPS as label, i (label)}
        <li class="flex h-9 items-center gap-3 text-sm {i === step ? 'font-medium text-fg' : i < step ? 'text-fg-2' : 'text-fg-3'}">
          <span
            class="dot grid size-6 shrink-0 place-items-center rounded-full font-mono text-xs
              {i < step ? 'bg-accent text-on-accent' : i === step ? 'border border-accent text-accent-ink' : 'border border-line-strong'}"
          >
            {#if i < step}<Check size={14} strokeWidth={2} />{:else}{i + 1}{/if}
          </span>
          {label}
        </li>
      {/each}
    </ol>
    <button class="later mt-auto self-start text-sm text-fg-3 hover:text-fg" onclick={finish}>Configurer plus tard</button>
  </aside>

  <div class="flex min-w-0 flex-1 flex-col">
    <main class="min-h-0 flex-1 overflow-y-auto">
      {#key step}
        <div class="mx-auto max-w-[880px] px-10 py-12" in:fly={{ y: 8, duration: dur(300), easing: ease }}>
          {#if step === 0}
            <h1 class="text-[28px] leading-tight font-medium text-fg">Configurons votre résidence</h1>
            <p class="mt-2 max-w-xl text-[15px] text-fg-2">
              Quelques minutes suffisent : l'identité imprimée sur les reçus, les cotisations annuelles et la liste des logements
            </p>
            <div class="mt-10 grid grid-cols-2 gap-4">
              <button class="choice flex flex-col items-start rounded-card border border-line bg-card p-6 text-left shadow-sm hover:border-line-strong" onclick={next}>
                <Building2 size={20} strokeWidth={1.5} class="text-accent-ink" />
                <div class="mt-4 text-[15px] font-medium text-fg">Créer une résidence</div>
                <p class="mt-1 text-sm text-fg-2">Saisir les catégories, les cotisations et les logements, ou les coller depuis Excel</p>
              </button>
              <div class="rounded-card border border-dashed border-line-strong p-6 opacity-70" aria-disabled="true">
                <DatabaseBackup size={20} strokeWidth={1.5} class="text-fg-3" />
                <div class="mt-4 text-[15px] font-medium text-fg">Importer une base existante</div>
                <p class="mt-1 text-sm text-fg-2">Reprend les logements, les paiements et les numéros de reçus de l'ancienne application</p>
                <p class="mt-3 text-xs text-fg-3">Disponible dans la prochaine version</p>
              </div>
            </div>
          {:else if step === 1}
            <h1 class="text-[28px] leading-tight font-medium text-fg">Identité de la résidence</h1>
            <p class="mt-2 text-[15px] text-fg-2">Affichée dans l'application et en tête de chaque reçu</p>
            <div class="mt-8 flex flex-col gap-5 rounded-card border border-line bg-card p-6 shadow-sm">
              <LogoPicker />
              <div class="grid grid-cols-2 gap-5">
                <Field label="Nom de la résidence" bind:value={name} placeholder="Résidence Les Oliviers" autofocus />
                <Field label="Ville" bind:value={city} placeholder="Sfax" />
              </div>
              <div>
                <div class="text-[13px] font-medium text-fg-2">Couleur d'accent</div>
                <div class="mt-2.5 flex gap-2">
                  {#each ACCENTS as hex (hex)}
                    <button
                      class="swatch grid size-8 place-items-center rounded-full"
                      style="background:{hex}"
                      aria-label="Couleur {hex}"
                      aria-pressed={accent === hex}
                      onclick={() => (accent = hex)}
                    ></button>
                  {/each}
                </div>
                <p class="mt-2 text-xs text-fg-3">Une couleur exacte peut être choisie plus tard dans Paramètres</p>
              </div>
            </div>
          {:else if step === 2}
            <h1 class="text-[28px] leading-tight font-medium text-fg">Catégories et cotisations</h1>
            <p class="mt-2 text-[15px] text-fg-2">
              Un type de logement par catégorie, avec sa cotisation annuelle pour <span class="font-mono">{app.year}</span>. Les catégories
              présentes dans votre fichier Excel seront aussi créées à l'étape suivante
            </p>
            <div class="mt-8"><Categories onchange={(l) => (categories = l)} /></div>
          {:else if step === 3}
            <h1 class="text-[28px] leading-tight font-medium text-fg">Logements et propriétaires</h1>
            <p class="mt-2 text-[15px] text-fg-2">
              Copiez trois colonnes depuis Excel : logement, propriétaire, catégorie. Vous pourrez tout modifier ensuite dans Paramètres
            </p>
            <div class="mt-8 rounded-card border border-line bg-card p-6 shadow-sm">
              <PastePanel
                onimported={(s) => {
                  lastImport = s
                  refreshUnits()
                }}
              />
            </div>
            {#if lastImport}
              <p class="mt-4 text-sm text-fg-2">
                <Check size={16} strokeWidth={1.5} class="mr-1 inline text-pos" />
                {lastImport.unitsCreated} logements créés, {lastImport.ownersCreated} propriétaires ajoutés
              </p>
            {/if}
          {:else}
            <h1 class="text-[28px] leading-tight font-medium text-fg">La résidence est prête</h1>
            <p class="mt-2 text-[15px] text-fg-2">Tout reste modifiable dans Paramètres</p>
            <dl class="mt-8 grid max-w-md grid-cols-[1fr_auto] gap-y-3 rounded-card border border-line bg-card px-6 py-5 text-sm shadow-sm">
              <dt class="text-fg-2">Résidence</dt><dd class="text-fg">{app.settings.community_name}</dd>
              <dt class="text-fg-2">Catégories</dt><dd class="font-mono text-fg tabular-nums">{categories.length}</dd>
              <dt class="text-fg-2">Logements</dt><dd class="font-mono text-fg tabular-nums">{unitCount}</dd>
              <dt class="text-fg-2">Exercice</dt><dd class="font-mono text-fg tabular-nums">{app.year}</dd>
            </dl>
          {/if}
        </div>
      {/key}
    </main>

    {#if step > 0}
      <footer class="flex h-16 shrink-0 items-center justify-between border-t border-line px-10">
        <Button variant="ghost" onclick={() => (step -= 1)}><ArrowLeft size={16} strokeWidth={1.5} />Retour</Button>
        {#if step < STEPS.length - 1}
          <Button variant="primary" onclick={next} disabled={!canContinue}>Continuer<ArrowRight size={16} strokeWidth={1.5} /></Button>
        {:else}
          <Button variant="primary" onclick={finish}>Ouvrir l'aperçu<ArrowRight size={16} strokeWidth={1.5} /></Button>
        {/if}
      </footer>
    {/if}
  </div>
</div>

<style>
  .choice,
  .later,
  .dot {
    transition:
      border-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out);
  }
  .swatch {
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
    transition: box-shadow var(--dur-fast) var(--ease-out);
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px var(--line-strong);
  }
</style>
