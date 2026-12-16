<script lang="ts">
  import { FolderOpen } from '@lucide/svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'
</script>

<section class="max-w-[760px] rounded-card border border-line bg-card shadow-sm">
  <header class="border-b border-line px-6 py-4">
    <h2 class="text-[15px] font-medium text-fg">Syndic Manager</h2>
    <p class="mt-0.5 text-sm text-fg-2">{t('about.description')}</p>
  </header>
  <dl class="grid grid-cols-[minmax(0,140px)_minmax(0,1fr)] gap-x-4 gap-y-3 px-6 py-5 text-sm">
    <dt class="text-fg-2">{t('about.version')}</dt>
    <dd class="font-mono tabular-nums text-fg">{app.info?.version}</dd>
    <dt class="text-fg-2">{t('about.data')}</dt>
    <dd class="flex items-start gap-2 font-mono text-[13px] break-all text-fg">
      <FolderOpen size={16} strokeWidth={1.5} class="mt-0.5 shrink-0 text-fg-3" />{app.info?.data_dir}
    </dd>
    <dt class="text-fg-2">{t('about.license')}</dt>
    <dd class="text-fg">MIT</dd>
  </dl>
  <p class="border-t border-line px-6 py-4 text-[13px] text-fg-3">{t('about.local')}</p>
</section>
