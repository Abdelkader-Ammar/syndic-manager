<script lang="ts">
  import Skeleton from './Skeleton.svelte'

  let { label, value, meta, loading = false }: { label: string; value: string; meta: string; loading?: boolean } = $props()
</script>

<div class="rounded-card border border-line bg-card px-5 py-4 shadow-sm" aria-busy={loading}>
  <div class="truncate text-[13px] text-fg-2">{label}</div>
  <div class="mt-2 flex h-[26px] items-center font-mono text-[26px] leading-none font-medium tabular-nums text-fg">
    {#if loading}<Skeleton class="h-5 w-24" />{:else}{value}{/if}
  </div>
  <div class="mt-2 truncate text-xs text-fg-3">{meta}</div>
</div>
