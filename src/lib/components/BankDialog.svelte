<script lang="ts">
  import { api, errorText } from '../api'
  import { todayIso } from '../format'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import DateField from './DateField.svelte'
  import Dialog from './Dialog.svelte'
  import MoneyInput from './MoneyInput.svelte'

  // Global dialog driven by app.bankOpen: the balance read at the bank, and its day.
  let amount = $state<number | null>(null)
  let date = $state(todayIso())
  let busy = $state(false)
  let error = $state<string | null>(null)

  $effect(() => {
    if (!app.bankOpen) return
    amount = null
    date = todayIso()
    error = null
  })

  async function save() {
    if (amount === null) return
    busy = true
    error = null
    try {
      await api.setBankReading(date, amount)
      app.bankOpen = false
      app.toast(t('bank.saved'))
      await app.changed()
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }
</script>

<Dialog bind:open={app.bankOpen} title={t('bank.title')} description={t('bank.text')}>
  <div class="grid grid-cols-2 gap-4">
    <div class="flex flex-col gap-1.5">
      <span class="text-[13px] font-medium text-fg-2">{t('bank.amount')}</span>
      <MoneyInput label={t('bank.amount')} bind:value={amount} />
    </div>
    <DateField label={t('bank.date')} bind:value={date} max={todayIso()} />
    {#if error}<p class="col-span-2 text-sm text-neg" role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (app.bankOpen = false)} disabled={busy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={save} loading={busy} disabled={amount === null}>{t('common.save')}</Button>
  {/snippet}
</Dialog>
