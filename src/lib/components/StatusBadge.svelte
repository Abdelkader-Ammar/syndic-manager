<script lang="ts">
  import type { Status } from '../api'
  import { STATUS_COLOR, statusLabel } from '../labels'

  // Status as a word in its colour; no dot, no pill.
  let { status, compact = false }: { status: Status; compact?: boolean } = $props()
</script>

<span class="font-medium whitespace-nowrap {compact ? 'text-xs' : 'text-[13px]'}" style="color:{STATUS_COLOR[status]}">
  {statusLabel(status)}
</span>
