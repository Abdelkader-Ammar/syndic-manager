<script lang="ts">
  import type { HTMLInputAttributes } from 'svelte/elements'

  interface Props extends HTMLInputAttributes {
    label: string
    hint?: string
    value: string
    mono?: boolean
  }
  let { label, hint, value = $bindable(), mono = false, id, ...rest }: Props = $props()
  const autoId = `f-${Math.random().toString(36).slice(2, 8)}`
  const fieldId = $derived(id ?? autoId)
</script>

<div class="flex flex-col gap-1.5">
  <label for={fieldId} class="text-[13px] font-medium text-fg-2">{label}</label>
  <input
    id={fieldId}
    name={fieldId}
    autocomplete="off"
    spellcheck={mono || rest.type === 'email' ? false : undefined}
    bind:value
    {...rest}
    class="input h-9 rounded-control border border-line-strong bg-card px-3 text-sm text-fg placeholder:text-fg-3
      {mono ? 'font-mono tabular-nums' : ''}"
  />
  {#if hint}<p class="text-xs text-fg-3">{hint}</p>{/if}
</div>

<style>
  .input {
    transition: border-color var(--dur-fast) var(--ease-out);
  }
  .input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
