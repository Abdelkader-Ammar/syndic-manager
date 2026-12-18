<script lang="ts">
  import { Check } from '@lucide/svelte'
  import { onDestroy } from 'svelte'
  import { errorText } from '../../lib/api'
  import Button from '../../lib/components/Button.svelte'
  import Field from '../../lib/components/Field.svelte'
  import LogoPicker from '../../lib/components/LogoPicker.svelte'
  import Segmented from '../../lib/components/Segmented.svelte'
  import { i18n, t, type Key } from '../../lib/i18n/index.svelte'
  import { app } from '../../lib/stores/app.svelte'
  import { contrastRatio, deriveAccent, normalizeHex } from '../../lib/theme/accent'
  import { applyTheme, resolveMode } from '../../lib/theme/theme'

  const KEYS = ['community_name', 'address', 'city', 'phone', 'email', 'rib', 'accent_color', 'theme'] as const
  const pick = () => Object.fromEntries(KEYS.map((k) => [k, app.settings[k] ?? ''])) as Record<(typeof KEYS)[number], string>

  let draft = $state(pick())
  let saving = $state(false)
  let hexInput = $state(pick().accent_color)

  const dirty = $derived(KEYS.some((k) => draft[k] !== (app.settings[k] ?? '')))
  const hexValid = $derived(normalizeHex(hexInput) !== null)

  const PRESETS: { hex: string; name: Key }[] = [
    { hex: '#2F55D4', name: 'color.ink' },
    { hex: '#E8772E', name: 'color.orange' },
    { hex: '#1F7A55', name: 'color.fir' },
    { hex: '#0F6E7A', name: 'color.petrol' },
    { hex: '#9F2D3A', name: 'color.burgundy' },
    { hex: '#B7791F', name: 'color.ochre' },
    { hex: '#475569', name: 'color.slate' },
    { hex: '#6D3F8C', name: 'color.plum' },
  ]

  // Live preview: the whole app follows the draft accent and theme until saved or cancelled.
  $effect(() => applyTheme({ accent_color: draft.accent_color, theme: draft.theme }))
  // Ask before navigating away with unsaved edits.
  $effect(() => {
    app.leaveGuard = dirty
  })
  onDestroy(() => {
    app.leaveGuard = false
    applyTheme(app.settings)
  })

  const tokens = $derived(deriveAccent(draft.accent_color, resolveMode(draft.theme)))
  const ratio = $derived(contrastRatio(tokens.onAccent, tokens.accent))
  const ratioText = $derived(ratio.toFixed(1).replace('.', i18n.locale === 'fr' ? ',' : '.'))

  function setAccent(hex: string) {
    draft.accent_color = hex
    hexInput = hex
  }

  function onHexInput() {
    const n = normalizeHex(hexInput)
    if (n) draft.accent_color = n
  }

  function cancel() {
    draft = pick()
    hexInput = draft.accent_color
  }

  async function save() {
    saving = true
    try {
      await app.saveSettings({ ...draft, community_name: draft.community_name.trim() })
      draft = pick()
      app.toast(t('settings.saved'))
    } catch (e) {
      app.toast(errorText(e), 'error')
    } finally {
      saving = false
    }
  }
</script>

<div class="@container max-w-[760px] pb-24">
  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('residence.identity')}</h2>
    </header>
    <div class="grid grid-cols-1 gap-x-5 gap-y-4 px-6 py-5 @xl:grid-cols-2">
      <div class="pb-1 @xl:col-span-2"><LogoPicker /></div>
      <div class="@xl:col-span-2"><Field label={t('residence.name')} bind:value={draft.community_name} /></div>
      <Field label={t('residence.address')} bind:value={draft.address} />
      <Field label={t('residence.city')} bind:value={draft.city} />
      <Field label={t('residence.phone')} bind:value={draft.phone} type="tel" />
      <Field label={t('residence.email')} bind:value={draft.email} type="email" />
      <div class="@xl:col-span-2">
        <Field label={t('residence.rib')} bind:value={draft.rib} mono hint={t('residence.rib_hint')} />
      </div>
    </div>
  </section>

  <section class="mt-5 rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">{t('residence.appearance')}</h2>
    </header>
    <div class="px-6 py-5">
      <div class="text-[13px] font-medium text-fg-2">{t('residence.accent')}</div>
      <div class="mt-2.5 flex flex-wrap items-center gap-2">
        {#each PRESETS as p (p.hex)}
          <button
            class="swatch grid size-8 place-items-center rounded-full"
            style="background:{p.hex}"
            title={t(p.name)}
            aria-label={t(p.name)}
            aria-pressed={draft.accent_color === p.hex}
            onclick={() => setAccent(p.hex)}
          >
            {#if draft.accent_color === p.hex}
              <Check size={16} strokeWidth={2} color={deriveAccent(p.hex, 'light').onAccent} />
            {/if}
          </button>
        {/each}
        <div class="ml-2 flex items-center gap-2">
          <input
            type="color"
            class="size-8 cursor-pointer rounded-control border border-line-strong bg-card p-0.5"
            value={draft.accent_color}
            oninput={(e) => setAccent(e.currentTarget.value.toUpperCase())}
            aria-label={t('residence.pick_color')}
          />
          <input
            bind:value={hexInput}
            oninput={onHexInput}
            maxlength={7}
            aria-label={t('residence.hex')}
            aria-invalid={!hexValid}
            class="h-8 w-24 rounded-control border bg-card px-2.5 font-mono text-[13px] uppercase {hexValid
              ? 'border-line-strong'
              : 'border-neg'}"
          />
        </div>
      </div>

      <div class="mt-5 flex flex-wrap items-center gap-x-6 gap-y-3 rounded-control border border-line bg-bg px-4 py-3">
        <span class="inline-flex h-8 items-center rounded-control bg-accent px-3 text-[13px] font-medium text-on-accent"
          >{t('common.save')}</span
        >
        <span class="text-sm font-medium text-accent-ink">{t('residence.preview_link')}</span>
        <span class="ml-auto text-xs tabular-nums text-fg-3">{t('residence.contrast', { ratio: ratioText })}</span>
      </div>

      <div class="mt-6 text-[13px] font-medium text-fg-2">{t('residence.theme')}</div>
      <div class="mt-2.5">
        <Segmented
          label={t('residence.theme')}
          bind:value={draft.theme}
          options={[
            { value: 'light', label: t('residence.theme_light') },
            { value: 'dark', label: t('residence.theme_dark') },
            { value: 'system', label: t('residence.theme_system') },
          ]}
        />
      </div>
    </div>
  </section>
</div>

{#if dirty}
  <div class="savebar fixed right-6 bottom-6 z-30 flex justify-end">
    <div class="flex items-center gap-4 rounded-card border border-line bg-card py-2 pr-2 pl-4 shadow-float">
      <span class="text-sm text-fg-2">{t('common.unsaved')}</span>
      <Button variant="ghost" onclick={cancel} disabled={saving}>{t('common.cancel')}</Button>
      <Button variant="primary" onclick={save} loading={saving} disabled={!hexValid}>{t('common.save')}</Button>
    </div>
  </div>
{/if}

<style>
  .swatch {
    box-shadow: inset 0 0 0 1px rgb(0 0 0 / 0.12);
  }
  .swatch[aria-pressed='true'] {
    box-shadow:
      0 0 0 2px var(--card),
      0 0 0 4px var(--line-strong);
  }
  .savebar {
    animation: rise var(--dur-enter) var(--ease-out);
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
