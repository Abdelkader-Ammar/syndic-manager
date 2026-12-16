<script lang="ts">
  import { ReceiptText } from '@lucide/svelte'
  import EmptyState from '../lib/components/EmptyState.svelte'
  import { t } from '../lib/i18n/index.svelte'
</script>

<div class="rounded-card border border-line bg-card shadow-sm">
  <EmptyState icon={ReceiptText} title={t('expenses.empty_title')} text={t('expenses.empty_text')} />
</div>
