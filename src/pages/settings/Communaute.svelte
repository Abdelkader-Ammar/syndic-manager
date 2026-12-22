<script lang="ts">
  import { onDestroy } from 'svelte'
  import { errorText } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Field from '../../lib/components/Field.svelte'
  import LogoPicker from '../../lib/components/LogoPicker.svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'

  const KEYS = ['community_name', 'address', 'city', 'phone', 'email', 'rib'] as const
  const pick = () => Object.fromEntries(KEYS.map((k) => [k, app.settings[k] ?? ''])) as Record<(typeof KEYS)[number], string>

  let draft = $state(pick())
  let saving = $state(false)

  const dirty = $derived(KEYS.some((k) => draft[k] !== (app.settings[k] ?? '')))

  // Ask before navigating away with unsaved edits.
  $effect(() => {
    app.leaveGuard = dirty
  })
  onDestroy(() => {
    app.leaveGuard = false
  })

  function cancel() {
    draft = pick()
  }

  async function save() {
    saving = true
    try {
      await app.saveSettings({ ...draft, community_name: draft.community_name.trim() })
      draft = pick()
      app.toast(t('settings.saved'))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      saving = false
    }
  }
</script>

<div class="@container max-w-[760px] pb-24">
  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('residence.identity')}</h2>
    </header>
    <div class="grid grid-cols-1 gap-x-5 gap-y-4 px-6 py-5 @xl:grid-cols-2">
      <div class="pb-1 @xl:col-span-2"><LogoPicker /></div>
      <div class="@xl:col-span-2"><Field label={t('residence.name')} bind:value={draft.community_name} /></div>
      <Field label={t('residence.address')} bind:value={draft.address} />
      <Field label={t('residence.city')} bind:value={draft.city} />
      <Field label={t('residence.phone')} bind:value={draft.phone} type="tel" />
      <Field label={t('residence.email')} bind:value={draft.email} type="email" />
      <div class="@xl:col-span-2">
        <Field label={t('residence.rib')} bind:value={draft.rib} mono hint={t('residence.rib_hint')} />
      </div>
    </div>
  </section>
</div>

{#if dirty}
  <div class="savebar fixed right-6 bottom-6 z-30 flex justify-end">
    <div class="flex items-center gap-4 rounded-card border border-line bg-card py-2 pr-2 pl-4 shadow-float">
      <span class="text-sm text-fg-2">{t('common.unsaved')}</span>
      <Button variant="ghost" onclick={cancel} disabled={saving}>{t('common.cancel')}</Button>
      <Button variant="primary" onclick={save} loading={saving}>{t('common.save')}</Button>
    </div>
  </div>
{/if}

<style>
  .savebar {
    animation: rise var(--dur-enter) var(--ease-out);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
