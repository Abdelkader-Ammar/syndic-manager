<script lang="ts">
  import { CircleAlert } from '@lucide/svelte'
  import { api, errorText, type ImportSummary, type PasteResult } from '../api'
  import { t, tMessage, tn } from '../i18n/index.svelte'
  import Button from './Button.svelte'
  import Spinner from './Spinner.svelte'

  interface Props {
    onimported?: (s: ImportSummary) => void
    oncancel?: () => void
  }
  let { onimported, oncancel }: Props = $props()

  let text = $state('')
  let preview = $state<PasteResult>({ rows: [], errors: [] })
  let previewing = $state(false)
  let error = $state<string | null>(null)
  let busy = $state(false)
  let timer: ReturnType<typeof setTimeout>

  $effect(() => {
    const value = text
    clearTimeout(timer)
    timer = setTimeout(async () => {
      previewing = true
      try {
        preview = await api.previewPaste(value)
      } finally {
        previewing = false
      }
    }, 150)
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

<div class="@container">
  <div class="grid grid-cols-1 gap-5 @2xl:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
    <div class="flex flex-col">
      <label for="paste" class="text-[13px] font-medium text-fg-2">{t('paste.input_label')}</label>
      <textarea
        id="paste"
        bind:value={text}
        spellcheck="false"
        disabled={busy}
        placeholder={'A-R-1\tKarim Haddad\tLogement collectif\nA-R-2\tSalma Ben Ali\tLogement collectif\nV-1\tNizar Gharbi\tVilla'}
        class="area mt-1.5 h-64 resize-none rounded-control border border-line-strong bg-card p-3 font-mono text-[13px] leading-6 text-fg placeholder:text-fg-3"
      ></textarea>
      <p class="mt-1.5 text-xs text-fg-3">{t('paste.columns')} · {t('paste.hint')}</p>
    </div>

    <div class="flex min-w-0 flex-col">
      <div class="flex items-center gap-2 text-[13px] font-medium text-fg-2">
        {t('paste.preview')}
        {#if previewing}<Spinner size={12} />{/if}
      </div>
      <div class="mt-1.5 h-64 overflow-auto rounded-control border border-line" aria-busy={previewing}>
        {#if preview.rows.length === 0 && preview.errors.length === 0}
          <p class="p-4 text-sm text-fg-3">{t('paste.preview_empty')}</p>
        {:else}
          <table class="data-table">
            <thead>
              <tr
                ><th class="w-14">{t('paste.col_line')}</th><th>{t('units.col_unit')}</th><th>{t('units.col_owner')}</th><th
                  >{t('units.col_category')}</th
                ></tr
              >
            </thead>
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
            <li class="flex items-center gap-2 text-xs text-neg">
              <CircleAlert size={14} strokeWidth={1.5} class="shrink-0" />{t('paste.line_error', {
                line: e.line,
                message: tMessage(e.message),
              })}
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </div>

  {#if error}<p class="mt-3 text-sm text-neg" role="alert">{error}</p>{/if}

  <div class="mt-5 flex flex-wrap items-center justify-between gap-3">
    <span class="text-sm text-fg-2">
      {tn('paste.ready', preview.rows.length)}{#if preview.errors.length}&nbsp;· {tn('paste.ignored', preview.errors.length)}{/if}
    </span>
    <div class="flex gap-2">
      {#if oncancel}<Button variant="ghost" onclick={oncancel} disabled={busy}>{t('common.cancel')}</Button>{/if}
      <Button variant="primary" onclick={run} loading={busy} disabled={preview.rows.length === 0}>{t('paste.import')}</Button>
    </div>
  </div>
</div>

<style>
  .area {
    transition: border-color var(--dur-fast) var(--ease-out);
  }
  .area:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px var(--accent-soft);
  }
</style>
