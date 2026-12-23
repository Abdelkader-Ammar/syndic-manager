<script lang="ts">
  import { t } from '../i18n/index.svelte'
  import { CATEGORY_COLORS } from '../palette'

  let { label, value = $bindable() }: { label: string; value: string } = $props()
</script>

<div role="group" aria-label={label}>
  <div class="text-[13px] font-medium text-fg-2">{label}</div>
  <div class="mt-2 flex flex-wrap gap-2">
    {#each CATEGORY_COLORS as p (p.hex)}
      <button
        type="button"
        class="swatch size-7 rounded-full"
        style="background:{p.hex}"
        aria-label={t(p.name)}
        aria-pressed={value === p.hex}
        onclick={() => (value = p.hex)}
      ></button>
    {/each}
  </div>
</div>

<style>
  .swatch {
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 4px var(--line-strong);
  }
</style>
