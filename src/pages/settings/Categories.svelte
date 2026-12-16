<script lang="ts">
  import { Pencil, Plus, Tags } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorText, type Category } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import EmptyState from '../../lib/components/EmptyState.svelte'
  import Field from '../../lib/components/Field.svelte'
  import IconButton from '../../lib/components/IconButton.svelte'
  import MoneyInput from '../../lib/components/MoneyInput.svelte'
  import { CATEGORY_COLORS } from '../../lib/palette'
  import { app } from '../../lib/stores/app.svelte'

  let { onchange }: { onchange?: (list: Category[]) => void } = $props()

  let list = $state<Category[]>([])
  let loaded = $state(false)

  let editing = $state<Category | null>(null)
  let open = $state(false)
  let name = $state('')
  let color = $state(CATEGORY_COLORS[0].hex)
  let error = $state<string | null>(null)

  async function load() {
    list = await api.listCategories(app.year)
    loaded = true
    onchange?.(list)
  }

  onMount(load)
  $effect(() => {
    void app.year
    if (loaded) load()
  })

  function edit(c: Category | null) {
    editing = c
    name = c?.name ?? ''
    color = c?.color ?? CATEGORY_COLORS[list.length % CATEGORY_COLORS.length].hex
    error = null
    open = true
  }

  async function save() {
    try {
      if (editing) await api.updateCategory(editing.id, name, color)
      else await api.createCategory(name, color)
      open = false
      await load()
    } catch (e) {
      error = errorText(e)
    }
  }

  async function remove() {
    if (!editing) return
    try {
      await api.deleteCategory(editing.id)
      open = false
      app.toast('Catégorie supprimée')
      await load()
    } catch (e) {
      error = errorText(e)
    }
  }

  async function setFee(c: Category, amount: number) {
    try {
      await api.setCategoryFee(app.year, c.id, amount)
      app.toast(`Cotisation ${app.year} enregistrée pour ${c.name}`)
      await load()
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }
</script>

<section class="max-w-[860px] rounded-card border border-line bg-card shadow-sm">
  <header class="flex items-center justify-between gap-4 border-b border-line px-6 py-4">
    <div>
      <h2 class="text-[15px] font-medium text-fg">Catégories et cotisations</h2>
      <p class="mt-0.5 text-sm text-fg-2">Cotisation annuelle par type de logement pour l'exercice <span class="font-mono">{app.year}</span></p>
    </div>
    <Button size="sm" onclick={() => edit(null)}><Plus size={16} strokeWidth={1.5} />Ajouter une catégorie</Button>
  </header>

  {#if loaded && list.length === 0}
    <EmptyState icon={Tags} title="Aucune catégorie" text="Par exemple : villa, appartement, local commercial. Chaque catégorie a sa propre cotisation annuelle" />
  {:else}
    <table class="data-table">
      <thead>
        <tr>
          <th class="pl-6">Catégorie</th>
          <th class="num w-28">Logements</th>
          <th class="num w-52">Cotisation {app.year}</th>
          <th class="w-14 pr-4"></th>
        </tr>
      </thead>
      <tbody>
        {#each list as c (c.id)}
          <tr>
            <td class="pl-6">
              <span class="flex items-center gap-2.5">
                <span class="size-2.5 shrink-0 rounded-full" style="background:{c.color}"></span>{c.name}
              </span>
            </td>
            <td class="num text-fg-2">{c.unitCount}</td>
            <td class="py-1.5"><div class="flex justify-end"><MoneyInput compact label="Cotisation {c.name}" value={c.fee} oncommit={(v) => setFee(c, v)} /></div></td>
            <td class="pr-4"><IconButton icon={Pencil} label="Modifier {c.name}" onclick={() => edit(c)} /></td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<Dialog bind:open title={editing ? 'Modifier la catégorie' : 'Nouvelle catégorie'}>
  <div class="flex flex-col gap-4">
    <Field label="Nom" bind:value={name} placeholder="Villa" autofocus />
    <div>
      <div class="text-[13px] font-medium text-fg-2">Couleur</div>
      <div class="mt-2 flex flex-wrap gap-2">
        {#each CATEGORY_COLORS as p (p.hex)}
          <button
            class="swatch size-7 rounded-full"
            style="background:{p.hex}"
            aria-label={p.name}
            aria-pressed={color === p.hex}
            onclick={() => (color = p.hex)}
          ></button>
        {/each}
      </div>
    </div>
    {#if error}<p class="text-sm text-neg">{error}</p>{/if}
  </div>
  {#snippet footer()}
    {#if editing}
      <Button variant="ghost" class="mr-auto hover:text-neg" onclick={remove}>Supprimer</Button>
    {/if}
    <Button variant="ghost" onclick={() => (open = false)}>Annuler</Button>
    <Button variant="primary" onclick={save}>Enregistrer</Button>
  {/snippet}
</Dialog>

<style>
  .swatch {
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
    transition: box-shadow var(--dur-fast) var(--ease-out);
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 4px var(--line-strong);
  }
</style>
