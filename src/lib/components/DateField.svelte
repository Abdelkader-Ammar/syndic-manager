<script lang="ts">
  import { Calendar } from '@lucide/svelte'
  import { formatDate, parseDate } from '../format'
  import { i18n, t } from '../i18n/index.svelte'

  // Day / month / year whatever the language of Windows (the browser's own field follows it). `value`
  // is YYYY-MM-DD, empty while what is typed is not a date; the server side refuses it then.
  let { label, value = $bindable(), type = 'date', max }: { label: string; value: string; type?: 'date' | 'month'; max?: string } = $props()
  const id = $props.id()

  let text = $state('')
  let focused = $state(false)
  const invalid = $derived(!focused && !value)
  let picker = $state<HTMLInputElement>()

  $effect(() => {
    if (!focused && value) text = formatDate(value, i18n.locale)
  })

  function typing(e: Event & { currentTarget: HTMLInputElement }) {
    // The slashes come by themselves after the day and the month.
    const added = (e as unknown as InputEvent).inputType?.startsWith('insert')
    if (added && e.currentTarget.selectionStart === text.length) {
      text = text.replace('//', '/')
      if (/^(\d{2}|\d{1,2}\/\d{2})$/.test(text)) text += '/'
    }
    value = parseDate(text) ?? ''
  }
</script>

<div class="flex flex-col gap-1.5">
  <label for={id} class="text-[13px] font-medium text-fg-2">{label}</label>
  {#if type === 'month'}
    <input {id} type="month" {max} bind:value class="date h-9 rounded-control border border-line-strong bg-card px-3 text-sm text-fg" />
  {:else}
    <div class="relative">
      <!-- Only there for its calendar. -->
      <input
        bind:this={picker}
        type="date"
        {max}
        bind:value
        tabindex="-1"
        aria-hidden="true"
        class="pointer-events-none absolute inset-0 h-9 w-full opacity-0"
      />
      <input
        {id}
        bind:value={text}
        inputmode="numeric"
        autocomplete="off"
        maxlength="10"
        placeholder={t('common.date_format')}
        aria-invalid={invalid}
        oninput={typing}
        onfocus={() => (focused = true)}
        onblur={() => (focused = false)}
        class="date relative h-9 w-full rounded-control border bg-card pr-10 pl-3 text-sm tabular-nums text-fg placeholder:text-fg-3
          {invalid ? 'border-neg' : 'border-line-strong'}"
      />
      <button
        type="button"
        class="open absolute top-0.5 right-0.5 grid size-8 place-items-center rounded-control text-fg-3 hover:text-fg"
        aria-label={t('common.calendar')}
        title={t('common.calendar')}
        onclick={() => picker?.showPicker()}
      >
        <Calendar size={16} strokeWidth={1.5} />
      </button>
    </div>
    {#if invalid}<p class="text-xs text-neg">{t('err.payment.invalid_date')}</p>{/if}
  {/if}
</div>

<style>
  .date,
  .open {
    transition:
      border-color var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
  }
  .date:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
