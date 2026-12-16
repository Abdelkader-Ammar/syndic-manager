<script lang="ts">
  import { ReceiptText } from '@lucide/svelte'
  import EmptyState from '../lib/components/EmptyState.svelte'
</script>

<div class="rounded-card border border-line bg-card shadow-sm">
  <EmptyState
    icon={ReceiptText}
    title="Le suivi des dépenses arrive dans une prochaine version"
    text="Les dépenses seront déduites des encaissements pour calculer le solde de chaque exercice"
  />
</div>
