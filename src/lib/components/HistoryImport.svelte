<script lang="ts">
  import { CircleAlert, FileUp } from '@lucide/svelte'
  import { open as openDialog } from '@tauri-apps/plugin-dialog'
  import { api, errorText, type Category, type HistoryReport, type HistoryResult } from '../api'
  import { t, tMessage } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import MoneyInput from './MoneyInput.svelte'
  import SkeletonRows from './SkeletonRows.svelte'

  let { onimported }: { onimported?: (r: HistoryResult) => void } = $props()

  let path = $state<string | null>(null)
  let report = $state<HistoryReport | null>(null)
  let reading = $state(false)
  let applying = $state(false)
  let error = $state<string | null>(null)
  let year = $state(new Date().getFullYear() - 1)
  let existing = $state<Category[]>([])
  let fees = $state<Record<string, number | null>>({})

  const fileName = $derived(path?.split(/[\\/]/).at(-1) ?? '')
  const yearOptions = $derived.by(() => {
    const now = new Date().getFullYear()
    const set = new Set<number>([...app.years, report?.proposedYear ?? now - 1])
    for (let y = now; y >= now - 10; y--) set.add(y)
    return [...set].sort((a, b) => b - a)
  })
  /** File categories that have no fee for the chosen year yet. */
  const missingFees = $derived(
    (report?.categories ?? []).filter((c) => {
      const match = existing.find((e) => e.name.toLowerCase() === c.name.toLowerCase())
      return !match || match.fee === null
    }),
  )

  // Fee status of the chosen year (an unknown year simply has no fees yet).
  $effect(() => {
    const y = year
    if (!report) return
    api.listCategories(y).then((c) => {
      existing = c
      fees = Object.fromEntries(report!.categories.map((cat) => [cat.name, cat.proposedFee]))
    })
  })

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
      const r = await api.inspectHistory(picked)
      year = r.proposedYear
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
      const choices = missingFees
        .filter((c) => fees[c.name] !== null && fees[c.name] !== undefined)
        .map((c) => ({ category: c.name, year, amount: fees[c.name]! }))
      const result = await api.applyHistory(path, year, choices)
      onimported?.(result)
    } catch (e) {
      error = errorText(e)
    } finally {
      applying = false
    }
  }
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
      <SkeletonRows rows={3} cols={3} />
    </div>
  {/if}

  {#if error}<p class="flex items-center gap-2 text-sm text-neg" role="alert">
      <CircleAlert size={16} strokeWidth={1.5} class="shrink-0" />{error}
    </p>{/if}

  {#if report}
    <div class="flex flex-wrap items-center justify-between gap-2 text-sm">
      <span class="font-mono text-fg-2">{fileName}</span>
      <Button size="sm" variant="ghost" onclick={choose} disabled={applying}>{t('import.change_file')}</Button>
    </div>

    <div class="flex flex-wrap items-end gap-3">
      <div class="flex flex-col gap-1.5">
        <label for="hist-year" class="text-[13px] font-medium text-fg-2">{t('hist.year')}</label>
        <select id="hist-year" class="select w-36 font-mono" bind:value={year}>
          {#each yearOptions as y (y)}<option value={y}>{y}</option>{/each}
        </select>
      </div>
      <span class="pb-2 text-xs text-fg-3">{t('hist.year_hint')}</span>
    </div>

    <dl class="grid grid-cols-2 gap-3 @2xl:grid-cols-4">
      {#each [['hist.to_import', String(report.payments)], ['hist.total', app.money(report.total)], ['hist.units_matched', String(report.unitsMatched)], ['hist.duplicates', String(report.duplicates.length)]] as const as [label, value] (label)}
        <div class="rounded-card border border-line bg-card px-4 py-3">
          <dt class="text-[13px] text-fg-2">{t(label)}</dt>
          <dd class="mt-1 text-lg font-medium tabular-nums text-fg">{value}</dd>
        </div>
      {/each}
    </dl>

    {#if report.unitsNew.length}
      <section class="rounded-card border border-line bg-card px-5 py-3">
        <h3 class="text-sm font-medium text-fg">{t('hist.units_new')} · {report.unitsNew.length}</h3>
        <p class="mt-1 font-mono text-[13px] text-fg-2">{report.unitsNew.join(' · ')}</p>
      </section>
    {/if}

    {#if report.ownerChanges.length}
      <section class="overflow-hidden rounded-card border border-line bg-card">
        <h3 class="border-b border-line px-5 py-3 text-sm font-medium text-fg">{t('hist.owner_changes')} · {report.ownerChanges.length}</h3>
        <ul class="divide-y divide-line">
          {#each report.ownerChanges as c (c.code)}
            <li class="flex flex-wrap items-center gap-x-4 gap-y-1 px-5 py-2.5 text-sm">
              <span class="w-20 font-mono">{c.code}</span>
              <span class="text-fg-2">{t('hist.owner_change_line', { file: c.inFile, current: c.current ?? '—' })}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    {#if report.renumbered.length}
      <section class="rounded-card border border-line bg-card px-5 py-3">
        <h3 class="text-sm font-medium text-fg">{t('hist.renumbered_title')} · {report.renumbered.length}</h3>
        <p class="mt-1 text-[13px] text-fg-2">{t('hist.renumbered_text', { year })}</p>
        <p class="mt-1 font-mono text-[12px] text-fg-3">{report.renumbered.join(' · ')}</p>
      </section>
    {/if}

    {#if missingFees.length}
      <section class="overflow-hidden rounded-card border border-line bg-card">
        <h3 class="border-b border-line px-5 py-3 text-sm font-medium text-fg">
          {t('hist.fees_title', { year })} <span class="font-normal text-fg-3">· {t('hist.fees_hint')}</span>
        </h3>
        <ul class="divide-y divide-line">
          {#each missingFees as c (c.name)}
            <li class="flex items-center justify-between gap-4 px-5 py-2">
              <span class="flex items-center gap-2.5 text-sm"
                ><span class="size-2.5 rounded-full" style="background:{c.color}"></span>{c.name}</span
              >
              <MoneyInput compact label={t('hist.fees_title', { year })} bind:value={fees[c.name]} />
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

    <div class="flex flex-wrap items-center justify-between gap-3">
      <span class="text-xs text-fg-3">{t('hist.backup_note')}</span>
      {#if report.payments === 0 && report.unitsNew.length === 0}
        <span class="text-sm text-fg-2">{t('hist.nothing')}</span>
      {:else}
        <Button variant="primary" onclick={run} loading={applying}>{applying ? t('import.applying') : t('import.run')}</Button>
      {/if}
    </div>
  {/if}
</div>
