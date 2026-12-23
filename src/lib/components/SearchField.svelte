<script lang="ts">
  import { Search } from '@lucide/svelte'
  import { t } from '../i18n/index.svelte'

  let { value = $bindable(), placeholder }: { value: string; placeholder: string } = $props()
</script>

<label class="relative block w-60">
  <span class="sr-only">{t('common.search')}</span>
  <Search size={16} strokeWidth={1.5} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-fg-3" />
  <input
    bind:value
    {placeholder}
    autocomplete="off"
    spellcheck="false"
    class="search h-9 w-full rounded-control border border-line-strong bg-card pr-3 pl-9 text-sm placeholder:text-fg-3"
  />
</label>

<style>
  .search:focus-visible {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
