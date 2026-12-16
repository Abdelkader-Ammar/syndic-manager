<script lang="ts">
  import { Building2, Search } from '@lucide/svelte'
  import Button from '../lib/components/Button.svelte'
  import EmptyState from '../lib/components/EmptyState.svelte'
  import Segmented from '../lib/components/Segmented.svelte'
  import { t } from '../lib/i18n/index.svelte'
  import { app } from '../lib/stores/app.svelte'

  let view = $state<'plan' | 'proprietaires' | 'journal'>('plan')
</script>

<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
  <Segmented
    label={t('income.view')}
    bind:value={view}
    options={[
      { value: 'plan', label: t('income.view_plan') },
      { value: 'proprietaires', label: t('income.view_owners') },
      { value: 'journal', label: t('income.view_journal') },
    ]}
  />
  <label class="relative block w-full max-w-72">
    <span class="sr-only">{t('common.search')}</span>
    <Search size={16} strokeWidth={1.5} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-fg-3" />
    <input
      disabled
      placeholder={t('income.search_placeholder')}
      class="h-9 w-full rounded-control border border-line-strong bg-card pr-3 pl-9 text-sm placeholder:text-fg-3 disabled:opacity-60"
    />
  </label>
</div>

<div class="rounded-card border border-line bg-card shadow-sm">
  <EmptyState icon={Building2} title={t('income.empty_title')} text={t('income.empty_text')}>
    {#snippet action()}
      <Button onclick={() => app.openSettings('logements')}>{t('settings.units')}</Button>
    {/snippet}
  </EmptyState>
</div>
