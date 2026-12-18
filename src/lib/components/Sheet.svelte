<script lang="ts">
  import { X } from '@lucide/svelte'
  import type { Snippet } from 'svelte'
  import { t } from '../i18n/index.svelte'

  // Side panel sliding in from the right; same native <dialog> mechanics as Dialog.
  interface Props {
    open: boolean
    title: string
    subtitle?: string
    children: Snippet
    footer?: Snippet
    onclose?: () => void
  }
  let { open = $bindable(), title, subtitle, children, footer, onclose }: Props = $props()

  let el: HTMLDialogElement

  $effect(() => {
    if (open && !el.open) el.showModal()
    if (!open && el.open) el.close()
  })

  function close() {
    open = false
    onclose?.()
  }
</script>

<dialog
  bind:this={el}
  class="sheet m-0 ml-auto h-dvh max-h-dvh rounded-l-panel border-l border-line bg-card p-0 text-fg shadow-float"
  style="width: min(460px, calc(100vw - 32px))"
  aria-labelledby="sheet-title"
  onclose={() => open && close()}
  onclick={(e) => e.target === el && close()}
>
  {#if open}
    <div class="flex h-full flex-col">
      <header class="flex items-start justify-between gap-4 border-b border-line px-6 pt-5 pb-4">
        <div class="min-w-0">
          <h2 id="sheet-title" class="truncate text-[15px] font-medium">{title}</h2>
          {#if subtitle}<p class="mt-0.5 truncate text-sm text-fg-2">{subtitle}</p>{/if}
        </div>
        <button
          class="close -mr-2 grid size-8 shrink-0 place-items-center rounded-control text-fg-3 hover:bg-raised hover:text-fg"
          aria-label={t('common.close')}
          onclick={close}
        >
          <X size={16} strokeWidth={1.5} />
        </button>
      </header>
      <div class="min-h-0 flex-1 overflow-y-auto overscroll-contain px-6 py-5">{@render children()}</div>
      {#if footer}
        <footer class="flex items-center justify-end gap-2 border-t border-line px-6 py-3.5">{@render footer()}</footer>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  .sheet[open] {
    animation: sheet-in var(--dur-enter) var(--ease-out);
  }
  .sheet::backdrop {
    background: rgb(0 0 0 / 0.24);
    animation: fade var(--dur-enter) var(--ease-out);
  }
  .close {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  @keyframes sheet-in {
    from {
      opacity: 0;
      transform: translateX(24px);
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
</style>
