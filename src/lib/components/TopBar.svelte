<script lang="ts">
  import { FileText, Plus } from '@lucide/svelte'
  import type { DocRef } from '../api'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import YearSelect from './YearSelect.svelte'

  let { title }: { title: string } = $props()

  /** Each page has its own document; Aperçu has the one that sums up both sides. */
  const report = $derived.by((): { label: string; doc: DocRef; disabled: boolean } | null => {
    const { year } = app
    if (app.page === 'apercu') return { label: t('topbar.summary'), doc: { kind: 'summary', year }, disabled: false }
    if (app.page === 'recettes') return { label: t('topbar.report'), doc: { kind: 'report', year }, disabled: app.unitCount === 0 }
    if (app.page === 'depenses') return { label: t('topbar.expense_report'), doc: { kind: 'expenseReport', year }, disabled: false }
    return null
  })
</script>

<header class="@container flex h-14 shrink-0 items-center gap-4 border-b border-line px-6 @3xl:px-8">
  <h1 class="min-w-0 flex-1 truncate text-[15px] font-medium text-fg">{title}</h1>
  <div class="flex shrink-0 items-center gap-2">
    <YearSelect />
    {#if report}
      <Button
        disabled={report.disabled}
        aria-label={report.label}
        onclick={() => app.openDocument(report.doc, `${report.label} ${app.year}`)}
      >
        <FileText size={16} strokeWidth={1.5} />
        <span class="hidden @3xl:inline">{report.label}</span>
      </Button>
    {/if}
    {#if app.page === 'depenses'}
      <Button variant="primary" title="Ctrl N" aria-label={t('expense.dialog_new')} onclick={() => app.recordExpense()}>
        <Plus size={16} strokeWidth={1.5} />
        <span class="hidden @xl:inline">{t('expense.dialog_new')}</span>
      </Button>
    {:else}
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
    {/if}
  </div>
</header>
