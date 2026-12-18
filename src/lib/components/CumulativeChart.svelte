<script lang="ts">
  import { i18n, t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'

  let {
    year,
    monthly,
    due,
    previous = null,
  }: { year: number; monthly: number[]; due: number; previous?: { year: number; due: number; monthly: number[] } | null } = $props()

  const MIN_H = 248
  const PAD = { top: 20, right: 16, bottom: 28, left: 64 }

  let width = $state(640)
  let H = $state(MIN_H)
  let active = $state<number | null>(null)

  const cumulate = (m: number[]) => m.reduce<number[]>((acc, v, i) => (acc.push((acc[i - 1] ?? 0) + v), acc), [])

  /** Months that have happened: the whole year in the past, up to this month for the current one. */
  const lastMonth = $derived.by(() => {
    const now = new Date()
    if (year < now.getFullYear()) return 11
    if (year > now.getFullYear()) return -1
    return now.getMonth()
  })
  const current = $derived(cumulate(monthly).slice(0, lastMonth + 1))
  const prev = $derived(previous ? cumulate(previous.monthly) : null)

  function niceStep(max: number) {
    const raw = max / 4
    const mag = 10 ** Math.floor(Math.log10(raw))
    return ([1, 2, 2.5, 5, 10].map((f) => f * mag).find((s) => s >= raw) ?? 10 * mag) as number
  }
  const step = $derived(niceStep(Math.max(due, ...(prev ?? [0]), ...current, 1000)))
  const yMax = $derived(Math.ceil(Math.max(due, ...(prev ?? [0]), ...current, 1000) / step) * step)
  const ticks = $derived(Array.from({ length: Math.round(yMax / step) + 1 }, (_, i) => i * step))

  const plotW = $derived(Math.max(width - PAD.left - PAD.right, 10))
  const h = $derived(Math.max(H, MIN_H))
  const plotH = $derived(h - PAD.top - PAD.bottom)
  const x = (i: number) => PAD.left + (i / 11) * plotW
  const y = (v: number) => PAD.top + plotH - (v / yMax) * plotH

  const line = (vals: number[]) => vals.map((v, i) => `${i ? 'L' : 'M'}${x(i).toFixed(1)},${y(v).toFixed(1)}`).join('')
  const area = (vals: number[]) => (vals.length ? `${line(vals)}L${x(vals.length - 1).toFixed(1)},${y(0)}L${x(0)},${y(0)}Z` : '')

  const monthNames = $derived(
    Array.from({ length: 12 }, (_, m) =>
      new Intl.DateTimeFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', { month: 'short' }).format(new Date(2000, m, 1)).replace('.', ''),
    ),
  )
  const monthLong = (m: number) =>
    new Intl.DateTimeFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', { month: 'long', year: 'numeric' }).format(new Date(year, m, 1))
  const dense = $derived(width < 520)

  function onMove(e: PointerEvent) {
    const box = (e.currentTarget as SVGElement).getBoundingClientRect()
    const px = ((e.clientX - box.left) / box.width) * width
    active = Math.min(11, Math.max(0, Math.round(((px - PAD.left) / plotW) * 11)))
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === 'ArrowRight') active = Math.min(11, (active ?? -1) + 1)
    else if (e.key === 'ArrowLeft') active = Math.max(0, (active ?? 12) - 1)
    else if (e.key === 'Escape') active = null
    else return
    e.preventDefault()
  }

  const summary = $derived(
    `${t('overview.chart_title')} ${year}: ${app.moneyShort(current.at(-1) ?? 0)} / ${app.moneyShort(due)}` +
      (prev && previous ? `; ${previous.year}: ${app.moneyShort(prev[11])}` : ''),
  )
</script>

<!-- Fills the height its card gives it; the svg is absolutely placed so it never drives that height. -->
<div class="relative h-full min-h-[248px]" bind:clientWidth={width} bind:clientHeight={H}>
  <!-- Focusable so the months can be stepped through with the arrow keys; the label carries the totals. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <svg
    {width}
    height={h}
    viewBox="0 0 {width} {h}"
    role="img"
    aria-label={summary}
    tabindex="0"
    class="absolute inset-0 block touch-none outline-none select-none focus-visible:rounded-[4px] focus-visible:ring-2 focus-visible:ring-accent/40"
    onpointermove={onMove}
    onpointerleave={() => (active = null)}
    onkeydown={onKey}
    onblur={() => (active = null)}
  >
    {#each ticks as tick (tick)}
      <line x1={PAD.left} x2={width - PAD.right} y1={y(tick)} y2={y(tick)} stroke="var(--line)" />
      <text x={PAD.left - 12} y={y(tick)} dy="0.32em" text-anchor="end" class="fill-fg-3 text-[11px] tabular-nums"
        >{app.moneyShort(tick, false)}</text
      >
    {/each}
    {#each monthNames as name, m (m)}
      {#if !dense || m % 2 === 0}
        <text x={x(m)} y={h - 8} text-anchor="middle" class="fill-fg-3 text-[11px] {active === m ? 'fill-fg' : ''}">{name}</text>
      {/if}
    {/each}

    {#if due > 0}
      <line x1={PAD.left} x2={width - PAD.right} y1={y(due)} y2={y(due)} stroke="var(--fg-3)" stroke-dasharray="4 4" />
      <text x={width - PAD.right} y={y(due) - 8} text-anchor="end" class="fill-fg-2 text-[11px]">
        {t('overview.chart_due', { amount: app.moneyShort(due) })}
      </text>
    {/if}

    <!-- Replayed when the year or the figures change: lines draw from January, then the area and end dot fade in. -->
    {#key `${year}:${monthly.join(',')}`}
      {#if prev}
        <path
          d={line(prev)}
          pathLength="1"
          class="draw"
          fill="none"
          stroke="var(--fg-3)"
          stroke-opacity="0.45"
          stroke-width="2"
          stroke-linejoin="round"
          stroke-linecap="round"
        />
      {/if}
      {#if current.length}
        <path d={area(current)} class="fade" style="animation-delay: 450ms" fill="var(--accent)" fill-opacity="0.1" />
        <path
          d={line(current)}
          pathLength="1"
          class="draw"
          fill="none"
          stroke="var(--accent)"
          stroke-width="2"
          stroke-linejoin="round"
          stroke-linecap="round"
        />
        {#if active === null}
          <circle
            cx={x(current.length - 1)}
            cy={y(current.at(-1) ?? 0)}
            r="4"
            class="fade"
            style="animation-delay: 800ms"
            fill="var(--accent)"
            stroke="var(--card)"
            stroke-width="2"
          />
        {/if}
      {/if}
    {/key}

    {#if active !== null}
      <line x1={x(active)} x2={x(active)} y1={PAD.top} y2={PAD.top + plotH} stroke="var(--line-strong)" />
      {#if prev}<circle cx={x(active)} cy={y(prev[active])} r="4" fill="var(--fg-3)" stroke="var(--card)" stroke-width="2" />{/if}
      {#if active < current.length}<circle
          cx={x(active)}
          cy={y(current[active])}
          r="4"
          fill="var(--accent)"
          stroke="var(--card)"
          stroke-width="2"
        />{/if}
    {/if}
  </svg>

  {#if active !== null}
    <div
      class="pointer-events-none absolute top-2 z-10 min-w-44 rounded-control border border-line bg-card px-3 py-2 text-xs shadow-float"
      style="left: {x(active)}px; transform: translateX({active > 7 ? 'calc(-100% - 12px)' : '12px'})"
    >
      <div class="mb-1.5 text-fg-2 first-letter:uppercase">{monthLong(active)}</div>
      <div class="flex items-center gap-2">
        <span class="h-0.5 w-3 rounded-full bg-accent"></span>
        <span class="text-fg-2">{year}</span>
        <span class="ml-auto font-medium tabular-nums text-fg">{active < current.length ? app.moneyShort(current[active]) : '—'}</span>
      </div>
      {#if prev && previous}
        <div class="mt-1 flex items-center gap-2">
          <span class="h-0.5 w-3 rounded-full bg-fg-3 opacity-60"></span>
          <span class="text-fg-2">{previous.year}</span>
          <span class="ml-auto tabular-nums text-fg">{app.moneyShort(prev[active])}</span>
        </div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .draw {
    stroke-dasharray: 1;
    stroke-dashoffset: 1;
    animation: draw 1s var(--ease-out) forwards;
  }
  .fade {
    animation: fade 400ms var(--ease-out) both;
  }
  @keyframes draw {
    to {
      stroke-dashoffset: 0;
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .draw {
      animation: none;
      stroke-dashoffset: 0;
    }
    .fade {
      animation: none;
    }
  }
</style>
