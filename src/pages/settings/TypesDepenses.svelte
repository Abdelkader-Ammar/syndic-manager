<script lang="ts">
  import { Pencil, Plus, ReceiptText } from '@lucide/svelte'
  import { flip } from 'svelte/animate'
  import { api, errorText, type ExpenseKind, type ExpenseType } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import ColorPicker from '../../lib/components/ColorPicker.svelte'
  import DateField from '../../lib/components/DateField.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import DragHandle from '../../lib/components/DragHandle.svelte'
  import EmptyState from '../../lib/components/EmptyState.svelte'
  import Field from '../../lib/components/Field.svelte'
  import IconButton from '../../lib/components/IconButton.svelte'
  import MoneyInput from '../../lib/components/MoneyInput.svelte'
  import Segmented from '../../lib/components/Segmented.svelte'
  import SkeletonRows from '../../lib/components/SkeletonRows.svelte'
  import Switch from '../../lib/components/Switch.svelte'
  import { firstMonth } from '../../lib/format'
  import { t } from '../../lib/i18n/index.svelte'
  import { EVERY, everyLabel, kindLabel } from '../../lib/labels'
  import { dur, ease } from '../../lib/motion'
  import { CATEGORY_COLORS } from '../../lib/palette'
  import { moved } from '../../lib/reorder'
  import { app } from '../../lib/stores/app.svelte'

  let list = $state<ExpenseType[] | null>(null)
  $effect(() => {
    void app.dataVersion
    api.listExpenseTypes().then((l) => (list = l))
  })

  let editing = $state<ExpenseType | null>(null)
  let open = $state(false)
  let name = $state('')
  let kind = $state<ExpenseKind>('salary')
  let color = $state(CATEGORY_COLORS[0].hex)
  let every = $state(1)
  let amount = $state<number | null>(null)
  let startsOn = $state('')
  let active = $state(true)
  let busy = $state(false)
  let confirmDelete = $state(false)
  let error = $state<string | null>(null)

  /** The current month, or January of the year on screen when it has not begun. */
  const thisMonth = () => `${Math.max(app.year, new Date().getFullYear())}-${String(firstMonth(app.year)).padStart(2, '0')}`

  async function saveOrder() {
    try {
      await api.reorderExpenseTypes((list ?? []).map((x) => x.id))
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
    // Shows the new order everywhere, or the saved one again after an error.
    await app.changed()
  }

  function edit(x: ExpenseType | null) {
    editing = x
    name = x?.name ?? ''
    kind = x?.kind ?? 'other'
    color = x?.color ?? CATEGORY_COLORS[(list?.length ?? 0) % CATEGORY_COLORS.length].hex
    every = x?.every ?? 0
    amount = x?.amount ?? null
    startsOn = x?.startsOn ?? thisMonth()
    active = x?.active ?? true
    confirmDelete = false
    error = null
    open = true
  }

  async function run(action: () => Promise<unknown>, done: string) {
    busy = true
    error = null
    try {
      await action()
      open = false
      app.toast(done)
      await app.changed()
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }

  function save() {
    const input = { name, kind, color, every, amount: amount || null, startsOn, active }
    const id = editing?.id
    run(() => (id === undefined ? api.createExpenseTypes([input]) : api.updateExpenseType(id, input)), t('expense.type_saved'))
  }

  function remove() {
    if (!editing) return
    if (!confirmDelete) return void (confirmDelete = true)
    const { id } = editing
    run(() => api.deleteExpenseType(id), t('expense.type_deleted'))
  }
</script>

<section class="max-w-[860px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
    <h2 class="text-[15px] font-medium text-fg">{t('expense.types_title')}</h2>
    <Button size="sm" onclick={() => edit(null)}><Plus size={16} strokeWidth={1.5} />{t('expense.type_add')}</Button>
  </header>
  {#if list === null}
    <SkeletonRows rows={4} cols={4} />
  {:else if list.length === 0}
    <EmptyState icon={ReceiptText} title={t('expense.types_empty')} text={t('expense.types_empty_text')}>
      {#snippet action()}<Button onclick={() => app.navigate('depenses')}>{t('nav.expenses')}</Button>{/snippet}
    </EmptyState>
  {:else}
    <div class="overflow-x-auto">
      <table class="data-table min-w-[560px]">
        <thead>
          <tr>
            <th class="w-14 pl-3"></th>
            <th>{t('expense.type')}</th>
            <th>{t('expense.kind')}</th>
            <th>{t('expense.every')}</th>
            <th class="num">{t('expense.usual_amount')}</th>
            <th class="w-14 pr-4"></th>
          </tr>
        </thead>
        <tbody>
          {#each list as x (x.id)}
            <tr class={x.active ? '' : 'opacity-55'} animate:flip={{ duration: dur(180), easing: ease }}>
              <td class="pl-3">
                <DragHandle
                  label={t('common.move', { name: x.name })}
                  onmove={(from, to) => (list = moved(list ?? [], from, to))}
                  ondone={saveOrder}
                />
              </td>
              <td>
                <span class="flex items-center gap-2.5">
                  <span class="size-2.5 shrink-0 rounded-full" style="background:{x.color}"></span>{x.name}
                </span>
              </td>
              <td class="text-fg-2">{kindLabel(x.kind)}</td>
              <td class="text-fg-2">{x.active ? everyLabel(x.every) : t('units.inactive')}</td>
              <td class="num">{x.amount ? app.money(x.amount) : '—'}</td>
              <td class="pr-4"><IconButton icon={Pencil} label="{t('common.edit')} {x.name}" onclick={() => edit(x)} /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<Dialog bind:open width={520} title={t(editing ? 'expense.type_edit' : 'expense.type_new')}>
  <div class="grid grid-cols-2 gap-4">
    <div class="col-span-2"><Field label={t('categories.name')} bind:value={name} autofocus /></div>
    <div class="col-span-2 flex flex-col gap-1.5">
      <span class="text-[13px] font-medium text-fg-2">{t('expense.kind')}</span>
      <div>
        <Segmented
          label={t('expense.kind')}
          bind:value={kind}
          options={(['salary', 'bill', 'other'] as const).map((value) => ({ value, label: kindLabel(value) }))}
        />
      </div>
      {#if kind === 'bill'}<p class="text-xs text-fg-3">{t('expense.bill_hint')}</p>{/if}
    </div>
    <div class="flex flex-col gap-1.5">
      <label for="type-every" class="text-[13px] font-medium text-fg-2">{t('expense.every')}</label>
      <select id="type-every" class="select" bind:value={every}>
        {#each EVERY as n (n)}<option value={n}>{everyLabel(n)}</option>{/each}
      </select>
    </div>
    {#if every > 0}<DateField type="month" label={t('expense.starts_on')} bind:value={startsOn} />{/if}
    <div class="col-span-2 flex flex-col gap-1.5">
      <span class="text-[13px] font-medium text-fg-2">{t('expense.usual_amount')}</span>
      <MoneyInput label={t('expense.usual_amount')} placeholder="" bind:value={amount} />
      <span class="text-xs text-fg-3">{t('expense.usual_amount_hint')}</span>
    </div>
    <div class="col-span-2"><ColorPicker label={t('categories.color')} bind:value={color} /></div>
    {#if editing}
      <div class="col-span-2 flex items-center justify-between gap-4 text-sm">
        <span>{t('expense.active')}<span class="block text-xs text-fg-3">{t('expense.active_hint')}</span></span>
        <Switch checked={active} label={t('expense.active')} onchange={(on) => (active = on)} />
      </div>
    {/if}
    {#if error}<p class="col-span-2 text-sm text-neg" role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    {#if editing && editing.used === 0}
      <Button variant="ghost" class="mr-auto {confirmDelete ? 'text-neg' : 'hover:text-neg'}" onclick={remove} disabled={busy}>
        {confirmDelete ? t('common.confirm_delete') : t('common.delete')}
      </Button>
    {/if}
    <Button variant="ghost" onclick={() => (open = false)} disabled={busy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={save} loading={busy}>{t('common.save')}</Button>
  {/snippet}
</Dialog>
