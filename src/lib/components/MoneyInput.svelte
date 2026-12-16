<script lang="ts">
  import { parseMoney } from '../format'
  import { i18n, t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'

  interface Props {
    /** Millimes, or null when empty. */
    value: number | null
    label?: string
    placeholder?: string
    /** Called with the new value after a valid edit (blur or Enter). */
    oncommit?: (millimes: number) => void
    compact?: boolean
  }
  let { value = $bindable(), label, placeholder = '0', oncommit, compact = false }: Props = $props()

  const show = (v: number | null) => (v === null ? '' : app.money(v, false))
  // Re-render the value when the interface language changes (number format follows it).
  $effect(() => {
    void i18n.locale
    if (!focused) text = show(value)
  })
  let text = $state(show(value))
  let invalid = $state(false)
  let focused = $state(false)

  $effect(() => {
    if (!focused) text = show(value)
  })

  function commit() {
    focused = false
    if (text.trim() === '' && value === null) return
    const parsed = parseMoney(text)
    if (parsed === null) {
      invalid = true
      return
    }
    invalid = false
    text = show(parsed)
    if (parsed !== value) {
      value = parsed
      oncommit?.(parsed)
    }
  }
</script>

<div class="money relative {compact ? 'w-40' : ''}">
  <input
    bind:value={text}
    aria-label={label}
    aria-invalid={invalid}
    inputmode="decimal"
    {placeholder}
    onfocus={() => (focused = true)}
    onblur={commit}
    onkeydown={(e) => {
      if (e.key === 'Enter') e.currentTarget.blur()
      if (e.key === 'Escape') {
        text = show(value)
        invalid = false
        e.currentTarget.blur()
      }
    }}
    class="input h-9 w-full rounded-control border bg-card pr-11 pl-3 text-right font-mono text-sm tabular-nums text-fg placeholder:text-fg-3
      {invalid ? 'border-neg' : 'border-line-strong'}"
  />
  <span class="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2 text-xs text-fg-3">{app.settings.currency_label ?? 'DT'}</span>
  {#if invalid}<p class="mt-1 text-right text-xs text-neg">{t('common.invalid_amount')}</p>{/if}
</div>

<style>
  .input {
    transition: border-color var(--dur-fast) var(--ease-out), box-shadow var(--dur-fast) var(--ease-out);
  }
  .input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
