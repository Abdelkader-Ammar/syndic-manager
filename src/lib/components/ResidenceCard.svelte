<script lang="ts">
  import { Pencil } from '@lucide/svelte'
  import type { YearSummary } from '../api'
  import { t, tn } from '../i18n/index.svelte'
  import { statusLabel } from '../labels'
  import { archPath, cypressPath, doors, houses, LIGHTING, lights, shareOf, trees, VIEW, windows, type Light } from '../residence'
  import { app } from '../stores/app.svelte'
  import CountUp from './CountUp.svelte'
  import IconButton from './IconButton.svelte'

  const G = VIEW.ground

  // Head of Aperçu: the residence, lit up by the units that have paid, over the four key figures.
  let { summary: s }: { summary: YearSummary | null } = $props()

  /** Units that owe something this year. */
  const total = $derived(s ? s.unitsPaid + s.unitsPartial + s.unitsUnpaid : 0)
  const rate = $derived(s ? shareOf(s.unitsPaid, total, 100) : 0)
  const glow = $derived(s ? lights(s.unitsPaid, s.unitsPartial, s.unitsUnpaid) : windows.map((): Light => 'off'))
  const line = $derived.by(() => {
    if (!s) return ''
    if (!app.unitCount) return t('overview.no_units')
    if (!total) return t('overview.no_fees', { year: app.year })
    return tn('overview.up_to_date', s.unitsPaid, { total })
  })
  const legend = $derived(
    s
      ? [
          { light: 'full' as const, label: statusLabel('paid'), n: s.unitsPaid },
          { light: 'half' as const, label: statusLabel('partial'), n: s.unitsPartial },
          { light: 'off' as const, label: statusLabel('unpaid'), n: s.unitsUnpaid },
          ...(s.unitsExempt ? [{ light: null, label: statusLabel('exempt'), n: s.unitsExempt }] : []),
        ]
      : [],
  )
  const figures = $derived([
    { label: t('overview.collected'), amount: s?.collected },
    { label: t('overview.spent'), amount: s?.spent },
    { label: app.year < new Date().getFullYear() ? t('bank.year_end') : t('bank.title'), amount: s?.balance, bank: true },
    { label: t('overview.outstanding'), amount: s?.outstanding },
  ])

  // The windows light up one after the other the first time, all together afterwards.
  let settled = $state(false)
  $effect(() => {
    if (!s) return
    const timer = setTimeout(() => (settled = true), 1600)
    return () => clearTimeout(timer)
  })

  /** Whole amount with a full space between thousands: the narrow one closes up at this size. */
  const figure = (millimes: number) => app.moneyShort(millimes, false).replace(/\u202f/g, '\u00a0')
</script>

{#snippet pane(d: string, light: Light, delay = 0)}
  <path class="glass" {d} />
  <path class="lit {light}" {d} style="transition-delay: {delay}ms" />
{/snippet}

{#snippet cypress(x: number, height: number)}
  <path class="tree" d={cypressPath(x, height)} />
  <rect class="roof" x={x - 1.5} y={G - 9} width="3" height="9" />
{/snippet}

<section
  class="rise overflow-hidden rounded-card border border-line bg-card shadow-sm"
  aria-label={t('overview.status_title')}
  aria-busy={!s}
>
  <div class="grid gap-x-6 gap-y-8 px-6 pt-6 @3xl:grid-cols-[240px_minmax(0,1fr)]">
    <div class="flex min-h-[212px] flex-col">
      {#if s}
        <div class="font-figure text-[72px] leading-none font-medium tracking-[-0.01em] text-fg">
          {#if total}<CountUp value={rate} /><span class="ml-2 text-[32px] text-fg-3">%</span>{:else}—{/if}
        </div>
        <p class="mt-3 mb-5 text-[15px] text-fg">{line}</p>
        {#if total}
          <!-- Fills the rest of the column, down to the figures. -->
          <ul class="mt-auto flex flex-1 flex-col justify-end">
            {#each legend as l (l.label)}
              <li class="flex max-h-14 min-h-11 flex-1 items-center gap-3 border-t border-line">
                <svg viewBox="0 0 17 27" class="h-[27px] w-[17px] shrink-0" aria-hidden="true">
                  <g class="key">{@render pane(archPath(1, 1, 15, 25), l.light ?? 'off')}</g>
                  {#if !l.light}<path d="M3 23 14 6" stroke="var(--fg-3)" />{/if}
                </svg>
                <span class="flex-1 text-sm text-fg-2">{l.label}</span>
                <span class="font-figure text-xl font-medium text-fg"><CountUp value={l.n} /></span>
              </li>
            {/each}
          </ul>
        {/if}
      {/if}
    </div>
    <button
      class="block self-end rounded-t-control text-left"
      aria-label="{line}, {t('overview.open_income')}"
      onclick={() => app.navigate('recettes')}
    >
      <svg viewBox="0 0 {VIEW.width} {VIEW.height}" class="block h-auto w-full" aria-hidden="true">
        {@render cypress(trees[0].x, trees[0].height)}
        <path class="wall-far" d="M118,{G - 128}a34,34 0 0 1 68,0z" />
        <rect class="roof" x="151" y={G - 172} width="2" height="12" />
        {#each houses as h (h.x)}
          <rect class={h.wall === 'near' ? 'wall' : 'wall-far'} x={h.x} y={G - h.height} width={h.width} height={h.height} />
          <rect class="roof" x={h.x} y={G - h.height} width={h.width} height="4" />
        {/each}
        {#each doors as d (d.x)}
          <path class="door" d={archPath(d.x, G - d.height, d.width, d.height)} />
        {/each}
        {#each windows as w, i (i)}
          {@render pane(archPath(w.x, G - w.sill - w.height, w.width, w.height), glow[i], settled ? 0 : LIGHTING.indexOf(i) * 45)}
        {/each}
        {#each trees.slice(1) as c (c.x)}
          {@render cypress(c.x, c.height)}
        {/each}
        <path class="ground" d="M0,{G}H{VIEW.width}" />
      </svg>
    </button>
  </div>

  <dl class="grid grid-cols-2 gap-px border-t border-line bg-line @3xl:grid-cols-4">
    {#each figures as f (f.label)}
      <div class="bg-card px-6 py-5">
        <dt class="flex h-6 items-center justify-between gap-2 text-[13px] text-fg-2">
          <span class="truncate">{f.label}</span>
          {#if f.bank}<span class="-mr-2"><IconButton icon={Pencil} label={t('bank.update')} onclick={() => (app.bankOpen = true)} /></span
            >{/if}
        </dt>
        <dd class="mt-2 h-7 truncate font-figure text-[28px] leading-7 font-medium text-fg">
          {#if typeof f.amount === 'number'}
            <CountUp value={f.amount} format={figure} step={1000} /><span class="ml-1.5 font-sans text-xs font-normal text-fg-2"
              >{app.settings.currency_label ?? 'DT'}</span
            >
          {:else if s}—{/if}
        </dd>
      </div>
    {/each}
  </dl>
</section>

<style>
  .wall {
    fill: var(--wall);
  }
  .wall-far {
    fill: var(--wall-far);
  }
  .door {
    fill: var(--door);
  }
  .roof {
    fill: var(--roof);
  }
  .tree {
    fill: var(--tree);
  }
  .ground {
    stroke: var(--roof);
    stroke-width: 1.5;
  }
  .glass {
    fill: var(--window);
  }
  /* In the list the dark window has no wall behind it. */
  .key .glass {
    stroke: var(--fg-3);
  }
  .lit {
    fill: var(--accent);
    transition: opacity 260ms var(--ease-out);
  }
  .half {
    clip-path: inset(50% 0 0 0) fill-box;
  }
  .off {
    opacity: 0;
  }
  @media (prefers-reduced-motion: reduce) {
    .lit {
      transition: none;
    }
  }
</style>
