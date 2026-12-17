<script lang="ts">
  import { Tween } from 'svelte/motion'
  import type { Status, YearSummary } from '../api'
  import { i18n, t } from '../i18n/index.svelte'
  import { STATUS_COLOR, statusLabel } from '../labels'
  import { dur, ease } from '../motion'
  import CountUp from './CountUp.svelte'

  let { summary }: { summary: YearSummary } = $props()

  const SIZE = 152
  const STROKE = 16
  const R = (SIZE - STROKE) / 2
  const C = 2 * Math.PI * R
  const GAP = 2

  const parts = $derived<{ status: Status; n: number }[]>([
    { status: 'paid', n: summary.unitsPaid },
    { status: 'partial', n: summary.unitsPartial },
    { status: 'unpaid', n: summary.unitsUnpaid },
    { status: 'exempt', n: summary.unitsExempt },
  ])
  const total = $derived(parts.reduce((s, p) => s + p.n, 0))
  const visible = $derived(parts.filter((p) => p.n > 0))

  // The ring sweeps in from the top: every segment grows with `sweep` (0 → 1).
  const sweep = new Tween(0, { duration: dur(900), easing: ease })
  $effect(() => {
    void summary
    sweep.set(0, { duration: 0 }).then(() => (sweep.target = 1))
  })

  const arcs = $derived.by(() => {
    let start = 0
    const gap = visible.length > 1 ? GAP : 0
    const k = sweep.current
    return visible.map((p) => {
      const len = (p.n / total) * C
      const arc = { ...p, dash: `${Math.max((len - gap) * k, 0)} ${C}`, offset: -start * k }
      start += len
      return arc
    })
  })

  let hover = $state<Status | null>(null)
  const pct = (n: number) =>
    new Intl.NumberFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', { style: 'percent', maximumFractionDigits: 0 }).format(total ? n / total : 0)
</script>

<div class="flex flex-wrap items-center gap-x-8 gap-y-5">
  <div class="relative shrink-0" style="width: {SIZE}px; height: {SIZE}px">
    <svg width={SIZE} height={SIZE} viewBox="0 0 {SIZE} {SIZE}" class="-rotate-90" aria-hidden="true">
      <circle cx={SIZE / 2} cy={SIZE / 2} r={R} fill="none" stroke="var(--raised)" stroke-width={STROKE} />
      {#each arcs as a (a.status)}
        <circle
          cx={SIZE / 2}
          cy={SIZE / 2}
          r={R}
          fill="none"
          stroke={STATUS_COLOR[a.status]}
          stroke-width={STROKE}
          stroke-dasharray={a.dash}
          stroke-dashoffset={a.offset}
          opacity={hover && hover !== a.status ? 0.35 : 1}
          class="transition-opacity duration-150"
        />
      {/each}
    </svg>
    <div class="absolute inset-0 grid place-content-center text-center">
      <div class="text-[26px] leading-none font-medium text-fg">
        <CountUp value={summary.unitsPaid} /><span class="text-[15px] font-normal text-fg-3">&nbsp;/&nbsp;{total}</span>
      </div>
      <div class="mt-1.5 text-xs text-fg-3">{t('overview.status_center')}</div>
    </div>
  </div>

  <ul class="min-w-40 flex-1 space-y-1" aria-label={t('overview.status_title')}>
    {#each visible as p (p.status)}
      <li
        class="flex h-8 items-center gap-2.5 rounded-control px-2 text-sm transition-colors duration-150 hover:bg-raised"
        onpointerenter={() => (hover = p.status)}
        onpointerleave={() => (hover = null)}
      >
        <span class="size-2.5 shrink-0 rounded-full" style="background: {STATUS_COLOR[p.status]}"></span>
        <span class="flex-1 truncate text-fg-2">{statusLabel(p.status)}</span>
        <span class="font-medium text-fg"><CountUp value={p.n} /></span>
        <span class="w-10 text-right text-xs tabular-nums text-fg-3">{pct(p.n)}</span>
      </li>
    {/each}
  </ul>
</div>
