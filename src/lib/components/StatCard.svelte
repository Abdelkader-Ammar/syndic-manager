<script lang="ts">
  let { label, value, meta }: { label: string; value: string; meta: string } = $props()
</script>

<div class="rounded-card border border-line bg-card px-5 py-4 shadow-sm">
  <div class="text-[13px] text-fg-2">{label}</div>
  <div class="mt-2 font-mono text-[26px] leading-none font-medium tabular-nums text-fg">{value}</div>
  <div class="mt-2 text-xs text-fg-3">{meta}</div>
</div>
