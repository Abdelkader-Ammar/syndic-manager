<script lang="ts">
  import { ArrowDownLeft, ArrowRight, ArrowUpRight, Check } from '@lucide/svelte'
  import { api, type Category, type Overview } from '../lib/api'
  import MoneyChart from '../lib/components/MoneyChart.svelte'
  import ResidenceCard from '../lib/components/ResidenceCard.svelte'
  import Skeleton from '../lib/components/Skeleton.svelte'
  import SkeletonRows from '../lib/components/SkeletonRows.svelte'
  import { formatDate, monthName, percent } from '../lib/format'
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

  const steps = $derived<{ label: string; text: string; done: boolean; section: SettingsSection }[]>([
    {
      label: t('overview.step_identity'),
      text: t('overview.step_identity_desc'),
      done: !!app.settings.community_name?.trim(),
      section: 'communaute',
    },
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
            <span
              class="grid size-6 shrink-0 place-items-center rounded-full text-xs tabular-nums {st.done
                ? 'bg-accent text-on-accent'
                : 'border border-line-strong text-fg-3'}"
            >
              {#if st.done}<Check size={14} strokeWidth={2} />{:else}{i + 1}{/if}
            </span>
            <div class="min-w-0 flex-1">
              <div class="truncate text-sm {st.done ? 'text-fg-2' : 'text-fg'}">{st.label}</div>
              <div class="truncate text-[13px] text-fg-3">{st.text}</div>
            </div>
            <button
              class="link flex shrink-0 items-center gap-1 text-sm font-medium text-accent-ink"
              onclick={() => app.openSettings(st.section)}
            >
              {st.done ? t('common.edit') : t('common.open')}
              <ArrowRight size={16} strokeWidth={1.5} />
            </button>
          </li>
        {/if}
      {/each}
    </ol>
  </section>
{/if}

<ResidenceCard summary={s} />

<section style="--i: 1" class="card rise mt-4">
  <header class="flex flex-wrap items-center justify-between gap-x-6 gap-y-2 px-5 pt-4">
    <h2 class="text-[15px] font-medium text-fg">{t('overview.chart_title')}</h2>
    <ul class="flex items-center gap-4 text-xs text-fg-2">
      <li class="flex items-center gap-1.5"><span class="size-2 rounded-[2px] bg-accent"></span>{t('nav.income')}</li>
      <li class="flex items-center gap-1.5"><span class="size-2 rounded-[2px] bg-out"></span>{t('nav.expenses')}</li>
    </ul>
  </header>
  <div class="px-3 pt-3 pb-2">
    {#if loading && !data}
      <Skeleton class="m-2 h-[232px] rounded-control" />
    {:else if data}
      <MoneyChart year={app.year} income={data.monthly} expenses={data.spentMonthly} />
    {/if}
  </div>
</section>

{#snippet bar(ratio: number, color: string, i: number)}
  <div class="mt-2 h-1.5 overflow-hidden rounded-full bg-raised">
    <div class="grow h-full rounded-full {color}" style="width: {Math.min(100, ratio * 100)}%; animation-delay: {i * 60}ms"></div>
  </div>
{/snippet}

<!-- Money in, money out, then both by date. The last card of each column fills it. -->
<div class="mt-4 grid grid-cols-1 gap-4 @3xl:grid-cols-2 @6xl:grid-cols-3">
  <div class="flex min-w-0 flex-col gap-4">
    <section style="--i: 2" class="card rise">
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
                <span class="min-w-0 flex-1 truncate text-fg">{c.name}</span>
                <span class="font-medium tabular-nums text-fg">{app.moneyShort(c.collected, false)}</span>
                <span class="text-fg-2 tabular-nums">/ {app.moneyShort(c.due)}</span>
                <span class="w-11 text-right font-medium tabular-nums text-fg"
                  >{c.due > 0 ? percent(c.collected, c.due, i18n.locale) : '—'}</span
                >
              </div>
              {@render bar(c.due > 0 ? c.collected / c.due : 0, 'bg-accent', i)}
            </li>
          {:else}
            <li class="py-10 text-center text-sm text-fg-3">{t('overview.no_units')}</li>
          {/each}
        </ul>
      {/if}
    </section>

    <section style="--i: 3" class="card rise flex-1">
      <header class="flex items-center justify-between px-5 pt-4 pb-2">
        <h2 class="text-[15px] font-medium text-fg">{t('overview.follow')}</h2>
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
                    <span class="block text-[11px] tabular-nums text-neg"
                      >{t('overview.follow_arrears', { amount: app.moneyShort(f.arrears) })}</span
                    >
                  {/if}
                </span>
              </button>
            </li>
          {:else}
            <li class="px-3 py-10 text-center text-sm text-fg-3">{t('overview.nothing_owed')}</li>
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
  <div class="flex min-w-0 flex-col gap-4">
    <section style="--i: 4" class="card rise">
      <header class="px-5 pt-4 pb-2">
        <h2 class="text-[15px] font-medium text-fg">{t('overview.by_type')}</h2>
      </header>
      {#if loading && !data}
        <SkeletonRows rows={4} cols={2} />
      {:else if data && s}
        <ul class="px-5 pb-4">
          {#each data.expenseTypes as x, i (x.name)}
            <li class="border-b border-line py-3 last:border-b-0">
              <div class="flex items-baseline gap-2 text-sm">
                <span class="min-w-0 flex-1 truncate text-fg">{x.name}</span>
                <span class="font-medium tabular-nums text-fg">{app.moneyShort(x.total)}</span>
                <span class="w-11 text-right tabular-nums text-fg-2">{percent(x.total, s.spent, i18n.locale)}</span>
              </div>
              {@render bar(x.total / s.spent, 'bg-out', i)}
            </li>
          {:else}
            <li class="py-10 text-center text-sm text-fg-3">{t('expense.empty', { year: app.year })}</li>
          {/each}
        </ul>
      {/if}
    </section>

    <section style="--i: 5" class="card rise flex-1">
      <header class="px-5 pt-4 pb-2">
        <h2 class="text-[15px] font-medium text-fg">{t('overview.to_pay')}</h2>
      </header>
      {#if loading && !data}
        <SkeletonRows rows={5} cols={3} />
      {:else if data}
        <ul class="px-2 pb-2">
          {#each data.toPay as p (`${p.month}-${p.typeId}`)}
            <li>
              <button
                class="flex w-full items-center gap-3 rounded-control px-3 py-2.5 text-left transition-colors duration-150 hover:bg-raised"
                onclick={() => app.openExpenses(p.month)}
              >
                <span class="size-2.5 shrink-0 rounded-full" style="background:{p.color}"></span>
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-sm text-fg">{p.name}</span>
                  <span class="block text-xs text-fg-3 first-letter:uppercase">{monthName(p.month, i18n.locale)}</span>
                </span>
                {#if p.amount}<span class="text-sm font-medium tabular-nums text-fg">{app.moneyShort(p.amount)}</span>{/if}
              </button>
            </li>
          {:else}
            <li class="px-3 py-10 text-center text-sm text-fg-3">{t('overview.nothing_to_pay')}</li>
          {/each}
        </ul>
      {/if}
    </section>
  </div>
  <section style="--i: 6" class="card rise @3xl:col-span-2 @6xl:col-span-1">
    <header class="px-5 pt-4 pb-2">
      <h2 class="text-[15px] font-medium text-fg">{t('overview.movements')}</h2>
    </header>
    {#if loading && !data}
      <SkeletonRows rows={5} cols={3} />
    {:else if data}
      <ul class="px-5 pb-2">
        {#each data.recent as m, i (i)}
          <li class="flex items-center gap-3 py-2.5">
            {#if m.incoming}
              <ArrowDownLeft size={16} strokeWidth={1.5} class="shrink-0 text-accent-ink" aria-label={t('nav.income')} />
            {:else}
              <ArrowUpRight size={16} strokeWidth={1.5} class="shrink-0 text-out" aria-label={t('nav.expenses')} />
            {/if}
            <div class="min-w-0 flex-1">
              <div class="truncate text-sm text-fg">{m.label ?? '—'}</div>
              <div class="truncate text-xs text-fg-3">{[formatDate(m.date, i18n.locale), m.detail].filter(Boolean).join(' · ')}</div>
            </div>
            <div class="text-sm font-medium tabular-nums text-fg">{m.incoming ? '+' : '−'} {app.moneyShort(m.amount)}</div>
          </li>
        {:else}
          <li class="py-10 text-center text-sm text-fg-3">{t('overview.no_movements', { year: app.year })}</li>
        {/each}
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
