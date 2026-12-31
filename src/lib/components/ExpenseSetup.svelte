<script lang="ts">
  import { Plus, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import { flip } from 'svelte/animate'
  import { api, errorText, type ExpenseKind } from '../api'
  import { t, type Key } from '../i18n/index.svelte'
  import { EVERY, everyLabel, kindLabel } from '../labels'
  import { dur, ease } from '../motion'
  import { CATEGORY_COLORS } from '../palette'
  import { moved } from '../reorder'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import DragHandle from './DragHandle.svelte'
  import MoneyInput from './MoneyInput.svelte'

  // First use of Dépenses: the usual expenses of a residence, to keep, rename, put in order or leave
  // out, and the user's own.
  interface Line {
    id: number
    name: string
    kind: ExpenseKind
    color: string
    every: number
    amount: number | null
    on: boolean
    /** Added by the user: its kind can be chosen and it can be removed. */
    own: boolean
  }
  let nextId = 0
  const line = (key: Key, kind: ExpenseKind, color: string, every: number): Line => ({
    id: nextId++,
    name: t(key),
    kind,
    color,
    every,
    amount: null,
    on: true,
    own: false,
  })
  let lines = $state([
    line('expense.preset_guard', 'salary', '#C2621A', 1),
    line('expense.preset_cleaning', 'salary', '#7B4FA0', 1),
    line('expense.preset_power', 'bill', '#B7791F', 4),
    line('expense.preset_water', 'bill', '#0F6E7A', 3),
    line('expense.preset_garden', 'other', '#2F7D4F', 0),
    line('expense.preset_legal', 'other', '#B23A35', 0),
    line('expense.preset_supplies', 'other', '#8A5A44', 0),
    line('expense.preset_other', 'other', '#475569', 0),
  ])
  let busy = $state(false)
  let listEl: HTMLUListElement

  /** Salaries and regular payments have a usual amount; bills change every time. */
  const hasAmount = (l: Line) => l.kind === 'salary' || (l.kind === 'other' && l.every > 0)
  /** An added line left empty is ignored. */
  const kept = $derived(lines.filter((l) => l.on && !(l.own && !l.name.trim() && !l.amount)))

  async function add() {
    const { hex } = CATEGORY_COLORS[lines.length % CATEGORY_COLORS.length]
    lines.push({ id: nextId++, name: '', kind: 'other', color: hex, every: 1, amount: null, on: true, own: true })
    await tick()
    listEl.querySelector<HTMLInputElement>('li:last-child .name')?.focus()
  }

  async function start() {
    busy = true
    try {
      const startsOn = `${app.year}-${String(app.expenseMonth).padStart(2, '0')}`
      const inputs = kept.map((l) => ({
        name: l.name,
        kind: l.kind,
        color: l.color,
        every: l.every,
        amount: (hasAmount(l) && l.amount) || null,
        startsOn,
        active: true,
      }))
      await api.createExpenseTypes(inputs)
      await app.changed()
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<section class="mx-auto max-w-[860px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="px-6 pt-5 pb-4">
    <h2 class="text-[15px] font-medium text-fg">{t('expense.setup_title')}</h2>
    <p class="mt-0.5 text-sm text-fg-2">{t('expense.setup_text')}</p>
  </header>
  <ul bind:this={listEl}>
    {#each lines as l (l.id)}
      <li
        class="flex min-h-14 flex-wrap items-center gap-3 border-t border-line bg-card py-2 pr-6 pl-3"
        animate:flip={{ duration: dur(180), easing: ease }}
      >
        <DragHandle label={t('common.move', { name: l.name })} onmove={(from, to) => (lines = moved(lines, from, to))} />
        {#if l.own}
          <button
            class="remove -m-2 grid size-8 shrink-0 place-items-center rounded-control text-fg-3 hover:bg-raised hover:text-fg"
            aria-label="{t('common.delete')} {l.name}"
            title={t('common.delete')}
            onclick={() => (lines = lines.filter((x) => x.id !== l.id))}
          >
            <X size={16} strokeWidth={1.5} />
          </button>
        {:else}
          <input type="checkbox" class="size-4 shrink-0 accent-[var(--accent)]" aria-label={l.name} bind:checked={l.on} />
        {/if}
        <span class="size-2.5 shrink-0 rounded-full" style="background:{l.color}"></span>
        <input
          class="name h-9 min-w-40 flex-1 rounded-control border bg-transparent px-2 text-sm placeholder:text-fg-3 {l.own
            ? 'border-line-strong'
            : 'border-transparent hover:border-line-strong'} {l.on ? 'text-fg' : 'text-fg-3'}"
          aria-label={t('expense.name')}
          placeholder={t('expense.name')}
          autocomplete="off"
          disabled={!l.on}
          bind:value={l.name}
        />
        {#if l.on}
          {#if l.own}
            <div class="w-28 shrink-0">
              <select class="select" aria-label={t('expense.kind')} bind:value={l.kind}>
                {#each ['salary', 'bill', 'other'] as const as k (k)}<option value={k}>{kindLabel(k)}</option>{/each}
              </select>
            </div>
          {/if}
          {#if hasAmount(l)}
            <MoneyInput compact label={t('expense.usual_amount')} placeholder={t('payment.amount')} bind:value={l.amount} />
          {/if}
          <div class="ml-auto w-44 shrink-0">
            <select class="select" aria-label={t('expense.every')} bind:value={l.every}>
              {#each EVERY as n (n)}<option value={n}>{everyLabel(n)}</option>{/each}
            </select>
          </div>
        {/if}
      </li>
    {/each}
  </ul>
  <div class="border-t border-line px-6 py-3">
    <Button size="sm" onclick={add}><Plus size={16} strokeWidth={1.5} />{t('expense.setup_add')}</Button>
  </div>
  <footer class="flex items-center justify-between gap-4 border-t border-line px-6 py-3.5">
    <p class="text-[13px] text-fg-3">{t('expense.setup_later')}</p>
    <Button variant="primary" onclick={start} loading={busy} disabled={!kept.length}>{t('expense.setup_start')}</Button>
  </footer>
</section>

<style>
  .name {
    transition: border-color var(--dur-fast) var(--ease-out);
  }
  .name:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
  .remove {
    transition:
      background-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
</style>
