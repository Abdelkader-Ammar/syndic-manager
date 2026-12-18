<script lang="ts">
  import { X } from '@lucide/svelte'
  import type { Snippet } from 'svelte'
  import { t } from '../i18n/index.svelte'

  interface Props {
    open: boolean
    title: string
    description?: string
    width?: number
    /** Body without padding that fills a fixed-height dialog (document preview). */
    flush?: boolean
    children: Snippet
    footer?: Snippet
    onclose?: () => void
  }
  let { open = $bindable(), title, description, width = 480, flush = false, children, footer, onclose }: Props = $props()

  let el: HTMLDialogElement

  // Native <dialog>: focus trap, Escape and top layer come for free.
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
  class="dialog m-auto max-h-[85vh] rounded-panel border border-line bg-card p-0 text-fg shadow-float"
  style="width: min({width}px, calc(100vw - 32px)){flush ? '; height: 88vh; max-height: 88vh' : ''}"
  aria-labelledby="dialog-title"
  onclose={() => open && close()}
  onclick={(e) => e.target === el && close()}
>
  {#if open}
    <div class="flex flex-col {flush ? 'h-full' : 'max-h-[85vh]'}">
      <header class="flex items-start justify-between gap-4 border-b border-line px-6 pt-5 pb-4">
        <div>
          <h2 id="dialog-title" class="text-[15px] font-medium">{title}</h2>
          {#if description}<p class="mt-0.5 text-sm text-fg-2">{description}</p>{/if}
        </div>
        <button
          class="close -mr-2 grid size-8 place-items-center rounded-control text-fg-3 hover:bg-raised hover:text-fg"
          aria-label={t('common.close')}
          onclick={close}
        >
          <X size={16} strokeWidth={1.5} />
        </button>
      </header>
      <div class="min-h-0 {flush ? 'flex-1' : 'overflow-y-auto overscroll-contain px-6 py-5'}">{@render children()}</div>
      {#if footer}
        <footer class="flex items-center justify-end gap-2 border-t border-line px-6 py-3.5">{@render footer()}</footer>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  .dialog[open] {
    animation: dialog-in var(--dur-enter) var(--ease-out);
  }
  .dialog::backdrop {
    background: rgb(0 0 0 / 0.32);
    animation: fade var(--dur-enter) var(--ease-out);
  }
  .close {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  @keyframes dialog-in {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.98);
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
</style>
