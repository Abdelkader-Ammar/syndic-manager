<script lang="ts">
  import { Ban, Building2, FileText, Pencil, Search } from '@lucide/svelte'
  import { api, type History, type OwnerSummary, type Payment, type Status, type UnitBalance } from '../lib/api'
  import Button from '../lib/components/Button.svelte'
  import EmptyState from '../lib/components/EmptyState.svelte'
  import IconButton from '../lib/components/IconButton.svelte'
  import Segmented from '../lib/components/Segmented.svelte'
  import Sheet from '../lib/components/Sheet.svelte'
  import SkeletonRows from '../lib/components/SkeletonRows.svelte'
  import StatusBadge from '../lib/components/StatusBadge.svelte'
  import UnitSheet from '../lib/components/UnitSheet.svelte'
  import VoidDialog from '../lib/components/VoidDialog.svelte'
  import { formatDate } from '../lib/format'
  import { i18n, t } from '../lib/i18n/index.svelte'
  import { methodLabel, statusLabel } from '../lib/labels'
  import { app, type IncomeView } from '../lib/stores/app.svelte'

  type View = IncomeView
  let view = $state<View>(app.incomeView)
  $effect(() => {
    app.incomeView = view
  })
  let query = $state('')
  let category = $state<number | 'all'>('all')
  let status = $state<Status | 'all'>('all')

  let balances = $state<UnitBalance[] | null>(null)
  let owners = $state<OwnerSummary[] | null>(null)
  let payments = $state<Payment[] | null>(null)
  let history = $state<History | null>(null)

  // Reload on year change, data change, or when a view is first shown.
  $effect(() => {
    const year = app.year
    void app.dataVersion
    api.unitBalances(year).then((b) => (balances = b))
    if (view === 'owners') api.ownerSummaries(year).then((o) => (owners = o))
    if (view === 'journal') api.listPayments(year).then((p) => (payments = p))
    if (view === 'history') api.paymentHistory().then((h) => (history = h))
  })

  const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
  const q = $derived(fold(query.trim()))
  const categories = $derived([
    ...new Map((balances ?? []).map((b) => [b.categoryId, { id: b.categoryId, name: b.categoryName, color: b.categoryColor }])).values(),
  ])
  const unitMatches = (b: UnitBalance) =>
    (category === 'all' || b.categoryId === category) &&
    (status === 'all' || b.status === status) &&
    (!q || fold(`${b.code} ${b.ownerName ?? ''} ${b.block}`).includes(q))

  const shownUnits = $derived((balances ?? []).filter(unitMatches))
  /** Position of each card, for the staggered entrance. */
  const order = $derived(new Map(shownUnits.map((u, i) => [u.unitId, i])))
  const initials = (name: string) =>
    name
      .split(/\s+/)
      .filter(Boolean)
      .slice(0, 2)
      .map((w) => w[0].toUpperCase())
      .join('')
  const paidOf = (units: UnitBalance[]) =>
    t('income.paid_of', { paid: units.filter((u) => u.status === 'paid').length, total: units.length })
  /** Category → block → units, in the database order. Blocks only for categories set "Par bloc". */
  const plan = $derived.by(() => {
    const groups: { id: number; name: string; color: string; blocks: { name: string; units: UnitBalance[] }[] }[] = []
    for (const b of shownUnits) {
      let g = groups.find((x) => x.id === b.categoryId)
      if (!g) groups.push((g = { id: b.categoryId, name: b.categoryName, color: b.categoryColor, blocks: [] }))
      const blockName = b.groupByBlock ? b.block : ''
      let block = g.blocks.find((x) => x.name === blockName)
      if (!block) g.blocks.push((block = { name: blockName, units: [] }))
      block.units.push(b)
    }
    return groups
  })
  const shownOwners = $derived(
    (owners ?? []).filter(
      (o) => (status === 'all' || o.status === status) && (!q || fold(`${o.fullName} ${o.units.join(' ')}`).includes(q)),
    ),
  )
  const shownPayments = $derived(
    (payments ?? []).filter((p) => !q || fold(`${p.receiptNo} ${p.unitCode} ${p.payerName ?? ''}`).includes(q)),
  )
  const journalTotal = $derived(shownPayments.filter((p) => !p.voided).reduce((sum, p) => sum + p.amount, 0))
  const shownHistory = $derived((history?.rows ?? []).filter((r) => !q || fold(`${r.code} ${r.ownerName ?? ''}`).includes(q)))

  // ---- side panels
  let unitSheetOpen = $state(false)
  let sheetUnit = $state<number | null>(null)
  function openUnit(id: number) {
    sheetUnit = id
    ownerSheetOpen = false
    unitSheetOpen = true
  }
  let ownerSheetOpen = $state(false)
  let sheetOwner = $state<OwnerSummary | null>(null)
  function openOwner(o: OwnerSummary) {
    sheetOwner = o
    ownerSheetOpen = true
  }
  const ownerUnits = $derived((balances ?? []).filter((b) => b.ownerId === sheetOwner?.ownerId))

  let voiding = $state<Payment | null>(null)
  let voidOpen = $state(false)
</script>

<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
  <Segmented
    label={t('income.view')}
    bind:value={view}
    options={[
      { value: 'plan', label: t('income.view_plan') },
      { value: 'owners', label: t('income.view_owners') },
      { value: 'journal', label: t('income.view_journal') },
      { value: 'history', label: t('income.view_history') },
    ]}
  />
  <div class="flex flex-wrap items-center gap-2">
    {#if view === 'plan'}
      <select class="select w-48" aria-label={t('income.filter_category')} bind:value={category}>
        <option value="all">{t('income.all_categories')}</option>
        {#each categories as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
      </select>
    {/if}
    {#if view === 'plan' || view === 'owners'}
      <select class="select w-40" aria-label={t('income.filter_status')} bind:value={status}>
        <option value="all">{t('status.all')}</option>
        {#each ['unpaid', 'partial', 'paid', 'exempt'] as const as s (s)}<option value={s}>{statusLabel(s)}</option>{/each}
      </select>
    {/if}
    <label class="relative block w-60">
      <span class="sr-only">{t('common.search')}</span>
      <Search size={16} strokeWidth={1.5} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-fg-3" />
      <input
        bind:value={query}
        placeholder={t('income.search_placeholder')}
        autocomplete="off"
        spellcheck="false"
        class="search h-9 w-full rounded-control border border-line-strong bg-card pr-3 pl-9 text-sm placeholder:text-fg-3"
      />
    </label>
  </div>
</div>

<!-- Re-mounted on each view switch so the cards play their entrance. -->
{#key view}
  {#if balances !== null && balances.length === 0}
    <div class="rounded-card border border-line bg-card shadow-sm">
      <EmptyState icon={Building2} title={t('income.empty_title')} text={t('income.empty_text')}>
        {#snippet action()}<Button onclick={() => app.openSettings('logements')}>{t('settings.units')}</Button>{/snippet}
      </EmptyState>
    </div>
  {:else if view === 'plan'}
    {#if balances === null}
      <div class="rounded-card border border-line bg-card"><SkeletonRows rows={6} cols={5} /></div>
    {:else if shownUnits.length === 0}
      <p class="rounded-card border border-line bg-card px-6 py-8 text-center text-sm text-fg-3">{t('income.empty_filtered')}</p>
    {:else}
      <div class="flex flex-col gap-8">
        {#each plan as g (g.id)}
          <section>
            <h2 class="mb-3 flex items-baseline justify-between gap-3">
              <span class="text-sm font-medium text-fg">{g.name}</span>
              <span class="text-xs text-fg-3 tabular-nums">{paidOf(g.blocks.flatMap((b) => b.units))}</span>
            </h2>
            <div class="flex flex-col gap-5">
              {#each g.blocks as block (block.name)}
                <div>
                  {#if block.name}
                    <h3 class="mb-2 flex items-baseline gap-3 text-xs">
                      <span class="font-medium text-fg-2">{t('units.block_title', { block: block.name })}</span>
                      <span class="text-fg-3 tabular-nums">{paidOf(block.units)}</span>
                    </h3>
                  {/if}
                  <div class="grid grid-cols-[repeat(auto-fill,minmax(184px,1fr))] gap-3">
                    {#each block.units as u (u.unitId)}
                      <button
                        class="card rise flex flex-col rounded-card border border-line bg-card text-left shadow-sm"
                        style="--i: {order.get(u.unitId) ?? 0}"
                        onclick={() => openUnit(u.unitId)}
                      >
                        <span class="flex flex-col gap-1 px-4 pt-4 pb-3">
                          <span class="flex items-center justify-between gap-2">
                            <span class="text-[15px] font-semibold text-fg">{u.code}</span>
                            <StatusBadge status={u.status} compact />
                          </span>
                          <span class="truncate text-[13px] text-fg-2">{u.ownerName ?? '—'}</span>
                        </span>
                        <span class="flex items-baseline justify-between gap-2 border-t border-line px-4 py-2.5 text-xs">
                          <span class="text-fg-3">{t('sheet.remaining')}</span>
                          <span class="tabular-nums {u.remaining === 0 ? 'text-fg-3' : 'font-medium text-fg'}"
                            >{app.money(u.remaining)}</span
                          >
                        </span>
                      </button>
                    {/each}
                  </div>
                </div>
              {/each}
            </div>
          </section>
        {/each}
      </div>
    {/if}
  {:else if view === 'owners'}
    {#if owners === null}
      <div class="rounded-card border border-line bg-card"><SkeletonRows rows={6} cols={4} /></div>
    {:else if shownOwners.length === 0}
      <p class="rounded-card border border-line bg-card px-6 py-8 text-center text-sm text-fg-3">{t('common.no_results', { q: query })}</p>
    {:else}
      <div class="grid grid-cols-[repeat(auto-fill,minmax(300px,1fr))] gap-3">
        {#each shownOwners as o, i (o.ownerId)}
          <button
            class="card rise flex flex-col gap-4 rounded-card border border-line bg-card p-5 text-left shadow-sm"
            style="--i: {i}"
            onclick={() => openOwner(o)}
          >
            <span class="flex items-center gap-3">
              <span class="grid size-9 shrink-0 place-content-center rounded-full bg-raised text-xs font-medium text-fg-2"
                >{initials(o.fullName)}</span
              >
              <span class="flex min-w-0 flex-1 flex-col">
                <span class="truncate text-sm font-medium text-fg">{o.fullName}</span>
                <span class="truncate text-xs text-fg-3">{o.units.join(' · ')}</span>
              </span>
              <StatusBadge status={o.status} compact />
            </span>
            <span class="grid grid-cols-3 gap-3 border-t border-line pt-4">
              {#each [['sheet.due', o.due], ['sheet.paid', o.paid], ['sheet.remaining', o.remaining]] as const as [label, value] (label)}
                <span class="flex flex-col gap-1">
                  <span class="text-xs text-fg-3">{t(label)}</span>
                  <span class="text-[13px] tabular-nums {label === 'sheet.remaining' && value === 0 ? 'text-fg-3' : 'font-medium text-fg'}"
                    >{app.money(value)}</span
                  >
                </span>
              {/each}
            </span>
          </button>
        {/each}
      </div>
    {/if}
  {:else if view === 'journal'}
    <section class="rise overflow-hidden rounded-card border border-line bg-card shadow-sm">
      {#if payments === null}
        <SkeletonRows rows={6} cols={6} />
      {:else if shownPayments.length === 0}
        <p class="px-6 py-8 text-center text-sm text-fg-3">{t('journal.empty', { year: app.year })}</p>
      {:else}
        <div class="overflow-x-auto">
          <table class="data-table min-w-[760px]">
            <thead>
              <tr>
                <th class="pl-6">{t('journal.col_receipt')}</th>
                <th>{t('journal.col_date')}</th>
                <th>{t('journal.col_unit')}</th>
                <th>{t('journal.col_payer')}</th>
                <th>{t('journal.col_method')}</th>
                <th class="num">{t('journal.col_amount')}</th>
                <th class="w-32 pr-4"></th>
              </tr>
            </thead>
            <tbody>
              {#each shownPayments as p (p.id)}
                <tr class={p.voided ? 'text-fg-3' : ''}>
                  <td class="pl-6 font-mono text-[13px] {p.voided ? 'line-through' : ''}">{p.receiptNo}</td>
                  <td class="text-[13px] tabular-nums">{formatDate(p.paidOn, i18n.locale)}</td>
                  <td><button class="font-mono hover:underline" onclick={() => openUnit(p.unitId)}>{p.unitCode}</button></td>
                  <td class="max-w-56 truncate">{p.payerName ?? '—'}</td>
                  <td class="text-fg-2">{p.voided ? t('status.voided') : methodLabel(p.method)}</td>
                  <td class="num {p.voided ? 'line-through' : ''}">{app.money(p.amount)}</td>
                  <td class="pr-4">
                    <span class="flex justify-end">
                      <IconButton
                        icon={FileText}
                        label={t('journal.receipt', { receipt: p.receiptNo })}
                        onclick={() => app.openDocument({ kind: 'receipt', id: p.id }, t('doc.receipt_title', { receipt: p.receiptNo }))}
                      />
                      {#if !p.voided}
                        <IconButton icon={Pencil} label={t('journal.edit', { receipt: p.receiptNo })} onclick={() => app.editPayment(p)} />
                        <IconButton
                          icon={Ban}
                          tone="danger"
                          label={t('journal.void', { receipt: p.receiptNo })}
                          onclick={() => {
                            voiding = p
                            voidOpen = true
                          }}
                        />
                      {/if}
                    </span>
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
        <p class="border-t border-line px-6 py-3 text-right text-[13px] text-fg-2 tabular-nums">
          {t('journal.total', { n: shownPayments.filter((p) => !p.voided).length, amount: app.money(journalTotal) })}
        </p>
      {/if}
    </section>
  {:else}
    <section class="rise overflow-hidden rounded-card border border-line bg-card shadow-sm">
      {#if history === null}
        <SkeletonRows rows={8} cols={5} />
      {:else}
        <div class="overflow-x-auto">
          <table class="data-table table-fixed" style="min-width: {384 + history.years.length * 176}px">
            <colgroup>
              <col class="w-28" />
              <col class="w-64" />
              {#each history.years as y (y)}<col class="w-44" />{/each}
              <col />
            </colgroup>
            <thead>
              <tr>
                <th class="sticky left-0 z-[2] bg-card pl-6">{t('history.col_unit')}</th>
                <th>{t('history.col_owner')}</th>
                {#each history.years as y (y)}<th class="tabular-nums">{y}</th>{/each}
                <th></th>
              </tr>
            </thead>
            <tbody>
              {#each shownHistory as r, i (r.unitId)}
                {@const prev = shownHistory[i - 1]}
                {#if !prev || prev.categoryName !== r.categoryName || (r.groupByBlock && prev.block !== r.block)}
                  <tr class="block-row">
                    <td colspan={3 + history.years.length} class="py-2 pl-6 text-xs">
                      <span class="sticky left-6 flex items-baseline gap-2">
                        <span class="font-medium text-fg">{r.categoryName}</span>
                        {#if r.groupByBlock}
                          <span class="text-fg-2">{r.block ? t('units.block_title', { block: r.block }) : t('units.no_block')}</span>
                        {/if}
                      </span>
                    </td>
                  </tr>
                {/if}
                <tr>
                  <td class="sticky left-0 z-[1] bg-card pl-6">
                    <button class="font-medium hover:underline" onclick={() => openUnit(r.unitId)}>{r.code}</button>
                  </td>
                  <td class="truncate text-fg-2">{r.ownerName ?? '—'}</td>
                  {#each r.cells as c (c.year)}
                    <td
                      title={[
                        t('history.cell', { status: statusLabel(c.status), paid: app.money(c.paid), due: app.money(c.due) }),
                        ...c.dates.map((d) => formatDate(d, i18n.locale)),
                      ].join('\n')}
                    >
                      {#if c.status === 'exempt'}
                        <span class="text-fg-3">—</span>
                      {:else}
                        <span class="flex items-center gap-2">
                          <StatusBadge status={c.status} compact />
                          {#if c.dates.length}
                            <span class="text-xs text-fg-3 tabular-nums">{formatDate(c.dates[c.dates.length - 1], i18n.locale)}</span>
                          {/if}
                        </span>
                      {/if}
                    </td>
                  {/each}
                  <td></td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {/if}
    </section>
  {/if}
{/key}

<UnitSheet bind:open={unitSheetOpen} unitId={sheetUnit} />

<Sheet bind:open={ownerSheetOpen} title={sheetOwner?.fullName ?? ''} subtitle={t('sheet.year', { year: app.year })}>
  {#if sheetOwner}
    <dl class="grid grid-cols-3 gap-3">
      {#each [['sheet.due', sheetOwner.due], ['sheet.paid', sheetOwner.paid], ['sheet.arrears', sheetOwner.arrears]] as const as [label, value] (label)}
        <div class="rounded-control border border-line px-3 py-2.5">
          <dt class="text-xs text-fg-2">{t(label)}</dt>
          <dd class="mt-1 text-sm font-medium tabular-nums">{app.money(value)}</dd>
        </div>
      {/each}
    </dl>
    <h3 class="mt-6 text-sm font-medium text-fg">{t('sheet.units')}</h3>
    <ul class="mt-2 divide-y divide-line">
      {#each ownerUnits as u (u.unitId)}
        <li>
          <button
            class="row flex w-full items-center justify-between gap-3 rounded-control px-2 py-2.5 text-left hover:bg-raised"
            onclick={() => openUnit(u.unitId)}
          >
            <span class="font-mono text-sm">{u.code}</span>
            <span class="flex items-center gap-3">
              {#if u.remaining > 0}<span class="text-xs text-fg-3 tabular-nums"
                  >{t('income.remaining', { amount: app.money(u.remaining) })}</span
                >{/if}
              <StatusBadge status={u.status} compact />
            </span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</Sheet>

<VoidDialog bind:open={voidOpen} payment={voiding} />

<style>
  .row {
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .card {
    transition:
      border-color var(--dur-fast) var(--ease-out),
      background-color var(--dur-fast) var(--ease-out);
  }
  .card:hover {
    border-color: var(--line-strong);
    background: var(--raised);
  }
  .search:focus-visible {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
