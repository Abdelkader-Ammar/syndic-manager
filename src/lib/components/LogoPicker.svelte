<script lang="ts">
  import { ImageUp, Trash2 } from '@lucide/svelte'
  import { api, errorText } from '../api'
  import { app } from '../stores/app.svelte'
  import { communityName, initials } from '../text'
  import Button from './Button.svelte'

  const ACCEPT = ['image/png', 'image/jpeg', 'image/svg+xml']
  const MAX = 2 * 1024 * 1024

  let input: HTMLInputElement
  let error = $state<string | null>(null)
  let busy = $state(false)

  function readAsDataUrl(file: File) {
    return new Promise<string>((resolve, reject) => {
      const r = new FileReader()
      r.onload = () => resolve(String(r.result))
      r.onerror = () => reject(r.error)
      r.readAsDataURL(file)
    })
  }

  async function pick(e: Event) {
    const file = (e.currentTarget as HTMLInputElement).files?.[0]
    input.value = ''
    if (!file) return
    error = null
    if (!ACCEPT.includes(file.type)) return void (error = 'Format non pris en charge : utilisez PNG, JPEG ou SVG')
    if (file.size > MAX) return void (error = 'Le logo dépasse 2 Mo')
    busy = true
    try {
      await api.setLogo(await readAsDataUrl(file))
      await app.refreshLogo()
      app.toast('Logo enregistré')
    } catch (err) {
      error = errorText(err)
    } finally {
      busy = false
    }
  }

  async function remove() {
    await api.clearLogo()
    await app.refreshLogo()
    app.toast('Logo retiré')
  }
</script>

<div class="flex items-center gap-4">
  <div class="grid size-16 shrink-0 place-items-center overflow-hidden rounded-card border border-line bg-bg">
    {#if app.logo}
      <img src={app.logo} alt="Logo de la résidence" class="size-full object-contain p-1.5" />
    {:else}
      <span class="text-base font-semibold text-fg-3">{initials(communityName(app.settings))}</span>
    {/if}
  </div>
  <div class="min-w-0">
    <div class="flex gap-2">
      <Button size="sm" onclick={() => input.click()} disabled={busy}>
        <ImageUp size={16} strokeWidth={1.5} />
        {app.logo ? 'Remplacer le logo' : 'Choisir un logo'}
      </Button>
      {#if app.logo}
        <Button size="sm" variant="ghost" onclick={remove}><Trash2 size={16} strokeWidth={1.5} />Retirer</Button>
      {/if}
    </div>
    <p class="mt-1.5 text-xs {error ? 'text-neg' : 'text-fg-3'}">
      {error ?? "PNG, JPEG ou SVG, 2 Mo maximum. Un PNG devient aussi l'icône de la fenêtre"}
    </p>
  </div>
  <input bind:this={input} type="file" accept={ACCEPT.join(',')} class="hidden" onchange={pick} />
</div>
