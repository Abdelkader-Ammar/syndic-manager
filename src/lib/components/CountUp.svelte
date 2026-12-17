<script lang="ts">
  import { Tween } from 'svelte/motion'
  import { dur, ease } from '../motion'

  // A number that counts from its previous value to the new one. Screen readers get the final
  // value only; the counting text is hidden from them.
  let {
    value,
    format = (n: number) => String(Math.round(n)),
    step = 1,
  }: { value: number; format?: (n: number) => string; step?: number } = $props()

  const tween = new Tween(0, { duration: dur(700), easing: ease })
  $effect(() => {
    tween.target = value
  })
  // While counting, round to `step` (whole dinars for money) so decimals do not flicker.
  const shown = $derived(tween.current === value ? value : Math.round(tween.current / step) * step)
</script>

<span class="tabular-nums" aria-hidden="true">{format(shown)}</span><span class="sr-only">{format(value)}</span>
