<script lang="ts">
  import { CalendarPlus } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorText, type FiscalYear } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import MoneyInput from '../../lib/components/MoneyInput.svelte'
  import { app } from '../../lib/stores/app.svelte'

  let years = $state<FiscalYear[]>([])
  let confirm = $state(false)
  const next = $derived((years[0]?.year ?? new Date().getFullYear()) + 1)
  const first = $derived(years.at(-1)?.year)

  async function load() {
    years = await api.listFiscalYears()
  }
  onMount(load)

  async function openNext() {
    try {
      const y = await api.openNextYear()
      confirm = false
      await Promise.all([load(), app.refreshYears()])
      app.year = y
      app.toast(`Exercice ${y} ouvert`)
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }

  async function setOpening(year: number, amount: number) {
    await api.setOpeningBalance(year, amount)
    app.toast("Solde d'ouverture enregistré")
    await load()
  }
</script>

<section class="max-w-[760px] rounded-card border border-line bg-card shadow-sm">
  <header class="flex items-center justify-between gap-4 border-b border-line px-6 py-4">
    <div>
      <h2 class="text-[15px] font-medium text-fg">Exercices</h2>
      <p class="mt-0.5 text-sm text-fg-2">Chaque exercice a ses propres cotisations et paiements</p>
    </div>
    <Button size="sm" onclick={() => (confirm = true)}>
      <CalendarPlus size={16} strokeWidth={1.5} />Ouvrir l'exercice <span class="font-mono">{next}</span>
    </Button>
  </header>
  <table class="data-table">
    <thead>
      <tr><th class="pl-6">Exercice</th><th>État</th><th class="num w-56 pr-6">Solde d'ouverture</th></tr>
    </thead>
    <tbody>
      {#each years as y (y.year)}
        <tr>
          <td class="pl-6 font-mono tabular-nums">{y.year}</td>
          <td class="text-fg-2">{y.closed ? 'Clôturé' : 'Ouvert'}</td>
          <td class="pr-6">
            <div class="flex justify-end">
              {#if y.year === first}
                <MoneyInput compact label="Solde d'ouverture {y.year}" value={y.openingBalance} oncommit={(v) => setOpening(y.year, v)} />
              {:else}
                <span class="font-mono text-sm text-fg-3 tabular-nums" title="Reporté depuis l'exercice précédent">Report automatique</span>
              {/if}
            </div>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
  <p class="border-t border-line px-6 py-3.5 text-[13px] text-fg-3">
    Le solde d'ouverture se saisit sur le premier exercice uniquement : les suivants reprennent le solde de l'année précédente
  </p>
</section>

<Dialog bind:open={confirm} title="Ouvrir l'exercice {next}" description="Les cotisations de {next - 1} sont reprises et restent modifiables">
  <p class="text-sm text-fg-2">
    Les paiements de {next - 1} ne sont pas modifiés. Les montants restant dus en {next - 1} apparaîtront comme arriérés.
  </p>
  {#snippet footer()}
    <Button variant="ghost" onclick={() => (confirm = false)}>Annuler</Button>
    <Button variant="primary" onclick={openNext}>Ouvrir {next}</Button>
  {/snippet}
</Dialog>
