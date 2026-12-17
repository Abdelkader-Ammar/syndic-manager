<script lang="ts">
  import { ArrowRight, Check } from '@lucide/svelte'
  import { api, type Category, type Overview } from '../lib/api'
  import CumulativeChart from '../lib/components/CumulativeChart.svelte'
  import Skeleton from '../lib/components/Skeleton.svelte'
  import SkeletonRows from '../lib/components/SkeletonRows.svelte'
  import StatCard from '../lib/components/StatCard.svelte'
  import StatusDonut from '../lib/components/StatusDonut.svelte'
  import { formatDate } from '../lib/format'
  import { i18n, t, tn } from '../lib/i18n/index.svelte'
  import { app, type SettingsSection } from '../lib/stores/app.svelte'

  let categories = $state<Category[]>([])
  let data = $state<Overview | null>(null)
  let loading = $state(true)

  $effect(() => {
    const year = app.year
    void app.dataVersion
    loading = true
    Promise.all([api.listCategories(year), api.yearOverview(year)])
      .then(([c, o]) => {
        categories = c
        data = o
      })
      .finally(() => (loading = false))
  })

  const s = $derived(data?.summary ?? null)
  const percent = (part: number, whole: number) =>
    new Intl.NumberFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', { style: 'percent', maximumFractionDigits: 0 }).format(whole > 0 ? part / whole : 0)
  const owing = $derived(s ? s.unitsUnpaid + s.unitsPartial : 0)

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
  const allDone = $derived(steps.slice(0, 3).every((st) => st.done))
</script>

{#if !allDone && !loading}
  <section class="mb-6 rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-5 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.setup_title')}</h2>
    </header>
    <ol>
      {#each steps as st, i (i)}
        {#if !(i === 3 && app.unitCount > 0)}
          <li class="flex items-center gap-4 border-b border-line px-5 py-3.5 last:border-b-0">
            <span class="grid size-6 shrink-0 place-items-center rounded-full text-xs tabular-nums {st.done ? 'bg-accent text-on-accent' : 'border border-line-strong text-fg-3'}">
              {#if st.done}<Check size={14} strokeWidth={2} />{:else}{i + 1}{/if}
            </span>
            <div class="min-w-0 flex-1">
              <div class="truncate text-sm {st.done ? 'text-fg-2' : 'text-fg'}">{st.label}</div>
              <div class="truncate text-[13px] text-fg-3">{st.text}</div>
            </div>
            <button class="link flex shrink-0 items-center gap-1 text-sm font-medium text-accent-ink" onclick={() => app.openSettings(st.section)}>
              {st.done ? t('common.edit') : t('common.open')}
              <ArrowRight size={16} strokeWidth={1.5} />
            </button>
          </li>
        {/if}
      {/each}
    </ol>
  </section>
{/if}

<div class="grid grid-cols-1 gap-4 @lg:grid-cols-2 @5xl:grid-cols-4">
  <StatCard
    label={t('overview.collected')} index={0}
    amount={s?.collected ?? null}
    meta={s && s.due > 0 ? t('overview.rate', { rate: percent(s.collected, s.due) }) : t('overview.fiscal_year', { year: app.year })}
    {loading}
  />
  <StatCard
    label={t('overview.outstanding')} index={1}
    amount={s?.outstanding ?? null}
    meta={app.unitCount ? tn('overview.unpaid', owing) : t('overview.no_units')}
    {loading}
  />
  <StatCard label={t('overview.balance')} index={2} amount={s?.balance ?? null} meta={t('overview.carry_included')} {loading} />
  <StatCard label={t('overview.arrears')} index={3} amount={s?.arrears ?? null} meta={t('overview.previous_years')} {loading} />
</div>

<div class="mt-4 grid grid-cols-1 gap-4 @5xl:grid-cols-3">
  <section style="--i: 4" class="card rise flex flex-col @5xl:col-span-2">
    <header class="flex flex-wrap items-start justify-between gap-x-6 gap-y-2 px-5 pt-4">
      <div class="min-w-0">
        <h2 class="text-[15px] font-medium text-fg">{t('overview.chart_title')}</h2>
        <p class="mt-0.5 text-[13px] text-fg-3">{t('overview.chart_desc')}</p>
      </div>
      {#if data}
        <ul class="flex items-center gap-4 text-xs text-fg-2">
          <li class="flex items-center gap-1.5"><span class="h-0.5 w-4 rounded-full bg-accent"></span>{app.year}</li>
          {#if data.previous}
            <li class="flex items-center gap-1.5"><span class="h-0.5 w-4 rounded-full bg-fg-3 opacity-50"></span>{data.previous.year}</li>
          {/if}
        </ul>
      {/if}
    </header>
    <div class="flex-1 px-3 pt-3 pb-2">
      {#if loading && !data}
        <Skeleton class="m-2 h-[232px] rounded-control" />
      {:else if data && s}
        <CumulativeChart year={app.year} monthly={data.monthly} due={s.due} previous={data.previous} />
      {/if}
    </div>
  </section>

  <section style="--i: 5" class="card rise">
    <header class="px-5 pt-4">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.status_title')}</h2>
      <p class="mt-0.5 text-[13px] text-fg-3">{tn('overview.units', app.unitCount)}</p>
    </header>
    <div class="px-5 pt-5 pb-5">
      {#if loading && !data}
        <div class="flex items-center gap-8"><Skeleton class="size-[152px] rounded-full" /><Skeleton class="h-28 flex-1" /></div>
      {:else if s}
        <StatusDonut summary={s} />
      {/if}
    </div>
  </section>
</div>

<div class="mt-4 grid grid-cols-1 gap-4 @3xl:grid-cols-2 @6xl:grid-cols-3">
  <section style="--i: 6" class="card rise">
    <header class="px-5 pt-4 pb-2">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.by_category')}</h2>
    </header>
    {#if loading && !data}
      <SkeletonRows rows={4} cols={2} />
    {:else if data}
      <ul class="px-5 pb-4">
        {#each data.categories as c, i (c.id)}
          <li class="border-b border-line py-3 last:border-b-0">
            <div class="flex items-baseline gap-2 text-sm">
              <span class="size-2 shrink-0 translate-y-[-1px] rounded-full" style="background: {c.color}"></span>
              <span class="min-w-0 flex-1 truncate text-fg">{c.name}</span>
              <span class="font-medium tabular-nums text-fg">{app.moneyShort(c.collected, false)}</span>
              <span class="text-xs tabular-nums text-fg-3">/ {app.moneyShort(c.due)}</span>
            </div>
            <div class="mt-2 h-1.5 overflow-hidden rounded-full bg-raised">
              <div class="grow h-full rounded-full bg-accent" style="width: {c.due > 0 ? Math.min(100, (c.collected / c.due) * 100) : 0}%; animation-delay: {i * 60}ms"></div>
            </div>
            <div class="mt-1.5 flex justify-between text-xs text-fg-3">
              <span class="tabular-nums">{c.due > 0 ? percent(c.collected, c.due) : t('overview.cat_none')}</span>
              <span>{tn('overview.units', c.units)}{c.unpaid ? ` · ${tn('overview.cat_unpaid', c.unpaid)}` : ''}</span>
            </div>
          </li>
        {:else}
          <li class="py-6 text-sm text-fg-3">{t('overview.no_units')}</li>
        {/each}
      </ul>
    {/if}
  </section>

  <section style="--i: 7" class="card rise">
    <header class="flex items-center justify-between px-5 pt-4 pb-2">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.recent')}</h2>
      <button class="link flex items-center gap-1 text-[13px] font-medium text-accent-ink" onclick={() => app.openIncome('journal')}>
        {t('overview.see_all')}<ArrowRight size={16} strokeWidth={1.5} />
      </button>
    </header>
    {#if loading && !data}
      <SkeletonRows rows={5} cols={3} />
    {:else if data}
      <ul class="px-2 pb-2">
        {#each data.recent as p (p.id)}
          <li class="flex items-center gap-3 rounded-control px-3 py-2.5">
            <span class="w-14 shrink-0 truncate font-mono text-[13px] text-fg">{p.unitCode}</span>
            <div class="min-w-0 flex-1">
              <div class="truncate text-sm text-fg">{p.payerName ?? '—'}</div>
              <div class="truncate font-mono text-[11px] text-fg-3">{p.receiptNo}</div>
            </div>
            <div class="text-right">
              <div class="text-sm font-medium tabular-nums text-fg">{app.moneyShort(p.amount)}</div>
              <div class="text-[11px] tabular-nums text-fg-3">{formatDate(p.paidOn, i18n.locale)}</div>
            </div>
          </li>
        {:else}
          <li class="px-3 py-6 text-sm text-fg-3">{t('overview.no_payments', { year: app.year })}</li>
        {/each}
      </ul>
    {/if}
  </section>

  <section style="--i: 8" class="card rise @3xl:col-span-2 @6xl:col-span-1">
    <header class="flex items-center justify-between px-5 pt-4 pb-2">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.follow')}</h2>
      {#if data && data.toFollowCount}<span class="text-xs tabular-nums text-fg-3">{tn('overview.units', data.toFollowCount)}</span>{/if}
    </header>
    {#if loading && !data}
      <SkeletonRows rows={5} cols={3} />
    {:else if data}
      <ul class="px-2 pb-2">
        {#each data.toFollow as f (f.unitId)}
          <li>
            <button
              class="flex w-full items-center gap-3 rounded-control px-3 py-2.5 text-left transition-colors duration-150 hover:bg-raised"
              onclick={() => app.recordPayment(f.unitId)}
              title={t('payment.dialog_new')}
            >
              <span class="w-14 shrink-0 truncate font-mono text-[13px] text-fg">{f.code}</span>
              <span class="min-w-0 flex-1 truncate text-sm text-fg-2">{f.ownerName ?? '—'}</span>
              <span class="text-right">
                <span class="block text-sm font-medium tabular-nums text-fg">{app.moneyShort(f.remaining + f.arrears)}</span>
                {#if f.arrears > 0}
                  <span class="block text-[11px] tabular-nums text-neg">{t('overview.follow_arrears', { amount: app.moneyShort(f.arrears) })}</span>
                {/if}
              </span>
            </button>
          </li>
        {:else}
          <li class="px-3 py-6 text-sm text-fg-3">{t('overview.nothing_owed')}</li>
        {/each}
        {#if data.toFollowCount > data.toFollow.length}
          <li>
            <button class="link px-3 py-2 text-[13px] font-medium text-accent-ink" onclick={() => app.openIncome('plan')}>
              {tn('overview.follow_more', data.toFollowCount - data.toFollow.length)}
            </button>
          </li>
        {/if}
      </ul>
    {/if}
  </section>
</div>

<style>
  .card {
    min-width: 0;
    border-radius: var(--radius-card);
    border: 1px solid var(--line);
    background: var(--card);
    box-shadow: var(--shadow-sm);
  }
  /* Progress bars grow from the left when the figures arrive (transform only). */
  .grow {
    transform-origin: left;
    animation: grow 700ms var(--ease-out) both;
  }
  @keyframes grow {
    from {
      transform: scaleX(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .grow {
      animation: none;
    }
  }
  .link:hover {
    text-decoration: underline;
    text-underline-offset: 3px;
  }
</style>
