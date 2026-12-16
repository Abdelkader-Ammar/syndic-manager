<script lang="ts">
  import { t } from '../i18n/index.svelte'
  import Skeleton from './Skeleton.svelte'

  // Table-shaped loading state with a stable height, so the real rows do not shift the layout.
  let { rows = 5, cols = 4 }: { rows?: number; cols?: number } = $props()
  const widths = ['w-20', 'w-40', 'w-28', 'w-16', 'w-24', 'w-32']
</script>

<div role="status" aria-live="polite" aria-busy="true" class="divide-y divide-line">
  <span class="sr-only">{t('common.loading')}</span>
  {#each Array(rows) as _, r (r)}
    <div class="flex h-11 items-center gap-6 px-6">
      {#each Array(cols) as _, c (c)}
        <Skeleton class="h-3 {widths[(r + c) % widths.length]} {c === cols - 1 ? 'ml-auto' : ''}" />
      {/each}
    </div>
  {/each}
</div>
