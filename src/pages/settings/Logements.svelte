<script lang="ts">
  import { Building2, ClipboardPaste, Pencil, Plus, Search, Users } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import { api, errorText, type Category, type ImportSummary, type Owner, type Unit } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import EmptyState from '../../lib/components/EmptyState.svelte'
  import Field from '../../lib/components/Field.svelte'
  import IconButton from '../../lib/components/IconButton.svelte'
  import PastePanel from '../../lib/components/PastePanel.svelte'
  import Segmented from '../../lib/components/Segmented.svelte'
  import { app } from '../../lib/stores/app.svelte'

  let tab = $state<'units' | 'owners'>('units')
  let units = $state<Unit[]>([])
  let owners = $state<Owner[]>([])
  let categories = $state<Category[]>([])
  let loaded = $state(false)
  let query = $state('')

  async function load() {
    ;[units, owners, categories] = await Promise.all([api.listUnits(), api.listOwners(), api.listCategories(app.year)])
    loaded = true
  }
  onMount(load)

  const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
  const shownUnits = $derived(
    query.trim()
      ? units.filter((u) => fold(`${u.code} ${u.block} ${u.categoryName} ${u.ownerName ?? ''}`).includes(fold(query.trim())))
      : units,
  )
  const shownOwners = $derived(
    query.trim() ? owners.filter((o) => fold(`${o.fullName} ${o.phone ?? ''} ${o.email ?? ''}`).includes(fold(query.trim()))) : owners,
  )

  // ---- paste
  let pasting = $state(false)
  function imported(s: ImportSummary) {
    pasting = false
    const parts = [
      s.unitsCreated && `${s.unitsCreated} logement${s.unitsCreated > 1 ? 's' : ''} créé${s.unitsCreated > 1 ? 's' : ''}`,
      s.unitsUpdated && `${s.unitsUpdated} mis à jour`,
      s.ownersCreated && `${s.ownersCreated} propriétaire${s.ownersCreated > 1 ? 's' : ''} ajouté${s.ownersCreated > 1 ? 's' : ''}`,
      s.categoriesCreated && `${s.categoriesCreated} catégorie${s.categoriesCreated > 1 ? 's' : ''} créée${s.categoriesCreated > 1 ? 's' : ''}`,
    ].filter(Boolean)
    app.toast(parts.join(', ') || 'Aucun changement')
    load()
  }

  // ---- unit dialog
  let unitOpen = $state(false)
  let unitEditing = $state<Unit | null>(null)
  let u = $state({ code: '', block: '', categoryId: 0, owner: '', active: true })
  let unitError = $state<string | null>(null)
  const derivedBlock = $derived(u.code.trim().split(/[-/]/)[0]?.trim() ?? '')

  function editUnit(x: Unit | null) {
    unitEditing = x
    u = {
      code: x?.code ?? '',
      block: x && x.block !== x.code.split(/[-/]/)[0] ? x.block : '',
      categoryId: x?.categoryId ?? categories[0]?.id ?? 0,
      owner: x?.ownerName ?? '',
      active: x?.active ?? true,
    }
    unitError = null
    unitOpen = true
  }

  async function saveUnit() {
    try {
      const ownerId = u.owner.trim() ? await api.ensureOwner(u.owner) : null
      const input = { code: u.code, block: u.block, categoryId: u.categoryId, ownerId, active: u.active }
      if (unitEditing) await api.updateUnit(unitEditing.id, input)
      else await api.createUnit(input)
      unitOpen = false
      await load()
    } catch (e) {
      unitError = errorText(e)
    }
  }

  async function deleteUnit() {
    if (!unitEditing) return
    try {
      await api.deleteUnit(unitEditing.id)
      unitOpen = false
      app.toast(`Logement ${unitEditing.code} supprimé`)
      await load()
    } catch (e) {
      unitError = errorText(e)
    }
  }

  // ---- owner dialog
  let ownerOpen = $state(false)
  let ownerEditing = $state<Owner | null>(null)
  let o = $state({ fullName: '', phone: '', email: '' })
  let ownerError = $state<string | null>(null)

  function editOwner(x: Owner | null) {
    ownerEditing = x
    o = { fullName: x?.fullName ?? '', phone: x?.phone ?? '', email: x?.email ?? '' }
    ownerError = null
    ownerOpen = true
  }

  async function saveOwner() {
    try {
      const input = { fullName: o.fullName, phone: o.phone || null, email: o.email || null }
      if (ownerEditing) await api.updateOwner(ownerEditing.id, input)
      else await api.createOwner(input)
      ownerOpen = false
      await load()
    } catch (e) {
      ownerError = errorText(e)
    }
  }

  async function deleteOwner() {
    if (!ownerEditing) return
    await api.deleteOwner(ownerEditing.id)
    ownerOpen = false
    app.toast('Propriétaire supprimé')
    await load()
  }
</script>

<div class="mb-4 flex items-center justify-between gap-4">
  <div class="flex items-center gap-3">
    <Segmented
      label="Liste"
      bind:value={tab}
      options={[
        { value: 'units', label: `Logements · ${units.length}` },
        { value: 'owners', label: `Propriétaires · ${owners.length}` },
      ]}
    />
  </div>
  <div class="flex items-center gap-2">
    <label class="relative block w-64">
      <span class="sr-only">Rechercher</span>
      <Search size={16} strokeWidth={1.5} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-fg-3" />
      <input
        bind:value={query}
        placeholder="Rechercher"
        class="search h-9 w-full rounded-control border border-line-strong bg-card pr-3 pl-9 text-sm placeholder:text-fg-3"
      />
    </label>
    {#if tab === 'units'}
      <Button onclick={() => (pasting = true)} disabled={!loaded}><ClipboardPaste size={16} strokeWidth={1.5} />Coller depuis Excel</Button>
      <Button variant="primary" onclick={() => editUnit(null)} disabled={categories.length === 0} title={categories.length ? undefined : "Créez d'abord une catégorie"}>
        <Plus size={16} strokeWidth={1.5} />Ajouter
      </Button>
    {:else}
      <Button variant="primary" onclick={() => editOwner(null)}><Plus size={16} strokeWidth={1.5} />Ajouter</Button>
    {/if}
  </div>
</div>

<section class="overflow-hidden rounded-card border border-line bg-card shadow-sm">
  {#if tab === 'units'}
    {#if loaded && units.length === 0}
      <EmptyState icon={Building2} title="Aucun logement" text="Ajoutez-les un par un ou collez la liste depuis Excel : logement, propriétaire, catégorie">
        {#snippet action()}<Button onclick={() => (pasting = true)}><ClipboardPaste size={16} strokeWidth={1.5} />Coller depuis Excel</Button>{/snippet}
      </EmptyState>
    {:else}
      <table class="data-table">
        <thead>
          <tr><th class="w-32 pl-6">Logement</th><th class="w-24">Bloc</th><th>Catégorie</th><th>Propriétaire</th><th class="w-24">État</th><th class="w-14 pr-4"></th></tr>
        </thead>
        <tbody>
          {#each shownUnits as x (x.id)}
            <tr class={x.active ? '' : 'text-fg-3'}>
              <td class="pl-6 font-mono">{x.code}</td>
              <td class="font-mono text-fg-2">{x.block}</td>
              <td>
                <span class="flex items-center gap-2.5"><span class="size-2 shrink-0 rounded-full" style="background:{x.categoryColor}"></span>{x.categoryName}</span>
              </td>
              <td class={x.ownerName ? '' : 'text-fg-3'}>{x.ownerName ?? 'Sans propriétaire'}</td>
              <td class="text-fg-2">{x.active ? 'Actif' : 'Inactif'}</td>
              <td class="pr-4"><IconButton icon={Pencil} label="Modifier {x.code}" onclick={() => editUnit(x)} /></td>
            </tr>
          {:else}
            <tr><td colspan="6" class="pl-6 text-fg-3">Aucun résultat pour « {query} »</td></tr>
          {/each}
        </tbody>
      </table>
    {/if}
  {:else if loaded && owners.length === 0}
    <EmptyState icon={Users} title="Aucun propriétaire" text="Ils sont créés automatiquement quand vous collez vos logements, ou un par un ici" />
  {:else}
    <table class="data-table">
      <thead>
        <tr><th class="pl-6">Nom</th><th>Téléphone</th><th>E-mail</th><th class="num w-28">Logements</th><th class="w-14 pr-4"></th></tr>
      </thead>
      <tbody>
        {#each shownOwners as x (x.id)}
          <tr>
            <td class="pl-6">{x.fullName}</td>
            <td class="font-mono text-[13px] text-fg-2">{x.phone ?? '—'}</td>
            <td class="text-fg-2">{x.email ?? '—'}</td>
            <td class="num text-fg-2">{x.unitCount}</td>
            <td class="pr-4"><IconButton icon={Pencil} label="Modifier {x.fullName}" onclick={() => editOwner(x)} /></td>
          </tr>
        {:else}
          <tr><td colspan="5" class="pl-6 text-fg-3">Aucun résultat pour « {query} »</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<Dialog bind:open={pasting} width={960} title="Coller depuis Excel" description="Sélectionnez les colonnes logement, propriétaire et catégorie dans Excel, copiez, puis collez ici">
  <PastePanel onimported={imported} oncancel={() => (pasting = false)} />
</Dialog>

<Dialog bind:open={unitOpen} title={unitEditing ? `Logement ${unitEditing.code}` : 'Nouveau logement'}>
  <div class="grid grid-cols-2 gap-4">
    <Field label="Code" bind:value={u.code} mono placeholder="A-R-1" autofocus />
    <Field label="Bloc" bind:value={u.block} placeholder={derivedBlock || 'Automatique'} hint="Laissez vide pour le déduire du code" />
    <div class="col-span-2 flex flex-col gap-1.5">
      <label for="unit-cat" class="text-[13px] font-medium text-fg-2">Catégorie</label>
      <select id="unit-cat" class="select" bind:value={u.categoryId}>
        {#each categories as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
      </select>
    </div>
    <div class="col-span-2">
      <Field label="Propriétaire" bind:value={u.owner} list="owner-names" placeholder="Nom et prénom" hint="Un nouveau nom crée le propriétaire" />
      <datalist id="owner-names">{#each owners as x (x.id)}<option value={x.fullName}></option>{/each}</datalist>
    </div>
    <label class="col-span-2 flex items-center gap-2.5 text-sm text-fg">
      <input type="checkbox" bind:checked={u.active} class="size-4 accent-[var(--accent)]" />
      Logement actif
      <span class="text-fg-3">· un logement inactif n'a pas de cotisation</span>
    </label>
    {#if unitError}<p class="col-span-2 text-sm text-neg">{unitError}</p>{/if}
  </div>
  {#snippet footer()}
    {#if unitEditing}<Button variant="ghost" class="mr-auto hover:text-neg" onclick={deleteUnit}>Supprimer</Button>{/if}
    <Button variant="ghost" onclick={() => (unitOpen = false)}>Annuler</Button>
    <Button variant="primary" onclick={saveUnit}>Enregistrer</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={ownerOpen} title={ownerEditing ? 'Modifier le propriétaire' : 'Nouveau propriétaire'}>
  <div class="grid grid-cols-2 gap-4">
    <div class="col-span-2"><Field label="Nom et prénom" bind:value={o.fullName} autofocus /></div>
    <Field label="Téléphone" bind:value={o.phone} type="tel" />
    <Field label="E-mail" bind:value={o.email} type="email" />
    {#if ownerError}<p class="col-span-2 text-sm text-neg">{ownerError}</p>{/if}
  </div>
  {#snippet footer()}
    {#if ownerEditing}<Button variant="ghost" class="mr-auto hover:text-neg" onclick={deleteOwner}>Supprimer</Button>{/if}
    <Button variant="ghost" onclick={() => (ownerOpen = false)}>Annuler</Button>
    <Button variant="primary" onclick={saveOwner}>Enregistrer</Button>
  {/snippet}
</Dialog>

<style>
  .search:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
