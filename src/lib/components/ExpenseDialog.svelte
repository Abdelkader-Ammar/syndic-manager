<script lang="ts">
  import { untrack } from 'svelte'
  import { api, errorText, type ExpenseType } from '../api'
  import { monthName, todayIso } from '../format'
  import { i18n, t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import DateField from './DateField.svelte'
  import Dialog from './Dialog.svelte'
  import Field from './Field.svelte'
  import MethodSelect from './MethodSelect.svelte'
  import MoneyInput from './MoneyInput.svelte'

  // Global dialog driven by app.expenseRequest (new expense, or edit).
  let open = $state(false)
  let types = $state<ExpenseType[]>([])
  let typeId = $state<number | null>(null)
  let month = $state(1)
  let amount = $state<number | null>(null)
  let paidOn = $state(todayIso())
  let method = $state('Virement')
  let reference = $state('')
  let note = $state('')
  let busy = $state(false)
  let confirmDelete = $state(false)
  let error = $state<string | null>(null)

  const editing = $derived(app.expenseRequest?.expense ?? null)
  const year = $derived(editing?.fiscalYear ?? app.year)
  /** Only a cheque has a number to note. One already saved with another method stays visible. */
  const withReference = $derived(method === 'Chèque' || (!!editing?.reference && method === editing.method))

  $effect(() => {
    const req = app.expenseRequest
    if (!req) return
    const e = req.expense
    typeId = e?.typeId ?? null
    month = e?.month ?? untrack(() => app.expenseMonth)
    amount = e?.amount ?? null
    paidOn = e?.paidOn ?? todayIso()
    method = e?.method ?? 'Virement'
    reference = e?.reference ?? ''
    note = e?.note ?? ''
    error = null
    confirmDelete = false
    open = true
    api.listExpenseTypes().then((list) => (types = list.filter((x) => x.active || x.id === e?.typeId)))
  })

  function pickType(id: number) {
    typeId = id
    if (!editing) amount = types.find((x) => x.id === id)?.amount ?? null
  }

  function close() {
    open = false
    app.expenseRequest = null
  }

  async function run(action: () => Promise<unknown>, done: string) {
    busy = true
    error = null
    try {
      await action()
      app.toast(done)
      close()
      await app.changed()
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }

  function save() {
    if (typeId === null || amount === null) return
    const input = {
      typeId,
      fiscalYear: year,
      month,
      amount,
      paidOn,
      method,
      reference: (withReference && reference) || null,
      note: note || null,
    }
    const id = editing?.id
    app.expenseMonth = month
    if (id === undefined) run(() => api.createExpense(input), t('expense.saved'))
    else run(() => api.updateExpense(id, input), t('expense.updated'))
  }

  function remove() {
    if (!editing) return
    if (!confirmDelete) return void (confirmDelete = true)
    const { id } = editing
    run(() => api.deleteExpense(id), t('expense.deleted'))
  }
</script>

<Dialog bind:open width={560} title={t(editing ? 'expense.dialog_edit' : 'expense.dialog_new')} onclose={close}>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <div class="flex flex-col gap-1.5">
      <label for="exp-type" class="text-[13px] font-medium text-fg-2">{t('expense.type')}</label>
      <select id="exp-type" class="select" value={typeId ?? ''} onchange={(e) => pickType(Number(e.currentTarget.value))}>
        {#if typeId === null}<option value="" disabled>{t('expense.choose_type')}</option>{/if}
        {#each types as x (x.id)}<option value={x.id}>{x.name}</option>{/each}
      </select>
    </div>
    <div class="flex flex-col gap-1.5">
      <label for="exp-month" class="text-[13px] font-medium text-fg-2">{t('expense.month')}</label>
      <select id="exp-month" class="select" bind:value={month}>
        {#each Array.from({ length: 12 }, (_, i) => i + 1) as m (m)}
          <option value={m}>{monthName(m, i18n.locale)} {year}</option>
        {/each}
      </select>
    </div>
    <div class="flex flex-col gap-1.5">
      <span class="text-[13px] font-medium text-fg-2">{t('payment.amount')}</span>
      <MoneyInput label={t('payment.amount')} bind:value={amount} />
    </div>
    <DateField label={t('payment.date')} bind:value={paidOn} />
    <div class={withReference ? '' : 'sm:col-span-2'}><MethodSelect bind:value={method} /></div>
    {#if withReference}
      <Field label={t(method === 'Chèque' ? 'payment.cheque_no' : 'payment.reference')} bind:value={reference} mono />
    {/if}
    <div class="sm:col-span-2"><Field label={t('payment.note')} bind:value={note} /></div>
    {#if editing?.recordedBy}
      <p class="text-xs text-fg-3 sm:col-span-2">{t('expense.recorded_by', { device: editing.recordedBy })}</p>
    {/if}
    {#if error}<p class="text-sm text-neg sm:col-span-2" role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    {#if editing}
      <Button variant="ghost" class="mr-auto {confirmDelete ? 'text-neg' : 'hover:text-neg'}" onclick={remove} disabled={busy}>
        {confirmDelete ? t('common.confirm_delete') : t('common.delete')}
      </Button>
    {/if}
    <Button variant="ghost" onclick={close} disabled={busy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={save} loading={busy} disabled={typeId === null || amount === null}>{t('common.save')}</Button>
  {/snippet}
</Dialog>
