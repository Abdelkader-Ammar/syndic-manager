<script lang="ts">
  import type { Snippet } from 'svelte'
  import type { HTMLButtonAttributes } from 'svelte/elements'

  interface Props extends HTMLButtonAttributes {
    variant?: 'primary' | 'secondary' | 'ghost'
    size?: 'sm' | 'md'
    children: Snippet
  }
  let { variant = 'secondary', size = 'md', children, class: cls = '', ...rest }: Props = $props()
</script>

<button
  {...rest}
  class="btn inline-flex items-center justify-center gap-2 rounded-control font-medium whitespace-nowrap select-none
    {size === 'sm' ? 'h-8 px-3 text-[13px]' : 'h-9 px-4 text-sm'}
    {variant === 'primary' ? 'bg-accent text-on-accent shadow-sm' : ''}
    {variant === 'secondary' ? 'bg-card text-fg border border-line-strong shadow-sm hover:bg-raised' : ''}
    {variant === 'ghost' ? 'text-fg-2 hover:bg-raised hover:text-fg' : ''}
    {cls}"
>
  {@render children()}
</button>

<style>
  .btn {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      filter var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }
  .btn:active:not(:disabled) {
    transform: scale(0.98);
  }
  .btn:hover:not(:disabled).bg-accent {
    filter: brightness(0.94);
  }
  .btn:disabled {
    opacity: 0.45;
    cursor: not-allowed;
  }
</style>
