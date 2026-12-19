<script lang="ts">
  import type { Status } from '../api'
  import { STATUS_COLOR } from '../labels'

  // How much of the year's dues is paid: one thin line, filled in the status colour.
  let { due, paid, status }: { due: number; paid: number; status: Status } = $props()
  const share = $derived(status === 'paid' ? 1 : due > 0 ? Math.min(1, paid / due) : 0)
</script>

<span class="block h-1 w-full overflow-hidden rounded-full bg-raised" aria-hidden="true">
  <span class="fill block h-full origin-left rounded-full" style="transform: scaleX({share}); background: {STATUS_COLOR[status]}"></span>
</span>

<style>
  .fill {
    animation: paid-in 600ms var(--ease-out) both;
  }
  @keyframes paid-in {
    from {
      transform: scaleX(0);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .fill {
      animation: none;
    }
  }
</style>
