<script lang="ts">
  let { label, value = $bindable(), type = 'date', max }: { label: string; value: string; type?: 'date' | 'month'; max?: string } = $props()
  const id = $props.id()
</script>

<div class="flex flex-col gap-1.5">
  <label for={id} class="text-[13px] font-medium text-fg-2">{label}</label>
  <input {id} {type} {max} bind:value class="date h-9 rounded-control border border-line-strong bg-card px-3 font-mono text-sm text-fg" />
</div>

<style>
  .date:focus-visible {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
