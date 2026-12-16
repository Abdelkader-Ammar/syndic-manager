<script lang="ts">
  import { Check, FolderOpen, Info, Landmark } from '@lucide/svelte'
  import { onDestroy } from 'svelte'
  import Button from '../lib/components/Button.svelte'
  import Field from '../lib/components/Field.svelte'
  import Segmented from '../lib/components/Segmented.svelte'
  import { app } from '../lib/stores/app.svelte'
  import { contrastRatio, deriveAccent, normalizeHex } from '../lib/theme/accent'
  import { applyTheme, resolveMode } from '../lib/theme/theme'

  type Section = 'communaute' | 'apropos'
  let section = $state<Section>('communaute')

  const KEYS = ['community_name', 'address', 'city', 'phone', 'email', 'rib', 'accent_color', 'theme'] as const
  const pick = () => Object.fromEntries(KEYS.map((k) => [k, app.settings[k] ?? ''])) as Record<(typeof KEYS)[number], string>

  let draft = $state(pick())
  let saving = $state(false)
  let hexInput = $state(pick().accent_color)

  const dirty = $derived(KEYS.some((k) => draft[k] !== (app.settings[k] ?? '')))
  const hexValid = $derived(normalizeHex(hexInput) !== null)

  const PRESETS = [
    { hex: '#2F55D4', name: 'Encre' },
    { hex: '#E8772E', name: 'Orange' },
    { hex: '#1F7A55', name: 'Sapin' },
    { hex: '#0F6E7A', name: 'Pétrole' },
    { hex: '#9F2D3A', name: 'Bordeaux' },
    { hex: '#B7791F', name: 'Ocre' },
    { hex: '#475569', name: 'Ardoise' },
    { hex: '#6D3F8C', name: 'Prune' },
  ]

  // Live preview: the whole app follows the draft accent and theme until saved or cancelled.
  $effect(() => applyTheme({ accent_color: draft.accent_color, theme: draft.theme }))
  onDestroy(() => applyTheme(app.settings))

  const tokens = $derived(deriveAccent(draft.accent_color, resolveMode(draft.theme)))
  const ratio = $derived(contrastRatio(tokens.onAccent, tokens.accent))

  function setAccent(hex: string) {
    draft.accent_color = hex
    hexInput = hex
  }

  function onHexInput() {
    const n = normalizeHex(hexInput)
    if (n) draft.accent_color = n
  }

  function cancel() {
    draft = pick()
    hexInput = draft.accent_color
  }

  async function save() {
    saving = true
    try {
      await app.saveSettings({ ...draft, community_name: draft.community_name.trim() })
      draft = pick()
      app.toast('Paramètres enregistrés')
    } catch (e) {
      app.toast(String(e), 'error')
    } finally {
      saving = false
    }
  }
</script>

<div class="flex gap-8">
  <nav class="sticky top-0 flex w-48 shrink-0 flex-col gap-0.5 self-start" aria-label="Sections des paramètres">
    {#each [{ id: 'communaute', label: 'Communauté', icon: Landmark }, { id: 'apropos', label: 'À propos', icon: Info }] as s (s.id)}
      <button
        class="sub flex h-8 items-center gap-2.5 rounded-control px-2.5 text-left text-sm
          {section === s.id ? 'bg-raised font-medium text-fg' : 'text-fg-2 hover:bg-raised hover:text-fg'}"
        onclick={() => (section = s.id as Section)}
      >
        <s.icon size={16} strokeWidth={1.5} class="text-fg-3" />
        {s.label}
      </button>
    {/each}
  </nav>

  <div class="max-w-[760px] min-w-0 flex-1 pb-24">
    {#if section === 'communaute'}
      <section class="rounded-card border border-line bg-card shadow-sm">
        <header class="border-b border-line px-6 py-4">
          <h2 class="text-[15px] font-medium text-fg">Identité de la résidence</h2>
          <p class="mt-0.5 text-sm text-fg-2">Affichée dans l'application et sur chaque reçu</p>
        </header>
        <div class="grid grid-cols-2 gap-x-5 gap-y-4 px-6 py-5">
          <div class="col-span-2"><Field label="Nom de la résidence" bind:value={draft.community_name} placeholder="Résidence Les Oliviers" /></div>
          <Field label="Adresse" bind:value={draft.address} />
          <Field label="Ville" bind:value={draft.city} />
          <Field label="Téléphone" bind:value={draft.phone} type="tel" />
          <Field label="E-mail" bind:value={draft.email} type="email" />
          <div class="col-span-2">
            <Field label="RIB" bind:value={draft.rib} mono hint="Imprimé en bas des reçus pour les paiements par virement" />
          </div>
        </div>
      </section>

      <section class="mt-5 rounded-card border border-line bg-card shadow-sm">
        <header class="border-b border-line px-6 py-4">
          <h2 class="text-[15px] font-medium text-fg">Apparence</h2>
          <p class="mt-0.5 text-sm text-fg-2">La couleur d'accent marque l'action principale, la sélection et les reçus</p>
        </header>
        <div class="px-6 py-5">
          <div class="text-[13px] font-medium text-fg-2">Couleur d'accent</div>
          <div class="mt-2.5 flex flex-wrap items-center gap-2">
            {#each PRESETS as p (p.hex)}
              <button
                class="swatch grid size-8 place-items-center rounded-full"
                style="background:{p.hex}"
                title={p.name}
                aria-label={p.name}
                aria-pressed={draft.accent_color === p.hex}
                onclick={() => setAccent(p.hex)}
              >
                {#if draft.accent_color === p.hex}
                  <Check size={16} strokeWidth={2} color={deriveAccent(p.hex, 'light').onAccent} />
                {/if}
              </button>
            {/each}
            <div class="ml-2 flex items-center gap-2">
              <input
                type="color"
                class="size-8 cursor-pointer rounded-control border border-line-strong bg-card p-0.5"
                value={draft.accent_color}
                oninput={(e) => setAccent(e.currentTarget.value.toUpperCase())}
                aria-label="Choisir une couleur"
              />
              <input
                bind:value={hexInput}
                oninput={onHexInput}
                maxlength={7}
                aria-label="Code hexadécimal"
                aria-invalid={!hexValid}
                class="h-8 w-24 rounded-control border bg-card px-2.5 font-mono text-[13px] uppercase
                  {hexValid ? 'border-line-strong' : 'border-neg'}"
              />
            </div>
          </div>

          <div class="mt-5 flex items-center gap-6 rounded-control border border-line bg-bg px-4 py-3">
            <span class="inline-flex h-8 items-center rounded-control bg-accent px-3 text-[13px] font-medium text-on-accent">
              Enregistrer
            </span>
            <span class="text-sm font-medium text-accent-ink">Voir le journal</span>
            <span class="ml-auto font-mono text-xs tabular-nums text-fg-3">
              Contraste {ratio.toFixed(1).replace('.', ',')}:1
            </span>
          </div>

          <div class="mt-6 text-[13px] font-medium text-fg-2">Thème</div>
          <div class="mt-2.5">
            <Segmented
              label="Thème"
              bind:value={draft.theme}
              options={[
                { value: 'light', label: 'Clair' },
                { value: 'dark', label: 'Sombre' },
                { value: 'system', label: 'Système' },
              ]}
            />
          </div>
        </div>
      </section>
    {:else}
      <section class="rounded-card border border-line bg-card shadow-sm">
        <header class="border-b border-line px-6 py-4">
          <h2 class="text-[15px] font-medium text-fg">Syndic Manager</h2>
          <p class="mt-0.5 text-sm text-fg-2">Gestion des cotisations, reçus et bilan d'une résidence</p>
        </header>
        <dl class="grid grid-cols-[160px_1fr] gap-y-3 px-6 py-5 text-sm">
          <dt class="text-fg-2">Version</dt>
          <dd class="font-mono tabular-nums text-fg">{app.info?.version}</dd>
          <dt class="text-fg-2">Données</dt>
          <dd class="flex items-center gap-2 font-mono text-[13px] break-all text-fg">
            <FolderOpen size={16} strokeWidth={1.5} class="shrink-0 text-fg-3" />{app.info?.data_dir}
          </dd>
          <dt class="text-fg-2">Licence</dt>
          <dd class="text-fg">MIT</dd>
        </dl>
        <p class="border-t border-line px-6 py-4 text-[13px] text-fg-3">
          Toutes les données restent sur cet ordinateur, dans un seul fichier
        </p>
      </section>
    {/if}
  </div>
</div>

{#if section === 'communaute' && dirty}
  <div class="savebar fixed right-8 bottom-6 left-[calc(248px+32px)] z-30 flex justify-center">
    <div class="flex items-center gap-4 rounded-card border border-line bg-card py-2 pr-2 pl-4 shadow-float">
      <span class="text-sm text-fg-2">Modifications non enregistrées</span>
      <Button variant="ghost" onclick={cancel}>Annuler</Button>
      <Button variant="primary" onclick={save} disabled={saving || !hexValid}>Enregistrer</Button>
    </div>
  </div>
{/if}

<style>
  .sub {
    transition: background-color var(--dur-fast) var(--ease-out), color var(--dur-fast) var(--ease-out);
  }
  .swatch {
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
    transition: box-shadow var(--dur-fast) var(--ease-out);
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 4px var(--line-strong);
  }
  .savebar {
    animation: rise var(--dur-enter) var(--ease-out);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
