<script lang="ts">
  import { CircleAlert, CircleCheck, FileUp } from '@lucide/svelte'
  import { open as openDialog } from '@tauri-apps/plugin-dialog'
  import { api, errorText, type FeeChoice, type ImportResult, type LegacyReport, type YearChoice } from '../api'
  import { t, tMessage } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import MoneyInput from './MoneyInput.svelte'
  import SkeletonRows from './SkeletonRows.svelte'

  let { onimported }: { onimported?: (r: ImportResult) => void } = $props()

  let path = $state<string | null>(null)
  let report = $state<LegacyReport | null>(null)
  let reading = $state(false)
  let applying = $state(false)
  let error = $state<string | null>(null)
  /** Fee per `category|year`, in millimes. */
  let fees = $state<Record<string, number | null>>({})
  /** Fiscal year chosen for each year of payment date (advance payments go to the main year). */
  let fiscalFor = $state<Record<number, number>>({})

  const feeKey = (category: string, year: number) => `${category}|${year}`
  const paymentCount = $derived(report?.datesByYear.reduce((n, y) => n + y.count, 0) ?? 0)
  /** Fiscal years that will exist after the import, plus the current one: their fees are asked. */
  const feeYears = $derived(report ? [...new Set([...Object.values(fiscalFor), new Date().getFullYear()])].sort((a, b) => a - b) : [])
  /** Years offered in each "Exercice" selector. */
  const yearOptions = $derived.by(() => {
    if (!report) return []
    const seen = report.datesByYear.map((y) => y.year).concat(report.proposedYear)
    const from = Math.min(...seen) - 1
    const to = Math.max(...seen, new Date().getFullYear()) + 1
    return Array.from({ length: to - from + 1 }, (_, i) => from + i)
  })
  // A fiscal year picked later gets the proposed fees, like the ones shown first.
  $effect(() => {
    if (!report) return
    for (const c of report.categories) for (const y of feeYears) if (!(feeKey(c.name, y) in fees)) fees[feeKey(c.name, y)] = c.proposedFee
  })
  const importedTotal = $derived(report ? report.legacyTotal - report.excludedTotal : 0)
  const multiOwners = $derived(report?.owners.filter((o) => o.units.length > 1) ?? [])

  async function choose() {
    error = null
    const picked = await openDialog({
      multiple: false,
      directory: false,
      filters: [{ name: t('import.file_filter'), extensions: ['db', 'sqlite', 'sqlite3'] }],
    })
    if (typeof picked !== 'string') return
    path = picked
    reading = true
    report = null
    try {
      const r = await api.inspectLegacy(picked)
      fiscalFor = Object.fromEntries(r.datesByYear.map((y) => [y.year, r.proposedYear]))
      fees = {}
      report = r
    } catch (e) {
      error = errorText(e)
      path = null
    } finally {
      reading = false
    }
  }

  async function run() {
    if (!path || !report) return
    applying = true
    error = null
    try {
      const choices: FeeChoice[] = Object.entries(fees)
        .filter(([key, amount]) => amount !== null && feeYears.includes(Number(key.slice(key.lastIndexOf('|') + 1))))
        .map(([key, amount]) => {
          const i = key.lastIndexOf('|')
          return { category: key.slice(0, i), year: Number(key.slice(i + 1)), amount: amount! }
        })
      const years: YearChoice[] = Object.entries(fiscalFor).map(([dateYear, fiscalYear]) => ({ dateYear: Number(dateYear), fiscalYear }))
      const result = await api.applyLegacy(path, choices, years)
      onimported?.(result)
    } catch (e) {
      error = errorText(e)
    } finally {
      applying = false
    }
  }

  const fileName = $derived(path?.split(/[\\/]/).at(-1) ?? '')
</script>

<div class="@container flex flex-col gap-5">
  {#if !report && !reading}
    <div class="flex flex-wrap items-center gap-3">
      <Button variant="primary" onclick={choose}><FileUp size={16} strokeWidth={1.5} />{t('import.choose')}</Button>
      <span class="text-sm text-fg-3">{t('data.import_desc')}</span>
    </div>
  {/if}

  {#if reading}
    <div class="rounded-card border border-line" aria-busy="true">
      <div class="border-b border-line px-5 py-3 text-sm text-fg-2">{t('import.reading')} · <span class="font-mono">{fileName}</span></div>
      <SkeletonRows rows={4} cols={4} />
    </div>
  {/if}

  {#if error}
    <p class="flex items-center gap-2 text-sm text-neg" role="alert"><CircleAlert size={16} strokeWidth={1.5} class="shrink-0" />{error}</p>
  {/if}

  {#if report}
    <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
      <span class="font-mono text-fg-2">{fileName}</span>
      <Button size="sm" variant="ghost" onclick={choose} disabled={applying}>{t('import.change_file')}</Button>
    </div>

    {#if report.blocking}
      <p class="flex items-center gap-2 rounded-control border border-line bg-bg px-4 py-3 text-sm text-fg" role="alert">
        <CircleAlert size={16} strokeWidth={1.5} class="shrink-0 text-neg" />{tMessage(report.blocking)}
      </p>
    {:else}
      <dl class="grid grid-cols-2 gap-3 @2xl:grid-cols-4">
        {#each [['import.summary_units', report.unitCount], ['import.summary_owners', report.owners.length], ['import.summary_categories', report.categories.length], ['import.summary_payments', paymentCount]] as const as [label, value] (label)}
          <div class="rounded-card border border-line bg-card px-4 py-3">
            <dt class="text-[13px] text-fg-2">{t(label)}</dt>
            <dd class="mt-1 text-xl font-medium tabular-nums text-fg">{value}</dd>
          </div>
        {/each}
      </dl>

      <section class="overflow-hidden rounded-card border border-line bg-card">
        <h3 class="border-b border-line px-5 py-3 text-sm font-medium text-fg">{t('import.fees_title')}</h3>
        <div class="overflow-x-auto">
          <table class="data-table min-w-[520px]">
            <thead>
              <tr>
                <th class="pl-5">{t('categories.col_name')}</th>
                <th class="num w-24">{t('categories.col_units')}</th>
                {#each feeYears as y (y)}<th class="num w-48 pr-5">{t('import.col_fee_year', { year: y })}</th>{/each}
              </tr>
            </thead>
            <tbody>
              {#each report.categories as c (c.name)}
                <tr>
                  <td class="pl-5"
                    ><span class="flex items-center gap-2.5"
                      ><span class="size-2.5 shrink-0 rounded-full" style="background:{c.color}"></span>{c.name}</span
                    ></td
                  >
                  <td class="num text-fg-2">{c.unitCount}</td>
                  {#each feeYears as y (y)}
                    <td class="py-1.5 pr-5">
                      <div class="flex justify-end">
                        <MoneyInput compact label={t('import.col_fee_year', { year: y })} bind:value={fees[feeKey(c.name, y)]} />
                      </div>
                    </td>
                  {/each}
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      </section>

      <section class="overflow-hidden rounded-card border border-line bg-card">
        <h3 class="border-b border-line px-5 py-3 text-sm font-medium text-fg">{t('import.payments_title')}</h3>
        {#if report.datesByYear.length === 0}
          <p class="px-5 py-3.5 text-sm text-fg-3">{t('import.no_payments')}</p>
        {:else}
          <table class="data-table">
            <thead>
              <tr>
                <th class="pl-5">{t('import.col_paid_in')}</th>
                <th class="num">{t('import.col_count')}</th>
                <th class="num">{t('import.col_total')}</th>
                <th class="w-40 pr-5">{t('import.col_year')}</th>
              </tr>
            </thead>
            <tbody>
              {#each report.datesByYear as y (y.year)}
                <tr>
                  <td class="pl-5 tabular-nums">{y.year}</td>
                  <td class="num">{y.count}</td>
                  <td class="num">{app.money(y.total)}</td>
                  <td class="py-1.5 pr-5">
                    <select
                      class="select h-8 w-full tabular-nums"
                      aria-label={t('import.fiscal_for', { year: y.year })}
                      bind:value={fiscalFor[y.year]}
                    >
                      {#each yearOptions as o (o)}<option value={o}>{o}</option>{/each}
                    </select>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
          {#if report.datesByYear.some((y) => fiscalFor[y.year] !== y.year)}
            <p class="border-t border-line px-5 py-3 text-[13px] text-fg-2">{t('import.advance_note')}</p>
          {/if}
          <p class="flex items-center gap-2 border-t border-line px-5 py-3 text-[13px] {report.excludedTotal ? 'text-warn' : 'text-fg-2'}">
            {#if report.excludedTotal}
              <CircleAlert size={14} strokeWidth={1.5} class="shrink-0" />
              {t('import.check_excluded', { legacy: app.money(report.legacyTotal), excluded: app.money(report.excludedTotal) })}
            {:else}
              <CircleCheck size={14} strokeWidth={1.5} class="shrink-0 text-pos" />
              {t('import.check_ok', { total: app.money(importedTotal) })}
            {/if}
          </p>
        {/if}
      </section>

      {#if multiOwners.length}
        <section class="overflow-hidden rounded-card border border-line bg-card">
          <h3 class="border-b border-line px-5 py-3 text-sm font-medium text-fg">{t('import.owners_title')}</h3>
          <ul class="divide-y divide-line">
            {#each multiOwners as o (o.name)}
              <li class="flex flex-wrap items-center justify-between gap-2 px-5 py-2.5 text-sm">
                <span class="text-fg">{o.name}</span>
                <span class="font-mono text-[13px] text-fg-2">{o.units.join(' · ')}</span>
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      {#if report.warnings.length}
        <section class="rounded-card border border-line bg-card px-5 py-3">
          <h3 class="text-sm font-medium text-fg">{t('import.warnings_title')}</h3>
          <ul class="mt-2 space-y-1.5">
            {#each report.warnings as w, i (i)}
              <li class="flex items-start gap-2 text-[13px] text-warn">
                <CircleAlert size={14} strokeWidth={1.5} class="mt-0.5 shrink-0" />{tMessage(w, (m) => app.money(m))}
              </li>
            {/each}
          </ul>
        </section>
      {/if}

      <div class="flex justify-end">
        <Button variant="primary" onclick={run} loading={applying}>{applying ? t('import.applying') : t('import.run')}</Button>
      </div>
    {/if}
  {/if}
</div>
