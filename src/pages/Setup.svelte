<script lang="ts">
  import { ArrowLeft, ArrowRight, Building2, Check, DatabaseBackup, Share2 } from '@lucide/svelte'
  import { onDestroy, onMount } from 'svelte'
  import { fly } from 'svelte/transition'
  import { api, errorText, type Category, type ImportResult, type ImportSummary } from '../lib/api'
  import Button from '../lib/components/Button.svelte'
  import Field from '../lib/components/Field.svelte'
  import JoinForm from '../lib/components/JoinForm.svelte'
  import LegacyImport from '../lib/components/LegacyImport.svelte'
  import LogoPicker from '../lib/components/LogoPicker.svelte'
  import PastePanel from '../lib/components/PastePanel.svelte'
  import Segmented from '../lib/components/Segmented.svelte'
  import { i18n, t, type Key } from '../lib/i18n/index.svelte'
  import { dur, ease } from '../lib/motion'
  import { app } from '../lib/stores/app.svelte'
  import { normalizeHex } from '../lib/theme/accent'
  import { applyTheme } from '../lib/theme/theme'
  import Categories from './settings/Categories.svelte'

  type Step = 'start' | 'join' | 'import' | 'identity' | 'categories' | 'units' | 'done'
  const LABELS: Record<Step, Key> = {
    start: 'setup.step_start',
    join: 'setup.step_join',
    import: 'setup.step_import',
    identity: 'setup.step_identity',
    categories: 'setup.step_categories',
    units: 'setup.step_units',
    done: 'setup.step_done',
  }
  let mode = $state<'create' | 'import' | 'join'>('create')
  const steps = $derived<Step[]>(
    mode === 'join'
      ? ['start', 'join']
      : mode === 'import'
        ? ['start', 'import', 'identity', 'done']
        : ['start', 'identity', 'categories', 'units', 'done'],
  )
  let index = $state(0)
  const step = $derived(steps[index])

  onMount(() => (app.wizardActive = true))
  // Leaving the wizard must show the saved accent, not the draft.
  onDestroy(() => {
    app.wizardActive = false
    applyTheme(app.settings)
  })

  // identity draft
  let name = $state(app.settings.community_name ?? '')
  let city = $state(app.settings.city ?? '')
  let rib = $state(app.settings.rib ?? '')
  let accent = $state(app.settings.accent_color || '#2F55D4')
  let language = $state(app.settings.language || i18n.locale)
  const ACCENTS = ['#2F55D4', '#E8772E', '#1F7A55', '#0F6E7A', '#9F2D3A', '#B7791F', '#475569', '#6D3F8C']
  $effect(() => applyTheme({ accent_color: accent, theme: app.settings.theme }))

  let categories = $state<Category[]>([])
  let unitCount = $state(0)
  let lastPaste = $state<ImportSummary | null>(null)
  let saving = $state(false)
  let error = $state<string | null>(null)

  async function refreshUnits() {
    unitCount = (await api.listUnits()).length
  }

  function begin(m: typeof mode) {
    mode = m
    index = 1
  }

  async function imported(r: ImportResult) {
    // The import fills name, city and prefix from the old database: reload them into the form.
    const s = await api.getSettings()
    name = s.community_name ?? ''
    city = s.city ?? ''
    unitCount = r.units
    await app.refreshYears()
    app.toast(t('import.done', { units: r.units, payments: r.payments }))
    index += 1
  }

  async function next() {
    error = null
    saving = true
    try {
      if (step === 'identity') {
        await app.saveSettings({
          community_name: name.trim(),
          city: city.trim(),
          rib: rib.trim(),
          accent_color: normalizeHex(accent) ?? '#2F55D4',
        })
      }
      if (step === 'units' || step === 'identity') await refreshUnits()
      index = Math.min(index + 1, steps.length - 1)
    } catch (e) {
      error = errorText(e)
    } finally {
      saving = false
    }
  }

  async function finish() {
    saving = true
    try {
      await app.completeSetup()
      await app.changed()
      app.page = 'apercu'
      app.wizardActive = false
    } finally {
      saving = false
    }
  }

  const canContinue = $derived(step !== 'identity' || name.trim().length > 0)
</script>

{#snippet choice(m: typeof mode, Icon: typeof Building2, title: Key, desc: Key)}
  <button
    class="choice flex items-center gap-5 rounded-card border border-line bg-card px-6 py-5 text-left shadow-sm hover:border-line-strong"
    onclick={() => begin(m)}
  >
    <Icon size={20} strokeWidth={1.5} class="shrink-0 text-accent-ink" />
    <span class="min-w-0">
      <span class="block text-[15px] font-medium text-fg">{t(title)}</span>
      <span class="mt-1 block text-sm text-fg-2">{t(desc)}</span>
    </span>
  </button>
{/snippet}

<div class="@container flex h-full">
  <aside class="hidden w-[260px] shrink-0 flex-col border-r border-line bg-sidebar px-6 py-8 @4xl:flex">
    <div class="text-sm font-medium text-fg">Syndika</div>
    <div class="text-xs text-fg-3">{t('setup.subtitle')}</div>
    <ol class="mt-10 flex flex-col gap-1">
      {#each steps as s, i (s)}
        <li class="flex h-9 items-center gap-3 text-sm {i === index ? 'font-medium text-fg' : i < index ? 'text-fg-2' : 'text-fg-3'}">
          <span
            class="dot grid size-6 shrink-0 place-items-center rounded-full text-xs
              {i < index ? 'bg-accent text-on-accent' : i === index ? 'border border-accent text-accent-ink' : 'border border-line-strong'}"
          >
            {#if i < index}<Check size={14} strokeWidth={2} />{:else}{i + 1}{/if}
          </span>
          {t(LABELS[s])}
        </li>
      {/each}
    </ol>
    <div class="mt-auto flex flex-col items-start gap-4">
      <Segmented
        label={t('display.language')}
        bind:value={language}
        onchange={(v) => app.setLanguage(v)}
        options={[
          { value: 'fr', label: 'FR' },
          { value: 'en', label: 'EN' },
        ]}
      />
      <button class="later text-sm text-fg-3 hover:text-fg" onclick={finish}>{t('setup.later')}</button>
    </div>
  </aside>

  <div class="flex min-w-0 flex-1 flex-col">
    <div class="flex h-12 shrink-0 items-center justify-between border-b border-line px-6 @4xl:hidden">
      <span class="text-sm text-fg-2">{t('setup.step_counter', { n: index + 1, total: steps.length })} · {t(LABELS[step])}</span>
      <button class="later text-sm text-fg-3 hover:text-fg" onclick={finish}>{t('setup.later')}</button>
    </div>

    <main class="min-h-0 flex-1 overflow-y-auto">
      {#key step + i18n.locale}
        <div class="mx-auto max-w-[920px] px-6 py-10 @4xl:px-10 @4xl:py-12" in:fly={{ y: 8, duration: dur(300), easing: ease }}>
          {#if step === 'start'}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.start_title')}</h1>
            <div class="mt-8 flex flex-col gap-3">
              {@render choice('create', Building2, 'setup.create_title', 'setup.create_desc')}
              {@render choice('import', DatabaseBackup, 'setup.import_title', 'setup.import_desc')}
              {@render choice('join', Share2, 'setup.join_title', 'setup.join_desc')}
            </div>
          {:else if step === 'join'}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.join_title')}</h1>
            <div class="mt-8 rounded-card border border-line bg-card p-6 shadow-sm"><JoinForm /></div>
          {:else if step === 'import'}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.import_title')}</h1>
            <div class="mt-8"><LegacyImport onimported={imported} /></div>
          {:else if step === 'identity'}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.identity_title')}</h1>
            <p class="mt-1.5 text-sm text-fg-2">{t('setup.identity_sub')}</p>
            <div class="mt-8 flex flex-col gap-5 rounded-card border border-line bg-card p-6 shadow-sm">
              <LogoPicker />
              <div class="grid grid-cols-1 gap-5 @2xl:grid-cols-2">
                <Field label={t('residence.name')} bind:value={name} autofocus />
                <Field label={t('residence.city')} bind:value={city} />
                <div class="@2xl:col-span-2"><Field label={t('residence.rib')} bind:value={rib} mono hint={t('residence.rib_hint')} /></div>
              </div>
              <div>
                <div class="text-[13px] font-medium text-fg-2">{t('display.accent')}</div>
                <div class="mt-2.5 flex flex-wrap gap-2">
                  {#each ACCENTS as hex (hex)}
                    <button
                      class="swatch size-8 rounded-full"
                      style="background:{hex}"
                      aria-label={hex}
                      aria-pressed={accent === hex}
                      onclick={() => (accent = hex)}
                    ></button>
                  {/each}
                </div>
                <p class="mt-2 text-xs text-fg-3">{t('setup.accent_hint')}</p>
              </div>
            </div>
          {:else if step === 'categories'}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.step_categories')}</h1>
            <p class="mt-1.5 text-sm text-fg-2">{t('setup.categories_sub', { year: app.year })}</p>
            <div class="mt-8"><Categories onchange={(l) => (categories = l)} /></div>
          {:else if step === 'units'}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.units_title')}</h1>
            <p class="mt-1.5 text-sm text-fg-2">{t('paste.columns')}</p>
            <div class="mt-8 rounded-card border border-line bg-card p-6 shadow-sm">
              <PastePanel
                onimported={(s) => {
                  lastPaste = s
                  refreshUnits()
                }}
              />
            </div>
            {#if lastPaste}
              <p class="mt-4 flex items-center gap-2 text-sm text-fg-2">
                <Check size={16} strokeWidth={1.5} class="text-pos" />
                {t('setup.units_imported', { units: lastPaste.unitsCreated, owners: lastPaste.ownersCreated })}
              </p>
            {/if}
          {:else}
            <h1 class="text-[26px] leading-tight font-medium text-fg">{t('setup.done_title')}</h1>
            <dl class="mt-8 grid max-w-md grid-cols-[1fr_auto] gap-y-3 rounded-card border border-line bg-card px-6 py-5 text-sm shadow-sm">
              <dt class="text-fg-2">{t('setup.summary_residence')}</dt>
              <dd class="text-fg">{name}</dd>
              {#if mode === 'create'}<dt class="text-fg-2">{t('setup.summary_categories')}</dt>
                <dd class="text-fg tabular-nums">{categories.length}</dd>{/if}
              <dt class="text-fg-2">{t('setup.summary_units')}</dt>
              <dd class="text-fg tabular-nums">{unitCount}</dd>
              <dt class="text-fg-2">{t('setup.summary_year')}</dt>
              <dd class="text-fg tabular-nums">{app.year}</dd>
            </dl>
          {/if}
          {#if error}<p class="mt-4 text-sm text-neg" role="alert">{error}</p>{/if}
        </div>
      {/key}
    </main>

    {#if index > 0}
      <footer class="flex h-16 shrink-0 items-center justify-between border-t border-line px-6 @4xl:px-10">
        <Button variant="ghost" onclick={() => (index -= 1)} disabled={saving || (mode === 'import' && step !== 'import')}>
          <ArrowLeft size={16} strokeWidth={1.5} />{t('common.back')}
        </Button>
        {#if step === 'done'}
          <Button variant="primary" onclick={finish} loading={saving}
            >{t('setup.open_overview')}<ArrowRight size={16} strokeWidth={1.5} /></Button
          >
        {:else if step !== 'import' && step !== 'join'}
          <Button variant="primary" onclick={next} loading={saving} disabled={!canContinue}
            >{t('common.continue')}<ArrowRight size={16} strokeWidth={1.5} /></Button
          >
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
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--bg),
      0 0 0 4px var(--line-strong);
  }
</style>
