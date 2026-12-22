<script lang="ts">
  import { untrack } from 'svelte'
  import { save } from '@tauri-apps/plugin-dialog'
  import { Download, FolderOpen, Printer } from '@lucide/svelte'
  import { api, errorText, type RenderedDoc } from '../api'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import Dialog from './Dialog.svelte'
  import Spinner from './Spinner.svelte'

  // Global preview driven by app.documentRequest: the PDF is shown in the built-in viewer.
  let open = $state(false)
  let rendered = $state<RenderedDoc | null>(null)
  let url = $state<string | null>(null)
  let error = $state<string | null>(null)
  let savedPath = $state<string | null>(null)
  let saving = $state(false)
  let frame = $state<HTMLIFrameElement | null>(null)

  const request = $derived(app.documentRequest)

  $effect(() => {
    const req = request
    if (!req) return
    open = true
    rendered = null
    error = null
    savedPath = null
    // The report must have the latest figures; without network it uses what this PC has.
    const ready = req.doc.kind === 'report' ? untrack(() => app.syncNow()) : Promise.resolve()
    ready
      .then(() => api.renderDocument(req.doc))
      .then((doc) => {
        if (app.documentRequest !== req) return
        rendered = doc
        const bytes = Uint8Array.from(atob(doc.data), (c) => c.charCodeAt(0))
        url = URL.createObjectURL(new Blob([bytes], { type: 'application/pdf' }))
      })
      .catch((e) => (error = errorText(e)))
  })

  function close() {
    open = false
    app.documentRequest = null
    if (url) URL.revokeObjectURL(url)
    url = null
  }

  /** Opens the Windows print dialog for the PDF shown in the frame. */
  function print() {
    try {
      frame?.contentWindow?.focus()
      frame?.contentWindow?.print()
    } catch {
      app.toast(t('doc.print_fallback'))
    }
  }

  async function saveAs() {
    if (!rendered || !request) return
    // Same folder and file name every time, so the previous version can be replaced.
    const defaultPath = await api.suggestSavePath(rendered.fileName).catch(() => rendered!.fileName)
    const path = await save({ defaultPath, filters: [{ name: 'PDF', extensions: ['pdf'] }] })
    if (!path) return
    saving = true
    try {
      savedPath = await api.saveDocument(request.doc, path)
      app.toast(t('doc.saved'))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      saving = false
    }
  }

  async function reveal() {
    if (!savedPath) return
    try {
      await api.revealInFolder(savedPath)
    } catch (e) {
      app.toast(errorText(e), 'error')
    }
  }
</script>

<Dialog bind:open title={request?.title ?? ''} description={savedPath ?? undefined} width={980} flush onclose={close}>
  <div class="relative h-full bg-raised">
    {#if url}
      <iframe bind:this={frame} src={url} title={request?.title ?? ''} class="absolute inset-0 size-full border-0"></iframe>
    {:else if error}
      <div class="grid h-full place-items-center p-8">
        <p class="max-w-md text-center text-sm text-neg" role="alert">{error}</p>
      </div>
    {:else}
      <div class="grid h-full place-items-center" role="status" aria-busy="true">
        <div class="flex items-center gap-3 text-sm text-fg-2"><Spinner />{t('doc.rendering')}</div>
      </div>
    {/if}
  </div>
  {#snippet footer()}
    {#if savedPath}
      <Button variant="ghost" onclick={reveal}><FolderOpen size={16} strokeWidth={1.5} />{t('doc.open_folder')}</Button>
    {/if}
    <span class="flex-1"></span>
    <Button disabled={!rendered} loading={saving} onclick={saveAs}><Download size={16} strokeWidth={1.5} />{t('doc.save_as')}</Button>
    <Button variant="primary" disabled={!url} onclick={print}><Printer size={16} strokeWidth={1.5} />{t('doc.print')}</Button>
  {/snippet}
</Dialog>
