<script lang="ts">
  import { onMount } from 'svelte'
  import { api, errorText } from '../api'
  import { t } from '../i18n/index.svelte'
  import Button from './Button.svelte'
  import Dialog from './Dialog.svelte'
  import Field from './Field.svelte'

  // Joins a shared residence with an invitation code. `replaces`: this PC already has units, so ask first.
  let { replaces = false }: { replaces?: boolean } = $props()
  let code = $state('')
  let device = $state('')
  let joining = $state(false)
  let confirm = $state(false)
  let error = $state<string | null>(null)
  onMount(async () => (device = (await api.syncStatus()).deviceName))

  async function join() {
    joining = true
    error = null
    try {
      await api.syncJoin(code, device)
      // Every screen holds the previous data: start again from a clean state.
      location.reload()
    } catch (e) {
      error = errorText(e)
      joining = false
      confirm = false
    }
  }
</script>

<form
  class="flex flex-col gap-5"
  onsubmit={(e) => {
    e.preventDefault()
    if (replaces) confirm = true
    else join()
  }}
>
  <Field label={t('sync.code')} bind:value={code} mono hint={t('sync.code_hint')} placeholder="SYNDIKA-…" />
  <Field label={t('sync.device')} bind:value={device} hint={t('sync.device_hint')} maxlength={40} />
  {#if error}<p class="text-sm text-neg" role="alert">{error}</p>{/if}
  <div>
    <Button type="submit" variant="primary" loading={joining && !confirm} disabled={!code.trim() || !device.trim()}>{t('sync.join')}</Button
    >
  </div>
</form>

<Dialog bind:open={confirm} title={t('sync.join_confirm_title')}>
  <p class="text-sm text-fg-2">{t('sync.join_confirm_text')}</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (confirm = false)} disabled={joining}>{t('common.cancel')}</Button>
    <Button variant="danger" loading={joining} onclick={join}>{t('sync.join_confirm')}</Button>
  {/snippet}
</Dialog>
