<script lang="ts">
  // On/off switch. `label` names it for screen readers when no visible label sits next to it.
  let {
    checked,
    label,
    onchange,
    disabled = false,
  }: { checked: boolean; label: string; onchange: (on: boolean) => void; disabled?: boolean } = $props()
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  title={label}
  {disabled}
  class="track relative inline-flex h-5 w-9 shrink-0 items-center rounded-full disabled:opacity-50 {checked
    ? 'bg-accent'
    : 'bg-line-strong'}"
  onclick={() => onchange(!checked)}
>
  <span class="knob absolute left-0.5 size-4 rounded-full bg-white shadow-sm {checked ? 'translate-x-4' : ''}"></span>
</button>

<style>
  .track {
    transition: background-color var(--dur-fast) var(--ease-out);
  }
  .knob {
    transition: transform var(--dur-menu) var(--ease-out);
  }
</style>
