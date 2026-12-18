<script lang="ts">
  import { Minus, Plus } from '@lucide/svelte'
  import Segmented from '../../lib/components/Segmented.svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app, ZOOM_STEPS } from '../../lib/stores/app.svelte'

  let language = $state(app.settings.language ?? '')
  let sidebar = $state<'expanded' | 'collapsed'>(app.sidebarCollapsed ? 'collapsed' : 'expanded')
  $effect(() => {
    sidebar = app.sidebarCollapsed ? 'collapsed' : 'expanded'
  })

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
  .step {
    transition: background-color var(--dur-fast) var(--ease-out);
  }
</style>
