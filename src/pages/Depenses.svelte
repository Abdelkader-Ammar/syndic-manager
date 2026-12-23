<script lang="ts">
  import { ChevronRight } from '@lucide/svelte'
  import { api, errorText, type Expense, type ExpenseType, type ToPay, type YearExpenses } from '../lib/api'
  import Bills from '../lib/components/Bills.svelte'
  import Button from '../lib/components/Button.svelte'
  import ExpenseSetup from '../lib/components/ExpenseSetup.svelte'
  import MoneyInput from '../lib/components/MoneyInput.svelte'
  import SearchField from '../lib/components/SearchField.svelte'
  import Segmented from '../lib/components/Segmented.svelte'
  import SkeletonRows from '../lib/components/SkeletonRows.svelte'
  import { formatDate, monthName, todayIso } from '../lib/format'
  import { i18n, t } from '../lib/i18n/index.svelte'
  import { everyLabel, methodLabel } from '../lib/labels'
  import { app } from '../lib/stores/app.svelte'
  import { fold } from '../lib/text'

  let view = $state<'months' | 'history'>('months')
  let types = $state<ExpenseType[] | null>(null)
  let data = $state<YearExpenses | null>(null)
  let query = $state('')

  $effect(() => {
    void app.dataVersion
    Promise.all([api.listExpenseTypes(), api.yearExpenses(app.year)])
      .then(([list, year]) => {
        types = list
        data = year
      })
      .catch((e) => app.toast(errorText(e), 'error'))
  })

  const BAR = 96
  const highest = $derived(Math.max(...(data?.monthly ?? []), 1))
  const waiting = $derived((data?.toPay ?? []).filter((p) => p.month === app.expenseMonth))
  const paid = $derived((data?.expenses ?? []).filter((e) => e.month === app.expenseMonth))
  const late = (month: number) => data?.toPay.some((p) => p.month === month && p.due) ?? false
  const every = (id: number) => everyLabel(types?.find((x) => x.id === id)?.every ?? 0)

  const found = $derived(
    (data?.expenses ?? []).filter((e) =>
      fold([e.typeName, e.note, e.reference, monthName(e.month, i18n.locale), app.money(e.amount)].join(' ')).includes(fold(query.trim())),
    ),
  )

  /** Amounts typed in the "À payer" list, by type. */
  let typed = $state<Record<string, number | null>>({})
  const slot = (p: ToPay) => `${app.year}-${p.month}-${p.typeId}`
  let paying = $state<number | null>(null)

  async function pay(p: ToPay) {
    const amount = typed[slot(p)] ?? p.amount
    if (!amount) return
    paying = p.typeId
    try {
      await api.createExpense({
        typeId: p.typeId,
        fiscalYear: app.year,
        month: p.month,
        amount,
        paidOn: todayIso(),
        method: p.method ?? 'Virement',
        reference: null,
        note: null,
      })
      app.toast(t('expense.paid', { name: p.name, amount: app.moneyShort(amount) }))
      await app.changed()
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      paying = null
    }
  }

  const details = (e: Expense) => [formatDate(e.paidOn, i18n.locale), methodLabel(e.method), e.note].filter(Boolean).join(' · ')
</script>

{#if types === null || data === null}
  <div class="rounded-card border border-line bg-card"><SkeletonRows rows={6} cols={4} /></div>
{:else if types.length === 0}
  <ExpenseSetup />
{:else}
  <div class="mb-4 flex min-h-9 flex-wrap items-center justify-between gap-3">
    <Segmented
      label={t('income.view')}
      bind:value={view}
      options={[
        { value: 'months', label: t('expense.view_months') },
        { value: 'history', label: t('expense.view_history') },
      ]}
    />
    {#if view === 'history'}<SearchField bind:value={query} placeholder={t('expense.search_placeholder')} />{/if}
  </div>

  {#if view === 'months'}
    <section class="rise rounded-card border border-line bg-card shadow-sm">
      <header class="flex items-baseline justify-between gap-4 px-5 pt-4 pb-3">
        <h2 class="text-[15px] font-medium text-fg">{t('expense.by_month')}</h2>
        <p class="text-sm text-fg-2">
          {t('expense.total', { year: app.year })} <span class="font-medium tabular-nums text-fg">{app.moneyShort(data.total)}</span>
        </p>
      </header>
      <div class="overflow-x-auto px-3 pb-3">
        <div class="grid min-w-[640px] grid-cols-12 gap-1" role="group" aria-label={t('expense.by_month')}>
          {#each data.monthly as amount, i (i)}
            {@const month = i + 1}
            <button
              class="month flex flex-col items-center gap-1.5 rounded-control px-1 py-2 text-xs"
              class:on={month === app.expenseMonth}
              aria-pressed={month === app.expenseMonth}
              aria-label="{monthName(month, i18n.locale)}: {app.moneyShort(amount)}{late(month) ? `, ${t('expense.to_pay')}` : ''}"
              onclick={() => (app.expenseMonth = month)}
            >
              <span class="tabular-nums {month === app.expenseMonth ? 'font-medium text-fg' : 'text-fg-2'}"
                >{amount ? app.moneyShort(amount, false) : '–'}</span
              >
              <span class="flex w-7 items-end" style="height:{BAR}px">
                {#if amount}
                  <span class="bar w-full rounded-t-[4px] bg-accent" style="--i:{i}; height:{Math.max((amount / highest) * BAR, 2)}px"
                  ></span>
                {/if}
              </span>
              <span class={month === app.expenseMonth ? 'font-medium text-fg' : 'text-fg-3'}>{monthName(month, i18n.locale, 'short')}</span>
              <span class="size-1.5 rounded-full {late(month) ? 'bg-warn' : ''}"></span>
            </button>
          {/each}
        </div>
      </div>
    </section>

    <div class="mt-4 grid grid-cols-1 items-start gap-4 @5xl:grid-cols-[1.7fr_1fr]">
      <section class="rise overflow-hidden rounded-card border border-line bg-card shadow-sm" style="--i:4">
        <header class="flex items-baseline justify-between px-5 pt-4 pb-3">
          <h2 class="text-[15px] font-medium text-fg first-letter:uppercase">{monthName(app.expenseMonth, i18n.locale)} {app.year}</h2>
          <span class="font-medium tabular-nums text-fg">{app.moneyShort(data.monthly[app.expenseMonth - 1])}</span>
        </header>
        {#if waiting.length}
          <h3 class="border-t border-line px-5 pt-3 pb-1 text-[13px] text-fg-2">
            {t(waiting[0].due ? 'expense.to_pay' : 'expense.planned')}
          </h3>
          <ul>
            {#each waiting as p (slot(p))}
              <li class="flex min-h-14 items-center gap-3 border-b border-line px-5 py-2 last:border-b-0">
                <span class="size-2.5 shrink-0 rounded-full" style="background:{p.color}"></span>
                <span class="min-w-0 flex-1">
                  <span class="block truncate text-sm text-fg">{p.name}</span>
                  <span class="block truncate text-xs text-fg-3">{every(p.typeId)}</span>
                </span>
                {#if p.amount}
                  <span class="text-sm font-medium tabular-nums text-fg">{app.moneyShort(p.amount)}</span>
                {:else}
                  <MoneyInput
                    compact
                    label="{t('payment.amount')} {p.name}"
                    placeholder={t('payment.amount')}
                    bind:value={() => typed[slot(p)] ?? null, (v) => (typed[slot(p)] = v)}
                  />
                {/if}
                <Button size="sm" onclick={() => pay(p)} loading={paying === p.typeId} disabled={!p.amount && !typed[slot(p)]}
                  >{t('expense.pay')}</Button
                >
              </li>
            {/each}
          </ul>
        {/if}
        {#if paid.length}
          <h3 class="border-t border-line px-5 pt-3 pb-1 text-[13px] text-fg-2">{t('expense.done')}</h3>
          <ul class="pb-2">
            {#each paid as e (e.id)}
              <li>
                <button
                  class="row flex min-h-13 w-full items-center gap-3 px-5 py-2 text-left hover:bg-raised"
                  title={t('common.edit')}
                  onclick={() => app.editExpense(e)}
                >
                  <span class="size-2.5 shrink-0 rounded-full" style="background:{e.color}"></span>
                  <span class="min-w-0 flex-1">
                    <span class="block truncate text-sm text-fg">{e.typeName}</span>
                    <span class="block truncate text-xs text-fg-3">{details(e)}</span>
                  </span>
                  <span class="text-sm font-medium tabular-nums {e.high ? 'text-neg' : 'text-fg'}">{app.moneyShort(e.amount)}</span>
                  <ChevronRight size={16} strokeWidth={1.5} class="text-fg-3" />
                </button>
              </li>
            {/each}
          </ul>
        {/if}
        {#if !waiting.length && !paid.length}
          <p class="border-t border-line px-5 py-10 text-center text-sm text-fg-3">{t('expense.month_empty')}</p>
        {/if}
      </section>
      <div class="rise" style="--i:6"><Bills bills={data.bills} /></div>
    </div>
  {:else}
    <section class="rise overflow-hidden rounded-card border border-line bg-card shadow-sm">
      {#if found.length === 0}
        <p class="px-6 py-10 text-center text-sm text-fg-3">
          {query.trim() ? t('common.no_results', { q: query.trim() }) : t('expense.empty', { year: app.year })}
        </p>
      {:else}
        <div class="overflow-x-auto">
          <table class="data-table min-w-[760px]">
            <thead>
              <tr>
                <th class="pl-6">{t('expense.month')}</th>
                <th>{t('expense.type')}</th>
                <th>{t('payment.date')}</th>
                <th>{t('journal.col_method')}</th>
                <th>{t('payment.note')}</th>
                <th class="num">{t('journal.col_amount')}</th>
                <th class="w-14 pr-4"></th>
              </tr>
            </thead>
            <tbody>
              {#each found as e (e.id)}
                <tr class="cursor-pointer" onclick={() => app.editExpense(e)}>
                  <td class="pl-6 text-fg-2"><span class="inline-block first-letter:uppercase">{monthName(e.month, i18n.locale)}</span></td>
                  <td>
                    <span class="flex items-center gap-2.5">
                      <span class="size-2.5 shrink-0 rounded-full" style="background:{e.color}"></span>{e.typeName}
                    </span>
                  </td>
                  <td class="text-[13px] tabular-nums">{formatDate(e.paidOn, i18n.locale)}</td>
                  <td class="text-fg-2">{methodLabel(e.method)}</td>
                  <td class="max-w-56 truncate text-fg-2">{e.note ?? ''}</td>
                  <td class="num font-medium {e.high ? 'text-neg' : ''}">{app.money(e.amount)}</td>
                  <td class="pr-4">
                    <button
                      class="row grid size-8 place-items-center rounded-control text-fg-3 hover:text-fg"
                      aria-label="{t('common.edit')} {e.typeName}"><ChevronRight size={16} strokeWidth={1.5} /></button
                    >
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  {/if}
{/if}

<style>
  .month,
  .row {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .month:hover {
    background: var(--raised);
  }
  .month.on {
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .bar {
    transform-origin: bottom;
    animation: grow 500ms var(--ease-out) both;
    animation-delay: calc(var(--i) * 25ms);
  }
  @keyframes grow {
    from {
      transform: scaleY(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .bar {
      animation: none;
    }
  }
</style>
