<script lang="ts">
  import { PAYMENT_METHODS } from '../api'
  import { t } from '../i18n/index.svelte'
  import { methodLabel } from '../labels'

  let { value = $bindable() }: { value: string } = $props()
  const id = $props.id()
  // An imported payment may carry a method that is not in the list.
  const methods = $derived([...new Set<string>([...PAYMENT_METHODS, value])])
</script>

<div class="flex flex-col gap-1.5">
  <label for={id} class="text-[13px] font-medium text-fg-2">{t('payment.method')}</label>
  <select {id} class="select" bind:value>
    {#each methods as m (m)}<option value={m}>{methodLabel(m)}</option>{/each}
  </select>
</div>
