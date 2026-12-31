<script lang="ts">
  import { GripVertical } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { dropIndex } from '../reorder'

  // Grip at the start of a list or table row: drag it, or use the up and down arrows, to change the order.
  interface Props {
    label: string
    /** Called for each place the row goes through. */
    onmove: (from: number, to: number) => void
    /** Called once the row is put down somewhere else. */
    ondone?: () => void
  }
  let { label, onmove, ondone }: Props = $props()

  let el: HTMLButtonElement
  let dragging = $state(false)

  const row = () => el.closest<HTMLElement>('li, tr')!
  const rows = () => [...row().parentElement!.children] as HTMLElement[]

  function start(e: PointerEvent) {
    if (e.button !== 0) return
    e.preventDefault()
    el.focus()
    dragging = true
    const first = rows().indexOf(row())

    function move(e: PointerEvent) {
      const list = rows()
      const from = list.indexOf(row())
      const y = e.clientY - row().parentElement!.getBoundingClientRect().top
      const to = dropIndex(
        list.map((r) => r.offsetHeight),
        from,
        y,
      )
      if (to !== from) onmove(from, to)
    }
    // On the window: the row changes place in the page while it is held.
    function stop() {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
      window.removeEventListener('pointercancel', stop)
      dragging = false
      if (rows().indexOf(row()) !== first) ondone?.()
    }
    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
    window.addEventListener('pointercancel', stop)
  }

  async function key(e: KeyboardEvent) {
    if (e.key !== 'ArrowUp' && e.key !== 'ArrowDown') return
    e.preventDefault()
    const from = rows().indexOf(row())
    const to = from + (e.key === 'ArrowUp' ? -1 : 1)
    if (to < 0 || to >= rows().length) return
    onmove(from, to)
    await tick()
    el.focus()
    ondone?.()
  }
</script>

<button
  bind:this={el}
  class="grip grid size-8 shrink-0 cursor-grab touch-none place-items-center rounded-control text-fg-3 hover:text-fg"
  class:dragging
  aria-label={label}
  title={label}
  onpointerdown={start}
  onkeydown={key}
>
  <GripVertical size={16} strokeWidth={1.5} />
</button>

<style>
  .grip {
    transition: color var(--dur-fast) var(--ease-out);
  }
  :global(body:has(.grip.dragging) *) {
    cursor: grabbing;
  }
  :global(:is(li, tr):has(.grip.dragging)) {
    position: relative;
    z-index: 1;
    background: var(--raised);
  }
</style>
