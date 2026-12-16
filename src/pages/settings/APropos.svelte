<script lang="ts">
  import { FolderOpen } from '@lucide/svelte'
  import { app } from '../../lib/stores/app.svelte'
</script>

  <section class="rounded-card border border-line bg-card shadow-sm">
    <header class="border-b border-line px-6 py-4">
      <h2 class="text-[15px] font-medium text-fg">Syndic Manager</h2>
      <p class="mt-0.5 text-sm text-fg-2">Gestion des cotisations, reçus et bilan d'une résidence</p>
    </header>
    <dl class="grid grid-cols-[160px_1fr] gap-y-3 px-6 py-5 text-sm">
      <dt class="text-fg-2">Version</dt>
      <dd class="font-mono tabular-nums text-fg">{app.info?.version}</dd>
      <dt class="text-fg-2">Données</dt>
      <dd class="flex items-center gap-2 font-mono text-[13px] break-all text-fg">
        <FolderOpen size={16} strokeWidth={1.5} class="shrink-0 text-fg-3" />{app.info?.data_dir}
      </dd>
      <dt class="text-fg-2">Licence</dt>
      <dd class="text-fg">MIT</dd>
    </dl>
    <p class="border-t border-line px-6 py-4 text-[13px] text-fg-3">
      Toutes les données restent sur cet ordinateur, dans un seul fichier
    </p>
  </section>
