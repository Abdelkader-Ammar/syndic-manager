<script lang="ts">
  import type { BillHistory } from '../api'
  import { monthName } from '../format'
  import { i18n, t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'

  // The latest bills of each kind; an unusually high one stands out by its colour.
  let { bills }: { bills: BillHistory[] } = $props()

  const HEIGHT = 64
</script>

<section class="rounded-card border border-line bg-card shadow-sm">
  <h2 class="px-5 pt-4 pb-3 text-[15px] font-medium text-fg">{t('bills.title')}</h2>
  {#each bills as b (b.typeId)}
    {@const max = Math.max(...b.bills.map((x) => x.amount))}
    <div class="border-t border-line px-5 py-4">
      <h3 class="flex items-center gap-2 text-sm font-medium text-fg">
        <span class="size-2.5 shrink-0 rounded-full" style="background:{b.color}"></span>
        <span class="truncate">{b.name}</span>
      </h3>
      <ul class="mt-3 flex gap-2">
        {#each b.bills as x, i (i)}
          <li class="flex max-w-14 min-w-0 flex-1 flex-col items-center text-xs">
            <span class="mt-auto pb-1 tabular-nums {x.high ? 'font-medium text-neg' : 'text-fg-2'}">{app.moneyShort(x.amount, false)}</span>
            <span class="w-full rounded-t-[4px] {x.high ? 'bg-neg' : 'bg-accent'}" style="height:{Math.max((x.amount / max) * HEIGHT, 2)}px"
            ></span>
            <span class="pt-1 text-fg-3">{monthName(x.month, i18n.locale, 'short')}</span>
            {#if x.high}<span class="sr-only">{t('bills.high')}</span>{/if}
          </li>
        {/each}
      </ul>
    </div>
  {:else}
    <p class="border-t border-line px-5 py-8 text-center text-sm text-fg-3">{t('bills.empty')}</p>
  {/each}
</section>
