<script lang="ts">
  import { app } from '../stores/app.svelte'
  import CountUp from './CountUp.svelte'
  import Skeleton from './Skeleton.svelte'

  // `amount` (millimes) counts up to its value; `value` is shown as is.
  let {
    label,
    value = '—',
    amount = null,
    meta = '',
    loading = false,
    index = 0,
  }: { label: string; value?: string; amount?: number | null; meta?: string; loading?: boolean; index?: number } = $props()
</script>

<div class="rise rounded-card border border-line bg-card px-5 py-4 shadow-sm" style="--i: {index}" aria-busy={loading}>
  <div class="truncate text-[13px] text-fg-2">{label}</div>
  <div class="mt-2 flex h-7 items-center text-[28px] leading-none font-medium text-fg">
    {#if loading}<Skeleton class="h-5 w-24" />{:else if amount !== null}<CountUp
        value={amount}
        format={(n) => app.moneyShort(n)}
        step={1000}
      />{:else}{value}{/if}
  </div>
  {#if meta}<div class="mt-2 truncate text-xs text-fg-3">{meta}</div>{/if}
</div>
