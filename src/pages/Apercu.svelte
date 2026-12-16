<script lang="ts">
  import { ArrowRight, Check } from '@lucide/svelte'
  import { api, type Category, type YearSummary } from '../lib/api'
  import Skeleton from '../lib/components/Skeleton.svelte'
  import StatCard from '../lib/components/StatCard.svelte'
  import { i18n, t, tn } from '../lib/i18n/index.svelte'
  import { app, type SettingsSection } from '../lib/stores/app.svelte'

  let categories = $state<Category[]>([])
  let summary = $state<YearSummary | null>(null)
  let loading = $state(true)

  $effect(() => {
    const year = app.year
    void app.dataVersion
    loading = true
    Promise.all([api.listCategories(year), api.yearSummary(year)])
      .then(([c, s]) => {
        categories = c
        summary = s
      })
      .finally(() => (loading = false))
  })

  const pct = $derived(
    summary && summary.due > 0
      ? new Intl.NumberFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', { style: 'percent', maximumFractionDigits: 0 }).format(summary.collected / summary.due)
      : null,
  )
  const unpaid = $derived(summary ? summary.unitsUnpaid + summary.unitsPartial : 0)

  const steps = $derived<{ label: string; text: string; done: boolean; section: SettingsSection }[]>([
    { label: t('overview.step_identity'), text: t('overview.step_identity_desc'), done: !!app.settings.community_name?.trim(), section: 'communaute' },
    {
      label: t('overview.step_fees', { year: app.year }),
      text: t('overview.step_fees_desc'),
      done: categories.length > 0 && categories.every((c) => c.fee !== null),
      section: 'categories',
    },
    {
      label: t('overview.step_units'),
      text: app.unitCount ? tn('overview.units', app.unitCount) : t('overview.step_units_desc'),
      done: app.unitCount > 0,
      section: 'logements',
    },
    { label: t('overview.step_import'), text: t('overview.step_import_desc'), done: false, section: 'donnees' },
  ])
  const allDone = $derived(steps.slice(0, 3).every((s) => s.done))
</script>

<div class="grid grid-cols-1 gap-4 @lg:grid-cols-2 @5xl:grid-cols-4">
  <StatCard label={t('overview.collected')} value={summary ? app.money(summary.collected) : '—'} meta={pct ? t('overview.rate', { rate: pct }) : t('overview.fiscal_year', { year: app.year })} {loading} />
  <StatCard
    label={t('overview.outstanding')}
    value={summary ? app.money(summary.outstanding) : '—'}
    meta={app.unitCount ? tn('overview.unpaid', unpaid) : t('overview.no_units')}
    {loading}
  />
  <StatCard label={t('overview.balance')} value={summary ? app.money(summary.balance) : '—'} meta={t('overview.carry_included')} {loading} />
  <StatCard label={t('overview.arrears')} value={summary ? app.money(summary.arrears) : '—'} meta={t('overview.previous_years')} {loading} />
</div>

{#if !allDone && !loading}
  <section class="mt-6 rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-5 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.setup_title')}</h2>
    </header>
    <ol>
      {#each steps as s, i (i)}
        {#if !(i === 3 && app.unitCount > 0)}
          <li class="flex items-center gap-4 border-b border-line px-5 py-3.5 last:border-b-0">
            <span class="grid size-6 shrink-0 place-items-center rounded-full font-mono text-xs tabular-nums {s.done ? 'bg-accent text-on-accent' : 'border border-line-strong text-fg-3'}">
              {#if s.done}<Check size={14} strokeWidth={2} />{:else}{i + 1}{/if}
            </span>
            <div class="min-w-0 flex-1">
              <div class="truncate text-sm {s.done ? 'text-fg-2' : 'text-fg'}">{s.label}</div>
              <div class="truncate text-[13px] text-fg-3">{s.text}</div>
            </div>
            <button class="link flex shrink-0 items-center gap-1 text-sm font-medium text-accent-ink" onclick={() => app.openSettings(s.section)}>
              {s.done ? t('common.edit') : t('common.open')}
              <ArrowRight size={16} strokeWidth={1.5} />
            </button>
          </li>
        {/if}
      {/each}
    </ol>
  </section>
{:else if loading}
  <div class="mt-6"><Skeleton class="h-40 w-full rounded-card" /></div>
{/if}

<style>
  .link:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
</style>
