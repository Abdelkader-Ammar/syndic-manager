<script lang="ts">
  import { monthName } from '../format'
  import { i18n, t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'

  // Money in and money out, side by side for each month.
  let { year, income, expenses }: { year: number; income: number[]; expenses: number[] } = $props()

  const MIN_H = 248
  const PAD = { top: 12, right: 8, bottom: 28, left: 64 }

  let width = $state(640)
  let height = $state(MIN_H)
  let active = $state<number | null>(null)

  function niceStep(max: number) {
    const raw = max / 4
    const mag = 10 ** Math.floor(Math.log10(raw))
    return [1, 2, 2.5, 5, 10].map((f) => f * mag).find((s) => s >= raw)!
  }
  const max = $derived(Math.max(...income, ...expenses, 1000))
  const step = $derived(niceStep(max))
  const top = $derived(Math.ceil(max / step) * step)
  const ticks = $derived(Array.from({ length: Math.round(top / step) + 1 }, (_, i) => i * step))

  const h = $derived(Math.max(height, MIN_H))
  const slot = $derived(Math.max(width - PAD.left - PAD.right, 120) / 12)
  const bar = $derived(Math.min(slot * 0.34, 20))
  const base = $derived(h - PAD.bottom)
  const y = (v: number) => base - (v / top) * (base - PAD.top)
  const center = (i: number) => PAD.left + slot * (i + 0.5)

  /** A bar with its two top corners rounded. */
  function shape(x: number, v: number) {
    const r = Math.min(3, base - y(v))
    return `M${x},${base}V${y(v) + r}q0,${-r} ${r},${-r}h${bar - 2 * r}q${r},0 ${r},${r}V${base}Z`
  }

  function onMove(e: PointerEvent) {
    const box = (e.currentTarget as SVGElement).getBoundingClientRect()
    const x = ((e.clientX - box.left) / box.width) * width - PAD.left
    active = x < 0 ? null : Math.min(11, Math.floor(x / slot))
  }
  function onKey(e: KeyboardEvent) {
    if (e.key === 'ArrowRight') active = Math.min(11, (active ?? -1) + 1)
    else if (e.key === 'ArrowLeft') active = Math.max(0, (active ?? 12) - 1)
    else if (e.key === 'Escape') active = null
    else return
    e.preventDefault()
  }

  const describe = (i: number) =>
    `${monthName(i + 1, i18n.locale)}: ${t('nav.income')} ${app.moneyShort(income[i])}, ${t('nav.expenses')} ${app.moneyShort(expenses[i])}`
  const series = $derived([
    { label: t('nav.income'), values: income, color: 'var(--accent)' },
    { label: t('nav.expenses'), values: expenses, color: 'var(--out)' },
  ])
</script>

<!-- Fills the height its card gives it; the svg is absolutely placed so it never drives that height. -->
<div class="relative h-full min-h-[248px]" bind:clientWidth={width} bind:clientHeight={height}>
  <!-- Focusable so the months can be stepped through with the arrow keys. -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <svg
    {width}
    height={h}
    viewBox="0 0 {width} {h}"
    role="img"
    aria-label={active === null ? `${t('overview.chart_title')} ${year}` : describe(active)}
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
    {#if active !== null}
      <rect x={center(active) - slot / 2} y={PAD.top} width={slot} height={base - PAD.top} rx="4" fill="var(--accent-soft)" />
    {/if}
    {#key `${year}:${income.join()}:${expenses.join()}`}
      {#each { length: 12 } as _, i (i)}
        <g class="grow" style="--i:{i}; transform-origin: 0 {base}px">
          {#each series as s, k (k)}
            {#if s.values[i] > 0}<path d={shape(center(i) + (k ? 1 : -1 - bar), s.values[i])} fill={s.color} />{/if}
          {/each}
        </g>
      {/each}
    {/key}
    {#each { length: 12 } as _, i (i)}
      <text x={center(i)} y={h - 8} text-anchor="middle" class="text-[11px] {active === i ? 'fill-fg' : 'fill-fg-3'}"
        >{monthName(i + 1, i18n.locale, 'short')}</text
      >
    {/each}
  </svg>

  {#if active !== null}
    <div
      class="pointer-events-none absolute top-2 z-10 min-w-44 rounded-control border border-line bg-card px-3 py-2 text-xs shadow-float"
      style="left: {center(active)}px; transform: translateX({active > 7 ? `calc(-100% - ${slot / 2 + 4}px)` : `${slot / 2 + 4}px`})"
    >
      <div class="mb-1.5 text-fg-2 first-letter:uppercase">{monthName(active + 1, i18n.locale)} {year}</div>
      {#each series as s (s.label)}
        <div class="mt-1 flex items-center gap-2">
          <span class="size-2 rounded-[2px]" style="background:{s.color}"></span>
          <span class="text-fg-2">{s.label}</span>
          <span class="ml-auto pl-4 font-medium tabular-nums text-fg">{app.moneyShort(s.values[active])}</span>
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .grow {
    animation: grow 500ms var(--ease-out) both;
    animation-delay: calc(var(--i) * 25ms);
  }
  @keyframes grow {
    from {
      transform: scaleY(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .grow {
      animation: none;
    }
  }
</style>
