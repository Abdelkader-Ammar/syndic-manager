<script lang="ts">
  import { open, save } from '@tauri-apps/plugin-dialog'
  import { DatabaseBackup, FolderOpen, History } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorText, type ImportResult, type SavedCopy } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import { todayIso } from '../../lib/format'
  import LegacyImport from '../../lib/components/LegacyImport.svelte'
  import Skeleton from '../../lib/components/Skeleton.svelte'
  import { i18n, t, type Key } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'
  import Partage from './Partage.svelte'

  let empty = $state<boolean | null>(null)
  let copies = $state<SavedCopy[] | null>(null)
  onMount(async () => {
    empty = (await api.listUnits()).length === 0
    copies = await api.listBackups()
  })

  // ---- backup
  let saving = $state(false)
  let lastBackup = $state<string | null>(null)
  async function backup() {
    const path = await save({
      defaultPath: `${t('backup.file_name')} ${todayIso()}.db`,
      filters: [{ name: t('backup.filter'), extensions: ['db'] }],
    })
    if (!path) return
    saving = true
    try {
      lastBackup = await api.createBackup(path)
      app.toast(t('backup.done'))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      saving = false
    }
  }

  // ---- restore (always confirmed; the current data is copied first)
  let restoreFrom = $state<string | null>(null)
  let restoreOpen = $state(false)
  let restoring = $state(false)
  async function pickFile() {
    const path = await open({ filters: [{ name: t('backup.filter'), extensions: ['db', 'bak', '*'] }] })
    if (typeof path === 'string') ask(path)
  }
  function ask(path: string) {
    restoreFrom = path
    restoreOpen = true
  }
  async function restore() {
    if (!restoreFrom) return
    restoring = true
    try {
      await api.restoreBackup(restoreFrom)
      // Every screen holds data from the old file: start again from a clean state.
      location.reload()
    } catch (e) {
      app.toast(errorText(e), 'error')
      restoring = false
      restoreOpen = false
    }
  }

  const KIND: Record<string, Key> = {
    upgrade: 'backup.kind_upgrade',
    import: 'backup.kind_import',
    restore: 'backup.kind_restore',
    delete: 'backup.kind_delete',
    share: 'backup.kind_share',
  }
  const when = (secs: number) =>
    new Intl.DateTimeFormat(i18n.locale === 'fr' ? 'fr-FR' : 'en-GB', { dateStyle: 'medium', timeStyle: 'short' }).format(
      new Date(secs * 1000),
    )
  const size = (bytes: number) => `${Math.max(1, Math.round(bytes / 1024))} ${i18n.locale === 'fr' ? 'Ko' : 'KB'}`

  async function imported(r: ImportResult) {
    app.settings = await api.getSettings()
    await app.refreshYears()
    await app.changed()
    empty = false
    app.toast(t('import.done', { units: r.units, payments: r.payments }))
  }
</script>

<div class="flex max-w-[900px] flex-col gap-5">
  <Partage />

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('backup.title')}</h2>
      <Button variant="primary" loading={saving} onclick={backup}><DatabaseBackup size={16} strokeWidth={1.5} />{t('backup.create')}</Button
      >
    </header>
    <p class="px-6 py-4 text-sm text-fg-2">{t('backup.text')}</p>
    {#if lastBackup}
      <p class="flex items-center gap-3 border-t border-line px-6 py-3 font-mono text-[13px] break-all text-fg">
        <span class="min-w-0 flex-1">{lastBackup}</span>
        <Button variant="ghost" size="sm" onclick={() => api.revealInFolder(lastBackup!)}>{t('doc.open_folder')}</Button>
      </p>
    {/if}
  </section>

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('backup.restore_title')}</h2>
      <Button onclick={pickFile}><History size={16} strokeWidth={1.5} />{t('backup.restore_file')}</Button>
    </header>
    {#if copies === null}
      <div class="px-6 py-4"><Skeleton class="h-9 w-full" /></div>
    {:else if copies.length === 0}
      <p class="px-6 py-4 text-sm text-fg-3">{t('backup.no_copies')}</p>
    {:else}
      <ul class="divide-y divide-line">
        {#each copies as c (c.path)}
          <li class="flex items-center gap-4 px-6 py-3">
            <div class="min-w-0 flex-1">
              <div class="text-sm text-fg">{t(KIND[c.kind] ?? 'backup.kind_upgrade')}</div>
              <div class="text-xs text-fg-3 tabular-nums">{when(c.created)} · {size(c.size)}</div>
            </div>
            <Button variant="ghost" size="sm" onclick={() => ask(c.path)}>{t('backup.restore')}</Button>
          </li>
        {/each}
      </ul>
    {/if}
  </section>

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('data.folder')}</h2>
    </header>
    <p class="flex items-start gap-2 px-6 py-4 font-mono text-[13px] break-all text-fg">
      <FolderOpen size={16} strokeWidth={1.5} class="mt-0.5 shrink-0 text-fg-3" />{app.info?.data_dir}
    </p>
  </section>

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('data.import_title')}</h2>
    </header>
    <div class="px-6 py-5">
      {#if empty === null}
        <Skeleton class="h-9 w-48" />
      {:else if empty}
        <LegacyImport onimported={imported} />
      {:else}
        <p class="text-sm text-fg-3">{t('data.import_unavailable')}</p>
      {/if}
    </div>
  </section>
</div>

<Dialog bind:open={restoreOpen} title={t('backup.confirm_title')} onclose={() => (restoreFrom = null)}>
  <p class="text-sm text-fg-2">{t(app.sync?.shared ? 'backup.confirm_text_shared' : 'backup.confirm_text')}</p>
  <p class="mt-3 font-mono text-[13px] break-all text-fg">{restoreFrom}</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (restoreOpen = false)} disabled={restoring}>{t('common.cancel')}</Button>
    <Button variant="primary" loading={restoring} onclick={restore}>{t('backup.restore')}</Button>
  {/snippet}
</Dialog>
