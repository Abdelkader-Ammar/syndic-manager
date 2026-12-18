<script lang="ts">
  import { FolderOpen, RefreshCw } from '@lucide/svelte'
  import Button from '../../lib/components/Button.svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'
</script>

<section class="max-w-[760px] rounded-card border border-line bg-card shadow-sm">
  <header class="border-b border-line px-6 py-4">
    <h2 class="text-[15px] font-medium text-fg">Syndika</h2>
    <p class="mt-0.5 text-sm text-fg-2">{t('about.description')}</p>
  </header>
  <dl class="grid grid-cols-[minmax(0,140px)_minmax(0,1fr)] gap-x-4 gap-y-3 px-6 py-5 text-sm">
    <dt class="text-fg-2">{t('about.version')}</dt>
    <dd class="flex flex-wrap items-center gap-x-3 gap-y-2 text-fg">
      <span class="font-mono tabular-nums">{app.info?.version}</span>
      <Button
        size="sm"
        loading={app.updateState === 'checking'}
        disabled={app.updateState === 'installing'}
        onclick={() => app.checkForUpdate(true)}
      >
        <RefreshCw size={16} strokeWidth={1.5} />{t('update.check')}
      </Button>
      {#if app.updateState === 'none'}<span class="text-[13px] text-fg-2">{t('update.up_to_date')}</span>{/if}
      {#if app.updateState === 'available' && app.updateInfo}
        <Button size="sm" variant="primary" onclick={() => app.installUpdate()}
          >{t('update.install_version', { version: app.updateInfo.version })}</Button
        >
      {/if}
    </dd>
    <dt class="text-fg-2">{t('about.data')}</dt>
    <dd class="flex items-start gap-2 font-mono text-[13px] break-all text-fg">
      <FolderOpen size={16} strokeWidth={1.5} class="mt-0.5 shrink-0 text-fg-3" />{app.info?.data_dir}
    </dd>
    <dt class="text-fg-2">{t('about.license')}</dt>
    <dd class="text-fg">MIT</dd>
  </dl>
  <p class="border-t border-line px-6 py-4 text-[13px] text-fg-3">{t('about.local')}</p>
</section>
