<script lang="ts">
  import { FolderOpen } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, type ImportResult } from '../../lib/api'
  import LegacyImport from '../../lib/components/LegacyImport.svelte'
  import Skeleton from '../../lib/components/Skeleton.svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'

  let empty = $state<boolean | null>(null)
  onMount(async () => {
    empty = (await api.listUnits()).length === 0
  })

  async function imported(r: ImportResult) {
    app.settings = await api.getSettings()
    await app.refreshYears()
    await app.changed()
    empty = false
    app.toast(t('import.done', { units: r.units, payments: r.payments }))
  }
</script>

<div class="flex max-w-[900px] flex-col gap-5">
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
