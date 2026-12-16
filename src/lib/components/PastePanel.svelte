<script lang="ts">
  import { CircleAlert } from '@lucide/svelte'
  import { api, errorText, type ImportSummary, type PasteResult } from '../api'
  import Button from './Button.svelte'

  interface Props {
    onimported?: (s: ImportSummary) => void
    oncancel?: () => void
  }
  let { onimported, oncancel }: Props = $props()

  let text = $state('')
  let preview = $state<PasteResult>({ rows: [], errors: [] })
  let error = $state<string | null>(null)
  let busy = $state(false)
  let timer: ReturnType<typeof setTimeout>

  $effect(() => {
    const t = text
    clearTimeout(timer)
    timer = setTimeout(async () => (preview = await api.previewPaste(t)), 150)
  })

  async function run() {
    busy = true
    error = null
    try {
      const s = await api.importPaste(text)
      text = ''
      onimported?.(s)
    } catch (e) {
      error = errorText(e)
    } finally {
      busy = false
    }
  }
</script>

<div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)] gap-5">
  <div class="flex flex-col">
    <label for="paste" class="text-[13px] font-medium text-fg-2">Lignes copiées depuis Excel</label>
    <textarea
      id="paste"
      bind:value={text}
      spellcheck="false"
      placeholder={'A-R-1\tKarim Haddad\tLogement collectif\nA-R-2\tSalma Ben Ali\tLogement collectif\nV-1\tNizar Gharbi\tVilla'}
      class="area mt-1.5 h-72 resize-none rounded-control border border-line-strong bg-card p-3 font-mono text-[13px] leading-6 text-fg placeholder:text-fg-3"
    ></textarea>
    <p class="mt-1.5 text-xs text-fg-3">
      Trois colonnes : logement, propriétaire, catégorie. Un logement existant est mis à jour
    </p>
  </div>

  <div class="flex min-w-0 flex-col">
    <div class="text-[13px] font-medium text-fg-2">Aperçu</div>
    <div class="mt-1.5 h-72 overflow-auto rounded-control border border-line">
      {#if preview.rows.length === 0 && preview.errors.length === 0}
        <p class="p-4 text-sm text-fg-3">Collez vos lignes pour voir ce qui sera importé</p>
      {:else}
        <table class="data-table">
          <thead><tr><th class="w-10">Ligne</th><th>Logement</th><th>Propriétaire</th><th>Catégorie</th></tr></thead>
          <tbody>
            {#each preview.rows as r (r.line)}
              <tr>
                <td class="font-mono text-fg-3">{r.line}</td>
                <td class="font-mono">{r.code}</td>
                <td>{r.owner || '—'}</td>
                <td>{r.category || '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </div>
    {#if preview.errors.length}
      <ul class="mt-2 space-y-1">
        {#each preview.errors as e (e.line)}
          <li class="flex items-center gap-2 text-xs text-neg"><CircleAlert size={14} strokeWidth={1.5} />Ligne {e.line} : {e.message}</li>
        {/each}
      </ul>
    {/if}
  </div>
</div>

{#if error}<p class="mt-3 text-sm text-neg">{error}</p>{/if}

<div class="mt-5 flex items-center justify-between">
  <span class="text-sm text-fg-2">
    {preview.rows.length} logement{preview.rows.length > 1 ? 's' : ''} prêt{preview.rows.length > 1 ? 's' : ''}
    {#if preview.errors.length}· {preview.errors.length} ligne{preview.errors.length > 1 ? 's' : ''} ignorée{preview.errors.length > 1 ? 's' : ''}{/if}
  </span>
  <div class="flex gap-2">
    {#if oncancel}<Button variant="ghost" onclick={oncancel}>Annuler</Button>{/if}
    <Button variant="primary" onclick={run} disabled={busy || preview.rows.length === 0}>Importer</Button>
  </div>
</div>

<style>
  .area {
    transition: border-color var(--dur-fast) var(--ease-out), box-shadow var(--dur-fast) var(--ease-out);
  }
  .area:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
