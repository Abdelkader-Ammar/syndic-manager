<script lang="ts">
  import { api, errorText, type ExpenseKind } from '../api'
  import { t, type Key } from '../i18n/index.svelte'
  import { EVERY, everyLabel } from '../labels'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import MoneyInput from './MoneyInput.svelte'

  // First use of Dépenses: the usual expenses of a residence, to keep or not.
  interface Line {
    name: string
    kind: ExpenseKind
    color: string
    every: number
    amount: number | null
    on: boolean
  }
  const line = (key: Key, kind: ExpenseKind, color: string, every: number): Line => ({
    name: t(key),
    kind,
    color,
    every,
    amount: null,
    on: true,
  })
  let lines = $state([
    line('expense.preset_guard', 'salary', '#C2621A', 1),
    line('expense.preset_cleaning', 'salary', '#7B4FA0', 1),
    line('expense.preset_power', 'bill', '#B7791F', 2),
    line('expense.preset_water', 'bill', '#0F6E7A', 3),
    line('expense.preset_garden', 'other', '#2F7D4F', 0),
    line('expense.preset_legal', 'other', '#B23A35', 0),
    line('expense.preset_supplies', 'other', '#8A5A44', 0),
    line('expense.preset_other', 'other', '#475569', 0),
  ])
  let busy = $state(false)

  async function start() {
    busy = true
    try {
      const startsOn = `${app.year}-${String(app.expenseMonth).padStart(2, '0')}`
      const inputs = lines
        .filter((l) => l.on)
        .map(({ name, kind, color, every, amount }) => ({ name, kind, color, every, amount: amount || null, startsOn, active: true }))
      await api.createExpenseTypes(inputs)
      await app.changed()
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      busy = false
    }
  }
</script>

<section class="mx-auto max-w-[720px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="px-6 pt-5 pb-4">
    <h2 class="text-[15px] font-medium text-fg">{t('expense.setup_title')}</h2>
    <p class="mt-0.5 text-sm text-fg-2">{t('expense.setup_text')}</p>
  </header>
  <ul>
    {#each lines as l (l.color)}
      <li class="flex h-14 items-center gap-3 border-t border-line px-6">
        <label class="flex min-w-0 flex-1 cursor-pointer items-center gap-3">
          <input type="checkbox" class="size-4 accent-[var(--accent)]" bind:checked={l.on} />
          <span class="size-2.5 shrink-0 rounded-full" style="background:{l.color}"></span>
          <span class="truncate text-sm {l.on ? 'text-fg' : 'text-fg-3'}">{l.name}</span>
        </label>
        {#if l.on}
          {#if l.kind === 'salary'}
            <MoneyInput compact label={t('expense.usual_amount')} placeholder={t('payment.amount')} bind:value={l.amount} />
          {/if}
          <select class="select max-w-44" aria-label={t('expense.every')} bind:value={l.every}>
            {#each EVERY as n (n)}<option value={n}>{everyLabel(n)}</option>{/each}
          </select>
        {/if}
      </li>
    {/each}
  </ul>
  <footer class="flex items-center justify-between gap-4 border-t border-line px-6 py-3.5">
    <p class="text-[13px] text-fg-3">{t('expense.setup_later')}</p>
    <Button variant="primary" onclick={start} loading={busy} disabled={!lines.some((l) => l.on)}>{t('expense.setup_start')}</Button>
  </footer>
</section>
