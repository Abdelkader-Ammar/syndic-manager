<script lang="ts">
  import { Copy, KeyRound, RefreshCw, Share2 } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorText } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import Field from '../../lib/components/Field.svelte'
  import JoinForm from '../../lib/components/JoinForm.svelte'
  import Skeleton from '../../lib/components/Skeleton.svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'

  // Not shared yet: the card stays short until one of the two forms is asked for.
  let form = $state<'share' | 'join' | null>(null)
  function closeForm() {
    form = null
    error = null
    key = ''
  }

  let address = $state('')
  let key = $state('')
  let device = $state('')
  let sharing = $state(false)
  let error = $state<string | null>(null)
  onMount(async () => {
    app.sync = await api.syncStatus()
    device = app.sync.deviceName
  })

  async function share(e: SubmitEvent) {
    e.preventDefault()
    sharing = true
    error = null
    try {
      app.sync = await api.syncShare(address, key, device)
      closeForm()
      app.startSync()
      app.toast(t('sync.shared'))
    } catch (e) {
      error = errorText(e)
    } finally {
      sharing = false
    }
  }

  async function copyInvite() {
    try {
      await navigator.clipboard.writeText(await api.syncInvite())
      app.toast(t('sync.invite_copied'))
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }

  let leaveOpen = $state(false)
  let leaving = $state(false)
  async function leave() {
    leaving = true
    try {
      app.sync = await api.syncLeave()
      device = app.sync.deviceName
      leaveOpen = false
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      leaving = false
    }
  }
</script>

<section class="rounded-card border border-line bg-card shadow-sm">
  {#if app.sync === null}
    <div class="px-6 py-4"><Skeleton class="h-9 w-full" /></div>
  {:else if app.sync.shared}
    <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('sync.title')}</h2>
      <Button loading={app.syncState === 'syncing'} onclick={() => app.syncNow()}
        ><RefreshCw size={16} strokeWidth={1.5} />{t('sync.now')}</Button
      >
    </header>
    <dl class="grid grid-cols-[auto_1fr] gap-x-8 gap-y-3 px-6 py-5 text-sm">
      <dt class="text-fg-2">{t('sync.state')}</dt>
      <dd class="text-fg">{app.syncLabel}</dd>
      <dt class="text-fg-2">{t('sync.last')}</dt>
      <dd class="text-fg tabular-nums">{app.syncTime ?? '—'}</dd>
      <dt class="text-fg-2">{t('sync.device')}</dt>
      <dd class="text-fg">{app.sync.deviceName}</dd>
      <dt class="text-fg-2">{t('sync.address')}</dt>
      <dd class="font-mono text-[13px] break-all text-fg">{app.sync.host}</dd>
    </dl>
    {#if app.syncError}<p class="border-t border-line px-6 py-4 text-sm text-neg" role="alert">{app.syncError}</p>{/if}
    <div class="flex flex-wrap items-center justify-between gap-x-8 gap-y-3 border-t border-line px-6 py-4">
      <div class="min-w-0 flex-1 basis-72">
        <h3 class="text-sm font-medium text-fg">{t('sync.invite_title')}</h3>
        <p class="mt-1 text-[13px] text-fg-2">{t('sync.invite_text')}</p>
      </div>
      <Button variant="primary" onclick={copyInvite}><Copy size={16} strokeWidth={1.5} />{t('sync.invite_copy')}</Button>
    </div>
    <div class="flex flex-wrap items-center justify-between gap-x-8 gap-y-3 border-t border-line px-6 py-4">
      <div class="min-w-0 flex-1 basis-72">
        <h3 class="text-sm font-medium text-fg">{t('sync.leave_title')}</h3>
        <p class="mt-1 text-[13px] text-fg-2">{t('sync.leave_text')}</p>
      </div>
      <Button onclick={() => (leaveOpen = true)}>{t('sync.leave')}</Button>
    </div>
  {:else}
    <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('sync.title')}</h2>
      {#if form === null}
        <div class="flex flex-wrap gap-2">
          <Button onclick={() => (form = 'join')}><KeyRound size={16} strokeWidth={1.5} />{t('sync.join_open')}</Button>
          <Button onclick={() => (form = 'share')}><Share2 size={16} strokeWidth={1.5} />{t('sync.share_title')}</Button>
        </div>
      {:else}
        <Button variant="ghost" onclick={closeForm} disabled={sharing}>{t('common.cancel')}</Button>
      {/if}
    </header>
    {#if form === 'share'}
      <form class="flex flex-col gap-5 px-6 py-5" onsubmit={share}>
        <p class="text-sm text-fg-2">{t('sync.share_text')}</p>
        <Field label={t('sync.address')} bind:value={address} mono placeholder="libsql://….turso.io" />
        <Field label={t('sync.key')} bind:value={key} type="password" hint={t('sync.key_hint')} />
        <Field label={t('sync.device')} bind:value={device} hint={t('sync.device_hint')} maxlength={40} />
        {#if error}<p class="text-sm text-neg" role="alert">{error}</p>{/if}
        <div>
          <Button type="submit" variant="primary" loading={sharing} disabled={!address.trim() || !key.trim() || !device.trim()}
            >{t('sync.share')}</Button
          >
        </div>
      </form>
    {:else if form === 'join'}
      <div class="px-6 py-5"><JoinForm replaces={app.unitCount > 0} /></div>
    {:else}
      <p class="px-6 py-4 text-sm text-fg-2">{t('sync.text')}</p>
    {/if}
  {/if}
</section>

<Dialog bind:open={leaveOpen} title={t('sync.leave_confirm_title')}>
  <p class="text-sm text-fg-2">{t('sync.leave_confirm_text')}</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (leaveOpen = false)} disabled={leaving}>{t('common.cancel')}</Button>
    <Button variant="danger" loading={leaving} onclick={leave}>{t('sync.leave')}</Button>
  {/snippet}
</Dialog>
