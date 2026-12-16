<script lang="ts">
  import type { Status } from '../api'
  import { STATUS_COLOR, statusLabel } from '../labels'

  let { status, compact = false }: { status: Status; compact?: boolean } = $props()
</script>

<span class="inline-flex items-center gap-1.5 whitespace-nowrap {compact ? 'text-xs' : 'text-[13px]'}" style="color:{STATUS_COLOR[status]}">
  <span class="size-1.5 shrink-0 rounded-full" style="background:{STATUS_COLOR[status]}" aria-hidden="true"></span>
  {statusLabel(status)}
</span>
