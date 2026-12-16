<script lang="ts">
  import { CalendarPlus } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorText, type FiscalYear } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import MoneyInput from '../../lib/components/MoneyInput.svelte'
  import SkeletonRows from '../../lib/components/SkeletonRows.svelte'
  import { t } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'

  let years = $state<FiscalYear[]>([])
  let loaded = $state(false)
  let confirm = $state(false)
  let opening = $state(false)
  const next = $derived((years[0]?.year ?? new Date().getFullYear()) + 1)
  const first = $derived(years.at(-1)?.year)

  async function load() {
    years = await api.listFiscalYears()
    loaded = true
  }
  onMount(load)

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

  async function setOpening(year: number, amount: number) {
    try {
      await api.setOpeningBalance(year, amount)
      app.toast(t('years.opening_saved'))
      await load()
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }
</script>

<section class="max-w-[760px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
    <h2 class="text-[15px] font-medium text-fg">{t('years.title')}</h2>
    <Button size="sm" onclick={() => (confirm = true)} disabled={!loaded}>
      <CalendarPlus size={16} strokeWidth={1.5} />{t('years.open_next', { year: next })}
    </Button>
  </header>
  {#if !loaded}
    <SkeletonRows rows={2} cols={3} />
  {:else}
    <div class="overflow-x-auto">
      <table class="data-table min-w-[480px]">
        <thead>
          <tr><th class="pl-6">{t('years.col_year')}</th><th>{t('years.col_status')}</th><th class="num w-56 pr-6">{t('years.col_opening')}</th></tr>
        </thead>
        <tbody>
          {#each years as y (y.year)}
            <tr>
              <td class="pl-6 font-mono tabular-nums">{y.year}</td>
              <td class="text-fg-2">{y.closed ? t('years.closed') : t('years.open')}</td>
              <td class="pr-6">
                <div class="flex justify-end">
                  {#if y.year === first}
                    <MoneyInput compact label={t('years.opening_label', { year: y.year })} value={y.openingBalance} oncommit={(v) => setOpening(y.year, v)} />
                  {:else}
                    <span class="text-sm text-fg-3" title={t('years.carry_hint')}>{t('years.carry')}</span>
                  {/if}
                </div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
  <p class="border-t border-line px-6 py-3.5 text-[13px] text-fg-3">{t('years.footer')}</p>
</section>

<Dialog bind:open={confirm} title={t('years.open_next', { year: next })} description={t('years.confirm_desc', { prev: next - 1 })}>
  <p class="text-sm text-fg-2">{t('years.confirm_text', { prev: next - 1 })}</p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (confirm = false)} disabled={opening}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={openNext} loading={opening}>{t('years.open_next', { year: next })}</Button>
  {/snippet}
</Dialog>
