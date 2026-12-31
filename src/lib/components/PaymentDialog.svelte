<script lang="ts">
  import { api, errorText, type UnitBalance } from '../api'
  import { todayIso } from '../format'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import DateField from './DateField.svelte'
  import Dialog from './Dialog.svelte'
  import Field from './Field.svelte'
  import MethodSelect from './MethodSelect.svelte'
  import MoneyInput from './MoneyInput.svelte'

  // Global dialog driven by app.paymentRequest (new payment, optionally for a unit, or edit).
  let open = $state(false)
  let balances = $state<UnitBalance[]>([])
  let unitId = $state<number | null>(null)
  let year = $state(app.year)
  let amount = $state<number | null>(null)
  let paidOn = $state(todayIso())
  let method = $state('Virement')
  let reference = $state('')
  let payer = $state('')
  let note = $state('')
  let busy = $state(false)
  /** Open the receipt right after recording a payment (remembered on this computer). */
  const RECEIPT_PREF = 'syndic.showReceipt'
  let showReceipt = $state(readPref())
  function readPref() {
    try {
      return localStorage.getItem(RECEIPT_PREF) !== '0'
    } catch {
      return true
    }
  }
  $effect(() => {
    try {
      localStorage.setItem(RECEIPT_PREF, showReceipt ? '1' : '0')
    } catch {
      // Storage unavailable: the choice lasts for this session only.
    }
  })
  let error = $state<string | null>(null)

  const editing = $derived(app.paymentRequest?.payment ?? null)
  /** Only a cheque has a number to note. One already saved with another method stays visible. */
  const withReference = $derived(method === 'Chèque' || (!!editing?.reference && method === editing.method))
  const selected = $derived(balances.find((b) => b.unitId === unitId) ?? null)

  // Open and fill the form whenever a request arrives.
  $effect(() => {
    const req = app.paymentRequest
    if (!req) return
    const p = req.payment
    error = null
    unitId = req.unitId
    year = p?.fiscalYear ?? app.year
    amount = p?.amount ?? null
    paidOn = p?.paidOn ?? todayIso()
    method = p?.method ?? 'Virement'
    reference = p?.reference ?? ''
    payer = p?.payerName ?? ''
    note = p?.note ?? ''
    open = true
  })

  // Balances of the chosen year: unit list and the amount still due.
  $effect(() => {
    if (!open) return
    const y = year
    api.unitBalances(y).then((b) => {
      balances = b
      if (!editing) {
        const unit = b.find((x) => x.unitId === unitId)
        if (unit) {
          amount = unit.remaining > 0 ? unit.remaining : amount
          payer = unit.ownerName ?? ''
        }
      }
    })
  })

  function pickUnit(id: number) {
    unitId = id
    const unit = balances.find((x) => x.unitId === id)
    if (unit && !editing) {
      amount = unit.remaining > 0 ? unit.remaining : null
      payer = unit.ownerName ?? ''
    }
  }

  function close() {
    open = false
    app.paymentRequest = null
  }

  async function save() {
    if (unitId === null || amount === null) return
    busy = true
    error = null
    try {
      const input = {
        unitId,
        fiscalYear: year,
        amount,
        paidOn,
        method,
        reference: (withReference && reference) || null,
        note: note || null,
        payerName: payer || null,
      }
      const p = editing ? await api.updatePayment(editing.id, input) : await api.createPayment(input)
      const created = !editing
      app.toast(t(editing ? 'payment.updated' : 'payment.saved', { receipt: p.receiptNo }))
      close()
      await app.changed()
      if (created && showReceipt) app.openDocument({ kind: 'receipt', id: p.id }, t('doc.receipt_title', { receipt: p.receiptNo }))
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }
</script>

<Dialog
  bind:open
  width={560}
  title={editing ? t('payment.dialog_edit', { receipt: editing.receiptNo }) : t('payment.dialog_new')}
  onclose={close}
>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <div class="flex flex-col gap-1.5">
      <label for="pay-unit" class="text-[13px] font-medium text-fg-2">{t('payment.unit')}</label>
      <select id="pay-unit" class="select font-mono" value={unitId ?? ''} onchange={(e) => pickUnit(Number(e.currentTarget.value))}>
        {#if unitId === null}<option value="" disabled>{t('payment.choose_unit')}</option>{/if}
        {#each balances as b (b.unitId)}
          <option value={b.unitId}>{b.code}{b.ownerName ? ` · ${b.ownerName}` : ''}</option>
        {/each}
      </select>
    </div>
    <div class="flex flex-col gap-1.5">
      <label for="pay-year" class="text-[13px] font-medium text-fg-2">{t('payment.year')}</label>
      <select
        id="pay-year"
        class="select"
        bind:value={year}
        disabled={!!editing}
        title={editing ? t('payment.year_locked_hint') : undefined}
      >
        {#each app.years as y (y)}<option value={y}>{y}</option>{/each}
      </select>
    </div>
    <div class="flex flex-col gap-1.5">
      <span class="text-[13px] font-medium text-fg-2">{t('payment.amount')}</span>
      <MoneyInput label={t('payment.amount')} bind:value={amount} />
      {#if selected && !editing}
        <span class="text-xs text-fg-3">{t('payment.remaining_hint', { amount: app.money(selected.remaining) })}</span>
      {/if}
    </div>
    <DateField label={t('payment.date')} bind:value={paidOn} />
    <div class={withReference ? '' : 'sm:col-span-2'}><MethodSelect bind:value={method} /></div>
    {#if withReference}
      <Field label={t(method === 'Chèque' ? 'payment.cheque_no' : 'payment.reference')} bind:value={reference} mono />
    {/if}
    <div class="sm:col-span-2"><Field label={t('payment.payer')} bind:value={payer} /></div>
    <div class="sm:col-span-2"><Field label={t('payment.note')} bind:value={note} placeholder={t('payment.note_placeholder')} /></div>
    {#if error}<p class="text-sm text-neg sm:col-span-2" role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    {#if !editing}
      <label class="mr-auto flex cursor-pointer items-center gap-2 text-[13px] text-fg-2">
        <input type="checkbox" class="size-4 accent-[var(--accent)]" bind:checked={showReceipt} />
        {t('payment.show_receipt')}
      </label>
    {/if}
    <Button variant="ghost" onclick={close} disabled={busy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={save} loading={busy} disabled={unitId === null || amount === null}>{t('common.save')}</Button>
  {/snippet}
</Dialog>
