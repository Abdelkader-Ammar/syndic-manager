<script lang="ts">
  import type { Component, Snippet } from 'svelte'

  interface Props {
    icon: Component
    title: string
    text: string
    action?: Snippet
  }
  let { icon: Icon, title, text, action }: Props = $props()
</script>

<div class="flex flex-col items-center justify-center px-8 py-16 text-center">
  <div class="mb-4 grid size-10 place-items-center rounded-control border border-line bg-raised text-fg-3">
    <Icon size={18} strokeWidth={1.5} />
  </div>
  <h3 class="text-[15px] font-medium text-fg">{title}</h3>
  <p class="mt-1 max-w-sm text-sm text-fg-2">{text}</p>
  {#if action}<div class="mt-5">{@render action()}</div>{/if}
</div>
