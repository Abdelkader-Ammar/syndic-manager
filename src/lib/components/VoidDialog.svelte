<script lang="ts">
  import { api, errorText, type Payment } from '../api'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import Dialog from './Dialog.svelte'
  import Field from './Field.svelte'

  let { open = $bindable(), payment }: { open: boolean; payment: Payment | null } = $props()

  let reason = $state('')
  let busy = $state(false)
  let error = $state<string | null>(null)

  $effect(() => {
    if (open) {
      reason = ''
      error = null
    }
  })

  async function run() {
    if (!payment) return
    if (!reason.trim()) return void (error = t('payment.reason_required'))
    busy = true
    try {
      const p = await api.voidPayment(payment.id, reason)
      app.toast(t('payment.voided', { receipt: p.receiptNo }))
      open = false
      await app.changed()
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }
</script>

<Dialog bind:open title={t('payment.void_title', { receipt: payment?.receiptNo ?? '' })}>
  <div class="flex flex-col gap-4">
    <p class="text-sm text-fg-2">{t('payment.void_text')}</p>
    <Field label={t('payment.void_reason')} bind:value={reason} autofocus />
    {#if error}<p class="text-sm text-neg" role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (open = false)} disabled={busy}>{t('common.cancel')}</Button>
    <Button variant="primary" class="!bg-neg !text-white" onclick={run} loading={busy}>{t('payment.void_confirm')}</Button>
  {/snippet}
</Dialog>
