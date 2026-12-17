<script lang="ts">
  import { FileText, Plus } from '@lucide/svelte'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import YearSelect from './YearSelect.svelte'

  let { title }: { title: string } = $props()
</script>

<header class="@container flex h-14 shrink-0 items-center gap-4 border-b border-line px-6 @3xl:px-8">
  <h1 class="min-w-0 flex-1 truncate text-[15px] font-medium text-fg">{title}</h1>
  <div class="flex shrink-0 items-center gap-2">
    <YearSelect />
    {#if app.page === 'apercu' || app.page === 'recettes'}
      <Button
        disabled={app.unitCount === 0}
        title={t('topbar.report_hint', { year: app.year })}
        aria-label={t('topbar.report')}
        onclick={() => app.openDocument({ kind: 'report', year: app.year }, t('doc.report_title', { year: app.year }))}
      >
        <FileText size={16} strokeWidth={1.5} />
        <span class="hidden @3xl:inline">{t('topbar.report')}</span>
      </Button>
    {/if}
    <Button
      variant="primary"
      disabled={app.unitCount === 0}
      title={app.unitCount === 0 ? t('topbar.new_payment_disabled') : 'Ctrl N'}
      aria-label={t('topbar.new_payment')}
      onclick={() => app.recordPayment()}
    >
      <Plus size={16} strokeWidth={1.5} />
      <span class="hidden @xl:inline">{t('topbar.new_payment')}</span>
    </Button>
  </div>
</header>
