<script lang="ts">
  import { Plus } from '@lucide/svelte'
  import Button from './Button.svelte'
  import YearSelect from './YearSelect.svelte'

  let { title }: { title: string } = $props()
</script>

<header class="flex h-14 shrink-0 items-center justify-between border-b border-line px-8">
  <h1 class="text-[15px] font-medium text-fg">{title}</h1>
  <div class="flex items-center gap-2">
    <YearSelect />
    <Button variant="primary" disabled title="Ajoutez d'abord vos logements">
      <Plus size={16} strokeWidth={1.5} />
      Nouveau paiement
    </Button>
  </div>
</header>
