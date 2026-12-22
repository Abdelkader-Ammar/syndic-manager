<script lang="ts">
  import { Pencil, Plus, Tags } from '@lucide/svelte'
  import { untrack } from 'svelte'
  import { api, errorText, type Category } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Dialog from '../../lib/components/Dialog.svelte'
  import EmptyState from '../../lib/components/EmptyState.svelte'
  import Field from '../../lib/components/Field.svelte'
  import IconButton from '../../lib/components/IconButton.svelte'
  import MoneyInput from '../../lib/components/MoneyInput.svelte'
  import Switch from '../../lib/components/Switch.svelte'
  import SkeletonRows from '../../lib/components/SkeletonRows.svelte'
  import { t } from '../../lib/i18n/index.svelte'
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
  let busy = $state(false)
  let confirmDelete = $state(false)

  async function setGrouping(c: Category, on: boolean) {
    c.groupByBlock = on
    try {
      await api.setCategoryGrouping(c.id, on)
      app.changed()
    } catch (e) {
      c.groupByBlock = !on
      app.toast(errorText(e), 'error')
    }
  }

  async function load() {
    list = await api.listCategories(app.year)
    loaded = true
    onchange?.(list)
  }

  // Load on mount and whenever the selected fiscal year, or the data from another PC, changes.
  $effect(() => {
    void app.year
    void app.syncVersion
    untrack(load)
  })

  function edit(c: Category | null) {
    editing = c
    name = c?.name ?? ''
    color = c?.color ?? CATEGORY_COLORS[list.length % CATEGORY_COLORS.length].hex
    error = null
    confirmDelete = false
    open = true
  }

  async function save() {
    busy = true
    try {
      if (editing) await api.updateCategory(editing.id, name, color)
      else await api.createCategory(name, color)
      open = false
      await load()
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }

  async function remove() {
    if (!editing) return
    if (!confirmDelete) return void (confirmDelete = true)
    busy = true
    try {
      await api.deleteCategory(editing.id)
      open = false
      app.toast(t('categories.deleted'))
      await load()
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }

  async function setFee(c: Category, amount: number) {
    try {
      await api.setCategoryFee(app.year, c.id, amount)
      app.toast(t('categories.fee_saved', { year: app.year, name: c.name }))
      await load()
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }
</script>

<section class="max-w-[860px] overflow-hidden rounded-card border border-line bg-card shadow-sm">
  <header class="flex flex-wrap items-center justify-between gap-3 border-b border-line px-6 py-4">
    <div>
      <h2 class="text-[15px] font-medium text-fg">{t('categories.title')}</h2>
      <p class="mt-0.5 text-sm text-fg-2">{t('categories.subtitle', { year: app.year })}</p>
    </div>
    <Button size="sm" onclick={() => edit(null)}><Plus size={16} strokeWidth={1.5} />{t('categories.add')}</Button>
  </header>

  {#if !loaded}
    <SkeletonRows rows={4} cols={3} />
  {:else if list.length === 0}
    <EmptyState icon={Tags} title={t('categories.empty_title')} text={t('categories.empty_text')} />
  {:else}
    <div class="overflow-x-auto">
      <table class="data-table min-w-[520px]">
        <thead>
          <tr>
            <th class="pl-6">{t('categories.col_name')}</th>
            <th class="num w-28">{t('categories.col_units')}</th>
            <th class="w-28 text-center" title={t('categories.by_block_hint')}>{t('categories.col_by_block')}</th>
            <th class="num w-52">{t('categories.col_fee', { year: app.year })}</th>
            <th class="w-14 pr-4"></th>
          </tr>
        </thead>
        <tbody>
          {#each list as c (c.id)}
            <tr>
              <td class="pl-6">
                <span class="flex items-center gap-2.5"
                  ><span class="size-2.5 shrink-0 rounded-full" style="background:{c.color}"></span>{c.name}</span
                >
              </td>
              <td class="num text-fg-2">{c.unitCount}</td>
              <td class="text-center"
                ><Switch
                  checked={c.groupByBlock}
                  label={t('categories.by_block_label', { name: c.name })}
                  onchange={(on) => setGrouping(c, on)}
                /></td
              >
              <td class="py-1.5">
                <div class="flex justify-end">
                  <MoneyInput compact label={t('categories.fee_label', { name: c.name })} value={c.fee} oncommit={(v) => setFee(c, v)} />
                </div>
              </td>
              <td class="pr-4"><IconButton icon={Pencil} label={t('categories.edit', { name: c.name })} onclick={() => edit(c)} /></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<Dialog bind:open title={editing ? t('categories.dialog_edit') : t('categories.dialog_new')}>
  <div class="flex flex-col gap-4">
    <Field label={t('categories.name')} bind:value={name} autofocus />
    <div>
      <div class="text-[13px] font-medium text-fg-2">{t('categories.color')}</div>
      <div class="mt-2 flex flex-wrap gap-2">
        {#each CATEGORY_COLORS as p (p.hex)}
          <button
            class="swatch size-7 rounded-full"
            style="background:{p.hex}"
            aria-label={t(p.name)}
            aria-pressed={color === p.hex}
            onclick={() => (color = p.hex)}
          ></button>
        {/each}
      </div>
    </div>
    {#if error}<p class="text-sm text-neg" role="alert">{error}</p>{/if}
  </div>
  {#snippet footer()}
    {#if editing}
      <Button variant="ghost" class="mr-auto {confirmDelete ? 'text-neg' : 'hover:text-neg'}" onclick={remove} disabled={busy}>
        {confirmDelete ? t('common.confirm_delete') : t('common.delete')}
      </Button>
    {/if}
    <Button variant="ghost" onclick={() => (open = false)} disabled={busy}>{t('common.cancel')}</Button>
    <Button variant="primary" onclick={save} loading={busy}>{t('common.save')}</Button>
  {/snippet}
</Dialog>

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
