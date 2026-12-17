<script lang="ts">
  import { open } from '@tauri-apps/plugin-dialog'
  import { FolderOpen } from '@lucide/svelte'
  import { onDestroy } from 'svelte'
  import { api, errorText } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Field from '../../lib/components/Field.svelte'
  import Segmented from '../../lib/components/Segmented.svelte'
  import { formatMoney } from '../../lib/format'
  import { i18n, t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'

  // Receipts, amounts and where documents are written.
  const KEYS = ['receipt_prefix', 'receipt_footer', 'currency_label', 'currency_decimals', 'documents_dir'] as const
  const pick = () => Object.fromEntries(KEYS.map((k) => [k, app.settings[k] ?? ''])) as Record<(typeof KEYS)[number], string>

  let draft = $state(pick())
  let saving = $state(false)
  let error = $state<string | null>(null)
  let preview = $state('')

  const dirty = $derived(KEYS.some((k) => draft[k] !== (app.settings[k] ?? '')))
  const prefixValid = $derived(/^[A-Za-z0-9]{1,8}$/.test(draft.receipt_prefix.trim()))
  const labelValid = $derived(draft.currency_label.trim().length > 0 && [...draft.currency_label.trim()].length <= 6)

  $effect(() => {
    app.leaveGuard = dirty
  })
  onDestroy(() => (app.leaveGuard = false))

  // Next receipt number with the prefix being typed.
  $effect(() => {
    const prefix = draft.receipt_prefix
    const year = app.year
    if (!/^[A-Za-z0-9]{1,8}$/.test(prefix.trim())) return
    api.receiptPreview(prefix, year).then((p) => (preview = p))
  })

  const amountExample = $derived(
    formatMoney(1_250_500, { decimals: Number(draft.currency_decimals), label: draft.currency_label.trim() || 'DT', locale: i18n.locale }),
  )

  async function chooseFolder() {
    const dir = await open({ directory: true, defaultPath: draft.documents_dir || undefined })
    if (typeof dir === 'string') draft.documents_dir = dir
  }

  function cancel() {
    draft = pick()
    error = null
  }

  async function save() {
    saving = true
    error = null
    try {
      await app.saveSettings({
        ...draft,
        receipt_prefix: draft.receipt_prefix.trim().toUpperCase(),
        receipt_footer: draft.receipt_footer.trim(),
        currency_label: draft.currency_label.trim(),
      })
      draft = pick()
      await app.changed()
      app.toast(t('settings.saved'))
    } catch (e) {
      error = errorText(e)
    } finally {
      saving = false
    }
  }
</script>

<div class="flex max-w-[760px] flex-col gap-5">
  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('docs.receipts')}</h2>
    </header>
    <div class="grid grid-cols-1 gap-4 px-6 py-5 sm:grid-cols-2">
      <div>
        <Field label={t('docs.prefix')} bind:value={draft.receipt_prefix} mono maxlength={8} aria-invalid={!prefixValid} />
        <p class="mt-1.5 text-xs {prefixValid ? 'text-fg-3' : 'text-neg'}">
          {#if prefixValid}{t('docs.prefix_next')} <span class="font-mono text-fg-2">{preview}</span>{:else}{t('err.setting.prefix')}{/if}
        </p>
      </div>
      <div class="sm:col-span-2">
        <Field label={t('docs.footer')} bind:value={draft.receipt_footer} placeholder={t('docs.footer_default')} />
      </div>
    </div>
  </section>

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('docs.currency')}</h2>
    </header>
    <div class="flex flex-wrap items-end gap-x-6 gap-y-4 px-6 py-5">
      <div class="w-32"><Field label={t('docs.currency_label')} bind:value={draft.currency_label} maxlength={6} /></div>
      <div class="flex flex-col gap-1.5">
        <span class="text-[13px] font-medium text-fg-2">{t('docs.decimals')}</span>
        <Segmented
          label={t('docs.decimals')}
          bind:value={draft.currency_decimals}
          options={[
            { value: '3', label: '3' },
            { value: '2', label: '2' },
            { value: '0', label: '0' },
          ]}
        />
      </div>
      <p class="pb-2 text-sm text-fg-2">{t('docs.example')} <span class="font-medium tabular-nums text-fg">{amountExample}</span></p>
    </div>
  </section>

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('docs.folder')}</h2>
    </header>
    <div class="flex flex-wrap items-center gap-3 px-6 py-4">
      <p class="flex min-w-0 flex-1 items-start gap-2 font-mono text-[13px] break-all text-fg">
        <FolderOpen size={16} strokeWidth={1.5} class="mt-0.5 shrink-0 text-fg-3" />{draft.documents_dir || t('docs.folder_default')}
      </p>
      {#if draft.documents_dir}<Button variant="ghost" onclick={() => (draft.documents_dir = '')}>{t('docs.folder_reset')}</Button>{/if}
      <Button onclick={chooseFolder}>{t('docs.folder_choose')}</Button>
    </div>
  </section>

  {#if error}<p class="text-sm text-neg" role="alert">{error}</p>{/if}
</div>

{#if dirty}
  <div class="savebar fixed right-6 bottom-6 z-30 flex justify-end">
    <div class="flex items-center gap-4 rounded-card border border-line bg-card py-2 pr-2 pl-4 shadow-float">
      <span class="text-sm text-fg-2">{t('common.unsaved')}</span>
      <Button variant="ghost" onclick={cancel} disabled={saving}>{t('common.cancel')}</Button>
      <Button variant="primary" onclick={save} loading={saving} disabled={!prefixValid || !labelValid}>{t('common.save')}</Button>
    </div>
  </div>
{/if}

<style>
  .savebar {
    animation: savebar-in var(--dur-enter) var(--ease-out);
  }
  @keyframes savebar-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
