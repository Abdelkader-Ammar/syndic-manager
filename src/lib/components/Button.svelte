<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { HTMLButtonAttributes } from 'svelte/elements'
  import Spinner from './Spinner.svelte'

  interface Props extends HTMLButtonAttributes {
    /** `danger` is for the confirm button of a destructive action. */
    variant?: 'primary' | 'secondary' | 'ghost' | 'danger'
    size?: 'sm' | 'md'
    /** Shows a spinner and blocks clicks while an action runs; the label stays so the width does not jump. */
    loading?: boolean
    children: Snippet
  }
  let { variant = 'secondary', size = 'md', loading = false, disabled, children, class: cls = '', ...rest }: Props = $props()
</script>

<button
  {...rest}
  disabled={disabled || loading}
  aria-busy={loading || undefined}
  class="btn inline-flex items-center justify-center gap-2 rounded-control font-medium whitespace-nowrap select-none
    {size === 'sm' ? 'h-8 px-3 text-[13px]' : 'h-9 px-4 text-sm'}
    {variant === 'primary' ? 'bg-accent text-on-accent shadow-sm' : ''}
    {variant === 'secondary' ? 'border border-line-strong bg-card text-fg shadow-sm hover:bg-raised' : ''}
    {variant === 'ghost' ? 'text-fg-2 hover:bg-raised hover:text-fg' : ''}
    {variant === 'danger' ? 'bg-neg text-white shadow-sm' : ''}
    {loading ? 'is-loading' : ''}
    {cls}"
>
  {#if loading}<Spinner size={14} />{/if}
  {@render children()}
</button>

<style>
  .btn {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }
  .btn:active:not(:disabled) {
    transform: scale(0.98);
  }
  .btn:hover:not(:disabled).bg-accent {
    background-color: color-mix(in oklch, var(--accent) 88%, black);
  }
  .btn:disabled:not(.is-loading) {
    opacity: 0.45;
    cursor: not-allowed;
  }
  .btn.is-loading {
    cursor: progress;
  }
  /* While loading, hide the button's own leading icon; the spinner takes its place. */
  .btn.is-loading :global(svg:not(.spinner):first-of-type) {
    display: none;
  }
</style>
