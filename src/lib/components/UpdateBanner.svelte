<script lang="ts">
  import { Download } from '@lucide/svelte'
  import { t } from '../i18n/index.svelte'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'

  // Shown when a newer signed release exists; never blocks the app.
  let showNotes = $state(false)
  const visible = $derived(!app.updateDismissed && (app.updateState === 'available' || app.updateState === 'installing') && app.updateInfo)
</script>

{#if visible && app.updateInfo}
  <div
    class="banner fixed bottom-6 left-6 z-40 w-[min(360px,calc(100vw-48px))] rounded-card border border-line bg-card p-4 shadow-float"
    role="status"
  >
    <div class="flex items-start gap-3">
      <span class="grid size-8 shrink-0 place-items-center rounded-control bg-accent-soft text-accent-ink">
        <Download size={16} strokeWidth={1.5} />
      </span>
      <div class="min-w-0 flex-1">
        <p class="text-sm font-medium text-fg">{t('update.available', { version: app.updateInfo.version })}</p>
        {#if app.updateInfo.notes}
          <button class="mt-0.5 text-[13px] text-accent-ink hover:underline" onclick={() => (showNotes = !showNotes)}>
            {showNotes ? t('update.hide_notes') : t('update.show_notes')}
          </button>
        {/if}
      </div>
    </div>
    {#if showNotes && app.updateInfo.notes}
      <pre
        class="mt-3 max-h-48 overflow-y-auto overscroll-contain rounded-control bg-raised p-3 font-sans text-[13px] whitespace-pre-wrap text-fg-2">{app
          .updateInfo.notes}</pre>
    {/if}
    {#if app.updateState === 'installing'}
      <div
        class="mt-3 h-1.5 overflow-hidden rounded-full bg-raised"
        role="progressbar"
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(app.updateProgress * 100)}
      >
        <div class="fill h-full origin-left rounded-full bg-accent" style="transform: scaleX({app.updateProgress})"></div>
      </div>
      <p class="mt-2 text-[13px] text-fg-2">{t('update.installing')}</p>
    {:else}
      <div class="mt-3 flex justify-end gap-2">
        <Button variant="ghost" size="sm" onclick={() => (app.updateDismissed = true)}>{t('update.later')}</Button>
        <Button variant="primary" size="sm" onclick={() => app.installUpdate()}>{t('update.install')}</Button>
      </div>
    {/if}
  </div>
{/if}

<style>
  .banner {
    animation: banner-in var(--dur-enter) var(--ease-out);
  }
  .fill {
    transition: transform var(--dur-menu) var(--ease-out);
  }
  @keyframes banner-in {
    from {
      opacity: 0;
      transform: translateY(8px);
    }
  }
</style>
