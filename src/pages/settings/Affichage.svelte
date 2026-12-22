<script lang="ts">
  import { Check, Minus, Plus } from '@lucide/svelte'
  import { onDestroy } from 'svelte'
  import { errorText } from '../../lib/api'
  import Segmented from '../../lib/components/Segmented.svelte'
  import { t, type Key } from '../../lib/i18n/index.svelte'
  import { app, ZOOM_STEPS } from '../../lib/stores/app.svelte'
  import { deriveAccent, normalizeHex } from '../../lib/theme/accent'
  import { applyTheme } from '../../lib/theme/theme'

  let language = $state(app.settings.language ?? '')
  let sidebar = $state<'expanded' | 'collapsed'>(app.sidebarCollapsed ? 'collapsed' : 'expanded')
  $effect(() => {
    sidebar = app.sidebarCollapsed ? 'collapsed' : 'expanded'
  })

  let theme = $state(app.settings.theme ?? 'system')
  let hexInput = $state('')
  // Follows the saved colour, which another PC can also change.
  $effect(() => {
    hexInput = app.settings.accent_color ?? ''
  })
  const accent = $derived(app.settings.accent_color ?? '')
  const hexValid = $derived(normalizeHex(hexInput) !== null)

  const PRESETS: { hex: string; name: Key }[] = [
    { hex: '#2F55D4', name: 'color.ink' },
    { hex: '#E8772E', name: 'color.orange' },
    { hex: '#1F7A55', name: 'color.fir' },
    { hex: '#0F6E7A', name: 'color.petrol' },
    { hex: '#9F2D3A', name: 'color.burgundy' },
    { hex: '#B7791F', name: 'color.ochre' },
    { hex: '#475569', name: 'color.slate' },
    { hex: '#6D3F8C', name: 'color.plum' },
  ]

  async function save(patch: { accent_color?: string; theme?: string }) {
    try {
      await app.saveSettings(patch)
    } catch (e) {
      app.toast(errorText(e), 'error')
      reset()
    }
  }
  function reset() {
    applyTheme(app.settings)
    theme = app.settings.theme ?? 'system'
    hexInput = accent
  }

  // While a colour is being chosen, the app shows it; it is saved once chosen.
  function preview(hex: string) {
    hexInput = hex.toUpperCase()
    applyTheme({ ...app.settings, accent_color: hexInput })
  }
  onDestroy(() => applyTheme(app.settings))

  function saveHex() {
    const hex = normalizeHex(hexInput)
    if (hex) save({ accent_color: hex })
    else hexInput = accent
  }

  const pct = (z: number) => `${Math.round(z * 100)} %`
  const atMin = $derived(app.zoom <= ZOOM_STEPS[0])
  const atMax = $derived(app.zoom >= ZOOM_STEPS.at(-1)!)
</script>

<section class="max-w-[760px] rounded-card border border-line bg-card shadow-sm">
  <header class="border-b border-line px-6 py-4">
    <h2 class="text-[15px] font-medium text-fg">{t('settings.display')}</h2>
  </header>
  <dl class="divide-y divide-line">
    <div class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
      <dt class="text-sm text-fg">{t('display.theme')}</dt>
      <dd>
        <Segmented
          label={t('display.theme')}
          bind:value={theme}
          onchange={(v) => save({ theme: v })}
          options={[
            { value: 'light', label: t('display.theme_light') },
            { value: 'dark', label: t('display.theme_dark') },
            { value: 'system', label: t('display.theme_system') },
          ]}
        />
      </dd>
    </div>

    <div class="px-6 py-4">
      <dt>
        <div class="text-sm text-fg">{t('display.accent')}</div>
        <div class="text-xs text-fg-3">{t('display.accent_hint')}</div>
      </dt>
      <dd class="mt-3 flex flex-wrap items-center gap-2">
        {#each PRESETS as p (p.hex)}
          <button
            class="swatch grid size-8 place-items-center rounded-full"
            style="background:{p.hex}"
            title={t(p.name)}
            aria-label={t(p.name)}
            aria-pressed={accent === p.hex}
            onclick={() => save({ accent_color: p.hex })}
          >
            {#if accent === p.hex}
              <Check size={16} strokeWidth={2} color={deriveAccent(p.hex, 'light').onAccent} />
            {/if}
          </button>
        {/each}
        <div class="ml-2 flex items-center gap-2">
          <input
            type="color"
            class="size-8 cursor-pointer rounded-control border border-line-strong bg-card p-0.5"
            value={accent}
            oninput={(e) => preview(e.currentTarget.value)}
            onchange={saveHex}
            aria-label={t('display.pick_color')}
          />
          <input
            bind:value={hexInput}
            onchange={saveHex}
            maxlength={7}
            aria-label={t('display.hex')}
            aria-invalid={!hexValid}
            class="h-8 w-24 rounded-control border bg-card px-2.5 font-mono text-[13px] uppercase {hexValid
              ? 'border-line-strong'
              : 'border-neg'}"
          />
        </div>
      </dd>
    </div>

    <div class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
      <dt class="text-sm text-fg">{t('display.language')}</dt>
      <dd>
        <Segmented
          label={t('display.language')}
          bind:value={language}
          onchange={(v) => app.setLanguage(v)}
          options={[
            { value: 'fr', label: t('lang.fr') },
            { value: 'en', label: t('lang.en') },
            { value: '', label: t('display.language_system') },
          ]}
        />
      </dd>
    </div>

    <div class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
      <dt>
        <div class="text-sm text-fg">{t('display.zoom')}</div>
        <div class="text-xs text-fg-3">{t('display.zoom_hint')}</div>
      </dt>
      <dd class="flex items-center gap-1">
        <button
          class="step grid size-9 place-items-center rounded-control border border-line-strong bg-card text-fg-2 hover:bg-raised disabled:opacity-40"
          aria-label={t('display.zoom_out')}
          disabled={atMin}
          onclick={() => app.zoomStep(-1)}
        >
          <Minus size={16} strokeWidth={1.5} />
        </button>
        <button
          class="step h-9 min-w-20 rounded-control px-2 text-sm tabular-nums text-fg hover:bg-raised"
          onclick={() => app.setZoom(1)}
          title="Ctrl 0"
        >
          {pct(app.zoom)}
        </button>
        <button
          class="step grid size-9 place-items-center rounded-control border border-line-strong bg-card text-fg-2 hover:bg-raised disabled:opacity-40"
          aria-label={t('display.zoom_in')}
          disabled={atMax}
          onclick={() => app.zoomStep(1)}
        >
          <Plus size={16} strokeWidth={1.5} />
        </button>
      </dd>
    </div>

    <div class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
      <dt>
        <div class="text-sm text-fg">{t('display.sidebar')}</div>
        <div class="text-xs text-fg-3">{t('display.sidebar_hint')}</div>
      </dt>
      <dd>
        <Segmented
          label={t('display.sidebar')}
          bind:value={sidebar}
          onchange={(v) => app.toggleSidebar(v === 'collapsed')}
          options={[
            { value: 'expanded', label: t('display.sidebar_expanded') },
            { value: 'collapsed', label: t('display.sidebar_collapsed') },
          ]}
        />
      </dd>
    </div>
  </dl>
</section>

<style>
  .swatch {
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 4px var(--line-strong);
  }
  .step {
    transition: background-color var(--dur-fast) var(--ease-out);
  }
</style>
