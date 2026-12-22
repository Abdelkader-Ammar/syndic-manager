<script lang="ts">
  import { Building2, ChevronRight, ClipboardPaste, Pencil, Plus, Search, Users } from '@lucide/svelte'
  import { untrack } from 'svelte'
  import { api, errorText, type Category, type ImportSummary, type Owner, type Unit } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import EmptyState from '../../lib/components/EmptyState.svelte'
  import Field from '../../lib/components/Field.svelte'
  import IconButton from '../../lib/components/IconButton.svelte'
  import PastePanel from '../../lib/components/PastePanel.svelte'
  import Segmented from '../../lib/components/Segmented.svelte'
  import SkeletonRows from '../../lib/components/SkeletonRows.svelte'
  import { t, tn } from '../../lib/i18n/index.svelte'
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
    app.unitCount = units.length
  }
  // On mount, and when another PC changed something.
  $effect(() => {
    void app.syncVersion
    untrack(load)
  })

  const fold = (s: string) => s.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase()
  const q = $derived(fold(query.trim()))
  const shownUnits = $derived(
    q ? units.filter((u) => fold(`${u.code} ${u.block} ${u.categoryName} ${u.ownerName ?? ''}`).includes(q)) : units,
  )
  /**
   * Units by category (in category order); categories set "Par bloc" are split into blocks
   * in natural order (A2 before A10). Units keep their list order.
   */
  const blocks = $derived.by(() => {
    const out: { key: string; name: string; category: string; color: string; units: Unit[] }[] = []
    for (const c of categories) {
      const mine = shownUnits.filter((x) => x.categoryId === c.id)
      if (!mine.length) continue
      if (!c.groupByBlock) {
        out.push({ key: `${c.id}`, name: '', category: c.name, color: c.color, units: mine })
        continue
      }
      const names = [...new Set(mine.map((x) => x.block))].sort((a, b) =>
        a === '' ? 1 : b === '' ? -1 : a.localeCompare(b, undefined, { numeric: true }),
      )
      for (const n of names)
        out.push({ key: `${c.id}:${n}`, name: n, category: c.name, color: c.color, units: mine.filter((x) => x.block === n) })
    }
    return out
  })
  const grouped = (b: { key: string }) => b.key.includes(':')
  let collapsed = $state<Record<string, boolean>>({})
  const shownOwners = $derived(q ? owners.filter((o) => fold(`${o.fullName} ${o.phone ?? ''} ${o.email ?? ''}`).includes(q)) : owners)

  // ---- paste
  let pasting = $state(false)
  function imported(s: ImportSummary) {
    pasting = false
    const parts = [
      s.unitsCreated && tn('units.created', s.unitsCreated),
      s.unitsUpdated && t('units.updated', { n: s.unitsUpdated }),
      s.ownersCreated && tn('units.owners_added', s.ownersCreated),
      s.categoriesCreated && tn('units.categories_created', s.categoriesCreated),
    ].filter(Boolean)
    app.toast(parts.join(', ') || t('units.no_change'))
    load()
  }

  // ---- unit dialog
  let unitOpen = $state(false)
  let unitEditing = $state<Unit | null>(null)
  let u = $state({ code: '', block: '', categoryId: 0, owner: '', active: true })
  let unitError = $state<string | null>(null)
  let unitBusy = $state(false)
  let confirmUnitDelete = $state(false)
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
    confirmUnitDelete = false
    unitOpen = true
  }

  async function saveUnit() {
    unitBusy = true
    try {
      const ownerId = u.owner.trim() ? await api.ensureOwner(u.owner) : null
      const input = { code: u.code, block: u.block, categoryId: u.categoryId, ownerId, active: u.active }
      if (unitEditing) await api.updateUnit(unitEditing.id, input)
      else await api.createUnit(input)
      unitOpen = false
      await load()
    } catch (e) {
      unitError = errorText(e)
    } finally {
      unitBusy = false
    }
  }

  async function deleteUnit() {
    if (!unitEditing) return
    if (!confirmUnitDelete) return void (confirmUnitDelete = true)
    unitBusy = true
    try {
      await api.deleteUnit(unitEditing.id)
      unitOpen = false
      app.toast(t('units.deleted', { code: unitEditing.code }))
      await load()
    } catch (e) {
      unitError = errorText(e)
    } finally {
      unitBusy = false
    }
  }

  // ---- owner dialog
  let ownerOpen = $state(false)
  let ownerEditing = $state<Owner | null>(null)
  let o = $state({ fullName: '', phone: '', email: '' })
  let ownerError = $state<string | null>(null)
  let ownerBusy = $state(false)
  let confirmOwnerDelete = $state(false)

  function editOwner(x: Owner | null) {
    ownerEditing = x
    o = { fullName: x?.fullName ?? '', phone: x?.phone ?? '', email: x?.email ?? '' }
    ownerError = null
    confirmOwnerDelete = false
    ownerOpen = true
  }

  async function saveOwner() {
    ownerBusy = true
    try {
      const input = { fullName: o.fullName, phone: o.phone || null, email: o.email || null }
      if (ownerEditing) await api.updateOwner(ownerEditing.id, input)
      else await api.createOwner(input)
      ownerOpen = false
      await load()
    } catch (e) {
      ownerError = errorText(e)
    } finally {
      ownerBusy = false
    }
  }

  async function deleteOwner() {
    if (!ownerEditing) return
    if (!confirmOwnerDelete) return void (confirmOwnerDelete = true)
    ownerBusy = true
    try {
      await api.deleteOwner(ownerEditing.id)
      ownerOpen = false
      app.toast(t('owners.deleted'))
      await load()
    } finally {
      ownerBusy = false
    }
  }
</script>

<div class="mb-4 flex flex-wrap items-center justify-between gap-3">
  <Segmented
    label={t('units.list')}
    bind:value={tab}
    options={[
      { value: 'units', label: t('units.tab_units', { n: units.length }) },
      { value: 'owners', label: t('units.tab_owners', { n: owners.length }) },
    ]}
  />
  <div class="flex flex-wrap items-center gap-2">
    <label class="relative block w-56">
      <span class="sr-only">{t('common.search')}</span>
      <Search size={16} strokeWidth={1.5} class="pointer-events-none absolute top-1/2 left-3 -translate-y-1/2 text-fg-3" />
      <input
        bind:value={query}
        placeholder={t('common.search_placeholder')}
        class="search h-9 w-full rounded-control border border-line-strong bg-card pr-3 pl-9 text-sm placeholder:text-fg-3"
      />
    </label>
    {#if tab === 'units'}
      <Button onclick={() => (pasting = true)} disabled={!loaded}><ClipboardPaste size={16} strokeWidth={1.5} />{t('units.paste')}</Button>
      <Button
        variant="primary"
        onclick={() => editUnit(null)}
        disabled={!loaded || categories.length === 0}
        title={categories.length ? undefined : t('units.need_category')}
      >
        <Plus size={16} strokeWidth={1.5} />{t('common.add')}
      </Button>
    {:else}
      <Button variant="primary" onclick={() => editOwner(null)}><Plus size={16} strokeWidth={1.5} />{t('common.add')}</Button>
    {/if}
  </div>
</div>

<section class="overflow-hidden rounded-card border border-line bg-card shadow-sm">
  {#if !loaded}
    <SkeletonRows rows={8} cols={5} />
  {:else if tab === 'units'}
    {#if units.length === 0}
      <EmptyState icon={Building2} title={t('units.empty_title')} text={t('units.empty_text')}>
        {#snippet action()}<Button onclick={() => (pasting = true)}><ClipboardPaste size={16} strokeWidth={1.5} />{t('units.paste')}</Button
          >{/snippet}
      </EmptyState>
    {:else}
      <div class="overflow-x-auto">
        <table class="data-table min-w-[680px]">
          <thead>
            <tr>
              <th class="w-32 pl-6">{t('units.col_unit')}</th>
              <th>{t('units.col_owner')}</th>
              <th class="w-24">{t('units.col_status')}</th>
              <th class="w-14 pr-4"></th>
            </tr>
          </thead>
          <tbody>
            {#each blocks as b (b.key)}
              {@const open = q !== '' || !collapsed[b.key]}
              <tr class="block-row">
                <td colspan="4" class="p-0">
                  <button
                    class="flex h-10 w-full items-center gap-2 pr-4 pl-5 text-left text-[13px] transition-colors duration-150 hover:bg-raised"
                    aria-expanded={open}
                    onclick={() => (collapsed[b.key] = !collapsed[b.key])}
                  >
                    <ChevronRight
                      size={16}
                      strokeWidth={1.5}
                      class="shrink-0 text-fg-3 transition-transform duration-150 {open ? 'rotate-90' : ''}"
                    />
                    {#if grouped(b)}
                      <span class="font-medium text-fg">{b.name ? t('units.block_title', { block: b.name }) : t('units.no_block')}</span>
                      <span class="text-fg-2">{b.category}</span>
                    {:else}
                      <span class="font-medium text-fg">{b.category}</span>
                    {/if}
                    <span class="text-fg-3">{tn('overview.units', b.units.length)}</span>
                  </button>
                </td>
              </tr>
              {#if open}
                {#each b.units as x (x.id)}
                  <tr class={x.active ? '' : 'text-fg-3'}>
                    <td class="pl-11 font-mono">{x.code}</td>
                    <td class={x.ownerName ? '' : 'text-fg-3'}>{x.ownerName ?? t('units.no_owner')}</td>
                    <td class="text-fg-2">{x.active ? t('units.active') : t('units.inactive')}</td>
                    <td class="pr-4"><IconButton icon={Pencil} label={t('units.edit', { code: x.code })} onclick={() => editUnit(x)} /></td>
                  </tr>
                {/each}
              {/if}
            {:else}
              <tr><td colspan="4" class="pl-6 text-fg-3">{t('common.no_results', { q: query })}</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {:else if owners.length === 0}
    <EmptyState icon={Users} title={t('owners.empty_title')} text={t('owners.empty_text')} />
  {:else}
    <div class="overflow-x-auto">
      <table class="data-table min-w-[600px]">
        <thead>
          <tr>
            <th class="pl-6">{t('owners.col_name')}</th>
            <th>{t('owners.col_phone')}</th>
            <th>{t('owners.col_email')}</th>
            <th class="num w-28">{t('owners.col_units')}</th>
            <th class="w-14 pr-4"></th>
          </tr>
        </thead>
        <tbody>
          {#each shownOwners as x (x.id)}
            <tr>
              <td class="pl-6">{x.fullName}</td>
              <td class="font-mono text-[13px] text-fg-2">{x.phone ?? '—'}</td>
              <td class="text-fg-2">{x.email ?? '—'}</td>
              <td class="num text-fg-2">{x.unitCount}</td>
              <td class="pr-4"><IconButton icon={Pencil} label={t('owners.edit', { name: x.fullName })} onclick={() => editOwner(x)} /></td>
            </tr>
          {:else}
            <tr><td colspan="5" class="pl-6 text-fg-3">{t('common.no_results', { q: query })}</td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<Dialog bind:open={pasting} width={960} title={t('units.paste')} description={t('paste.columns')}>
  <PastePanel onimported={imported} oncancel={() => (pasting = false)} />
</Dialog>

<Dialog bind:open={unitOpen} title={unitEditing ? t('units.dialog_edit', { code: unitEditing.code }) : t('units.dialog_new')}>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <Field label={t('units.code')} bind:value={u.code} mono autofocus />
    <Field label={t('units.block')} bind:value={u.block} placeholder={derivedBlock || t('units.block_auto')} hint={t('units.block_hint')} />
    <div class="flex flex-col gap-1.5 sm:col-span-2">
      <label for="unit-cat" class="text-[13px] font-medium text-fg-2">{t('units.category')}</label>
      <select id="unit-cat" class="select" bind:value={u.categoryId}>
        {#each categories as c (c.id)}<option value={c.id}>{c.name}</option>{/each}
      </select>
    </div>
    <div class="sm:col-span-2">
      <Field
        label={t('units.owner')}
        bind:value={u.owner}
        list="owner-names"
        placeholder={t('units.owner_placeholder')}
        hint={t('units.owner_hint')}
      />
      <datalist id="owner-names"
        >{#each owners as x (x.id)}<option value={x.fullName}></option>{/each}</datalist
      >
    </div>
    <label class="flex items-center gap-2.5 text-sm text-fg sm:col-span-2">
      <input type="checkbox" bind:checked={u.active} class="size-4 accent-[var(--accent)]" />
      {t('units.active_label')}
      <span class="text-fg-3">· {t('units.active_hint')}</span>
    </label>
    {#if unitError}<p class="text-sm text-neg sm:col-span-2" role="alert">{unitError}</p>{/if}
  </div>
  {#snippet footer()}
    {#if unitEditing}
      <Button variant="ghost" class="mr-auto {confirmUnitDelete ? 'text-neg' : 'hover:text-neg'}" onclick={deleteUnit} disabled={unitBusy}>
        {confirmUnitDelete ? t('common.confirm_delete') : t('common.delete')}
      </Button>
    {/if}
    <Button variant="ghost" onclick={() => (unitOpen = false)} disabled={unitBusy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={saveUnit} loading={unitBusy}>{t('common.save')}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={ownerOpen} title={ownerEditing ? t('owners.dialog_edit') : t('owners.dialog_new')}>
  <div class="grid grid-cols-1 gap-4 sm:grid-cols-2">
    <div class="sm:col-span-2"><Field label={t('owners.full_name')} bind:value={o.fullName} autofocus /></div>
    <Field label={t('owners.col_phone')} bind:value={o.phone} type="tel" />
    <Field label={t('owners.col_email')} bind:value={o.email} type="email" />
    {#if ownerError}<p class="text-sm text-neg sm:col-span-2" role="alert">{ownerError}</p>{/if}
  </div>
  {#snippet footer()}
    {#if ownerEditing}
      <Button
        variant="ghost"
        class="mr-auto {confirmOwnerDelete ? 'text-neg' : 'hover:text-neg'}"
        onclick={deleteOwner}
        disabled={ownerBusy}
      >
        {confirmOwnerDelete ? t('common.confirm_delete') : t('common.delete')}
      </Button>
    {/if}
    <Button variant="ghost" onclick={() => (ownerOpen = false)} disabled={ownerBusy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={saveOwner} loading={ownerBusy}>{t('common.save')}</Button>
  {/snippet}
</Dialog>

<style>
  .search:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
