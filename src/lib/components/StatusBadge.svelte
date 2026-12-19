<script lang="ts">
  import type { Status } from '../api'
  import { STATUS_COLOR, statusLabel } from '../labels'

  // Status as a small progress circle and a neutral word: empty ring when unpaid, half filled when
  // partial, full with a check when paid, dashed when exempt.
  let { status, compact = false }: { status: Status; compact?: boolean } = $props()
  const color = $derived(STATUS_COLOR[status])
</script>

<span class="inline-flex items-center gap-1.5 whitespace-nowrap text-fg-2 {compact ? 'text-xs' : 'text-[13px]'}">
  <svg width="14" height="14" viewBox="0 0 16 16" class="shrink-0" aria-hidden="true">
    {#if status === 'paid'}
      <circle cx="8" cy="8" r="7" fill={color} />
      <path d="M5 8.2 7.1 10.2 11 6" fill="none" stroke="#fff" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
    {:else if status === 'partial'}
      <circle cx="8" cy="8" r="6.25" fill="none" stroke={color} stroke-width="1.5" />
      <path d="M8 4.25a3.75 3.75 0 0 1 0 7.5Z" fill={color} />
    {:else if status === 'unpaid'}
      <circle cx="8" cy="8" r="6.25" fill="none" stroke={color} stroke-width="1.5" />
    {:else}
      <circle cx="8" cy="8" r="6.25" fill="none" stroke={color} stroke-width="1.5" stroke-dasharray="2.5 2" />
    {/if}
  </svg>
  {statusLabel(status)}
</span>
