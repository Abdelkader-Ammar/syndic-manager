<script lang="ts">
  import type { Component } from 'svelte'

  interface Props {
    icon: Component
    label: string
    tone?: 'neutral' | 'danger'
    disabled?: boolean
    onclick?: (e: MouseEvent) => void
  }
  let { icon: Icon, label, tone = 'neutral', disabled = false, onclick }: Props = $props()
</script>

<button
  class="ib grid size-8 place-items-center rounded-control text-fg-3 hover:bg-raised disabled:pointer-events-none disabled:opacity-40 {tone ===
  'danger'
    ? 'hover:text-neg'
    : 'hover:text-fg'}"
  aria-label={label}
  title={label}
  {disabled}
  {onclick}
>
  <Icon size={16} strokeWidth={1.5} />
</button>

<style>
  .ib {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
</style>
