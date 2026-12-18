<script lang="ts" generics="T extends string">
  interface Props {
    options: { value: T; label: string }[]
    value: T
    label: string
    disabled?: boolean
    onchange?: (v: T) => void
  }
  let { options, value = $bindable(), label, disabled = false, onchange }: Props = $props()
</script>

<div role="radiogroup" aria-label={label} class="inline-flex h-9 items-center gap-0.5 rounded-control bg-raised p-0.5">
  {#each options as o (o.value)}
    <button
      role="radio"
      aria-checked={value === o.value}
      {disabled}
      class="seg h-8 rounded-[6px] px-3 text-[13px] disabled:cursor-not-allowed disabled:opacity-60
        {value === o.value ? 'on bg-card font-medium text-fg' : 'text-fg-2 hover:text-fg'}"
      onclick={() => {
        value = o.value
        onchange?.(o.value)
      }}
    >
      {o.label}
    </button>
  {/each}
</div>

<style>
  .seg {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .seg.on {
    box-shadow:
      0 0 0 1px var(--line),
      var(--shadow-sm);
  }
</style>
