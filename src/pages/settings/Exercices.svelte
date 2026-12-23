<script lang="ts">
  import { CalendarPlus, FileClock, History, Landmark, Trash2 } from '@lucide/svelte'
  import { untrack } from 'svelte'
  import { api, errorText, type BankReading, type FiscalYear } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import HistoryImport from '../../lib/components/HistoryImport.svelte'
  import IconButton from '../../lib/components/IconButton.svelte'
  import SkeletonRows from '../../lib/components/SkeletonRows.svelte'
  import { formatDate } from '../../lib/format'
  import { i18n, t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'

  let years = $state<FiscalYear[]>([])
  let readings = $state<BankReading[]>([])
  let loaded = $state(false)
  let confirm = $state(false)
  let opening = $state(false)
  let confirmPrevious = $state(false)
  let importOpen = $state(false)
  const previous = $derived((years.at(-1)?.year ?? new Date().getFullYear()) - 1)
  const next = $derived((years[0]?.year ?? new Date().getFullYear()) + 1)

  async function load() {
    ;[years, readings] = await Promise.all([api.listFiscalYears(), api.listBankReadings()])
    loaded = true
  }
  // On mount, and whenever the data changes, here or on another PC.
  $effect(() => {
    void app.dataVersion
    untrack(load)
  })

  async function openNext() {
    opening = true
    try {
      const y = await api.openNextYear()
      confirm = false
      await Promise.all([load(), app.refreshYears()])
      app.year = y
      app.toast(t('years.opened', { year: y }))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      opening = false
    }
  }

  async function addPrevious() {
    opening = true
    try {
      const y = await api.openPreviousYear()
      confirmPrevious = false
      await Promise.all([load(), app.refreshYears()])
      app.toast(t('years.added', { year: y }))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      opening = false
    }
  }

  async function historyImported(r: { year: number; payments: number }) {
    importOpen = false
    await Promise.all([load(), app.refreshYears(), app.changed()])
    app.toast(t('hist.done', { payments: r.payments, year: r.year }))
  }

  // ---- delete a fiscal year: confirmed by typing the sentence shown in the dialog
  let deleting = $state<FiscalYear | null>(null)
  let deleteOpen = $state(false)
  let typed = $state('')
  let removing = $state(false)
  const phrase = $derived(deleting ? t('years.delete_phrase', { year: deleting.year }) : '')
  const squash = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
  const phraseOk = $derived(!!deleting && squash(typed) === squash(phrase))

  function askDelete(y: FiscalYear) {
    deleting = y
    typed = ''
    deleteOpen = true
  }

  async function removeYear() {
    if (!deleting || !phraseOk) return
    const year = deleting.year
    removing = true
    try {
      await api.deleteFiscalYear(year)
      deleteOpen = false
      await Promise.all([load(), app.refreshYears()])
      if (app.year === year) app.year = app.years[0]
      await app.changed()
      app.toast(t('years.deleted', { year }))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      removing = false
    }
  }

  // ---- money in the bank
  async function removeReading(date: string) {
    try {
      await api.deleteBankReading(date)
      app.toast(t('bank.deleted'))
      await app.changed()
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }
</script>

<section class="mb-5 max-w-[760px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
    <div class="min-w-0 flex-1">
      <h2 class="text-[15px] font-medium text-fg">{t('bank.title')}</h2>
      <p class="mt-0.5 text-sm text-fg-2">{t('bank.text')}</p>
    </div>
    <Button size="sm" onclick={() => (app.bankOpen = true)}><Landmark size={16} strokeWidth={1.5} />{t('bank.update')}</Button>
  </header>
  {#if readings.length}
    <ul>
      {#each readings as r (r.date)}
        <li class="flex h-12 items-center gap-4 border-t border-line pr-4 pl-6 text-sm">
          <span class="flex-1 tabular-nums text-fg-2">{t('bank.on', { date: formatDate(r.date, i18n.locale) })}</span>
          <span class="font-medium tabular-nums text-fg">{app.money(r.amount)}</span>
          <IconButton
            icon={Trash2}
            tone="danger"
            label={t('bank.delete', { date: formatDate(r.date, i18n.locale) })}
            onclick={() => removeReading(r.date)}
          />
        </li>
      {/each}
    </ul>
  {:else}
    <p class="border-t border-line px-6 py-3.5 text-[13px] text-fg-3">{t('bank.none')}</p>
  {/if}
</section>

<section class="max-w-[760px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
    <h2 class="text-[15px] font-medium text-fg">{t('years.title')}</h2>
    <div class="flex flex-wrap gap-2">
      <Button size="sm" onclick={() => (confirmPrevious = true)} disabled={!loaded}>
        <History size={16} strokeWidth={1.5} />{t('years.add_previous', { year: previous })}
      </Button>
      <Button size="sm" onclick={() => (confirm = true)} disabled={!loaded}>
        <CalendarPlus size={16} strokeWidth={1.5} />{t('years.open_next', { year: next })}
      </Button>
    </div>
  </header>
  {#if !loaded}
    <SkeletonRows rows={2} cols={3} />
  {:else}
    <div class="overflow-x-auto">
      <table class="data-table min-w-[480px]">
        <thead>
          <tr
            ><th class="pl-6">{t('years.col_year')}</th><th>{t('years.col_status')}</th><th class="num w-56 pr-6"
              >{t('years.col_opening')}</th
            ><th class="w-14 pr-4"></th></tr
          >
        </thead>
        <tbody>
          {#each years as y (y.year)}
            <tr>
              <td class="pl-6 tabular-nums">{y.year}</td>
              <td class="text-fg-2">{y.closed ? t('years.closed') : t('years.open')}</td>
              <td class="num pr-6">{y.opening === null ? '—' : app.money(y.opening)}</td>
              <td class="pr-4">
                <IconButton
                  icon={Trash2}
                  tone="danger"
                  label={t('years.delete', { year: y.year })}
                  disabled={years.length === 1}
                  onclick={() => askDelete(y)}
                />
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<section class="mt-5 max-w-[760px] rounded-card border border-line bg-card shadow-sm">
  <div class="flex flex-wrap items-center justify-between gap-3 px-6 py-4">
    <div>
      <h2 class="text-[15px] font-medium text-fg">{t('years.import_history')}</h2>
      <p class="mt-0.5 text-sm text-fg-2">{t('data.import_desc')}</p>
    </div>
    <Button size="sm" onclick={() => (importOpen = true)}><FileClock size={16} strokeWidth={1.5} />{t('import.choose')}</Button>
  </div>
</section>

<Dialog bind:open={confirmPrevious} title={t('years.add_previous', { year: previous })}>
  <p class="text-sm text-fg-2">{t('years.add_previous_desc', { next: previous + 1 })}</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (confirmPrevious = false)} disabled={opening}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={addPrevious} loading={opening}>{t('years.add_previous', { year: previous })}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={importOpen} width={880} title={t('years.import_history')}>
  {#if importOpen}<HistoryImport onimported={historyImported} />{/if}
</Dialog>

<Dialog bind:open={confirm} title={t('years.open_next', { year: next })} description={t('years.confirm_desc', { prev: next - 1 })}>
  <p class="text-sm text-fg-2">{t('years.confirm_text', { prev: next - 1 })}</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (confirm = false)} disabled={opening}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={openNext} loading={opening}>{t('years.open_next', { year: next })}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={deleteOpen} title={t('years.delete', { year: deleting?.year ?? '' })} onclose={() => (deleting = null)}>
  {#if deleting}
    <p class="text-sm text-fg-2">
      {t('years.delete_text', { payments: deleting.payments, total: app.money(deleting.total) })}
    </p>
    <p class="mt-3 text-sm text-fg-2">{t('years.delete_backup')}</p>
    <label class="mt-5 block text-sm text-fg" for="delete-confirm">
      {t('years.delete_type')} <span class="font-mono font-medium select-all">{phrase}</span>
    </label>
    <input
      id="delete-confirm"
      class="input mt-2 h-9 w-full rounded-control border border-line-strong bg-card px-3 font-mono text-sm text-fg"
      autocomplete="off"
      spellcheck="false"
      bind:value={typed}
      onkeydown={(e) => e.key === 'Enter' && phraseOk && removeYear()}
    />
  {/if}
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (deleteOpen = false)} disabled={removing}>{t('common.cancel')}</Button>
    <Button variant="danger" onclick={removeYear} loading={removing} disabled={!phraseOk}>
      {t('years.delete', { year: deleting?.year ?? '' })}
    </Button>
  {/snippet}
</Dialog>
