<script lang="ts">
  import { Ban, FileText, Pencil, Plus } from '@lucide/svelte'
  import { api, type Payment, type UnitBalance } from '../api'
  import { formatDate } from '../format'
  import { i18n, t } from '../i18n/index.svelte'
  import { methodLabel } from '../labels'
  import { app } from '../stores/app.svelte'
  import Button from './Button.svelte'
  import IconButton from './IconButton.svelte'
  import Sheet from './Sheet.svelte'
  import Skeleton from './Skeleton.svelte'
  import StatusBadge from './StatusBadge.svelte'
  import VoidDialog from './VoidDialog.svelte'

  let { open = $bindable(), unitId }: { open: boolean; unitId: number | null } = $props()

  let balance = $state<UnitBalance | null>(null)
  let payments = $state<Payment[] | null>(null)
  let voiding = $state<Payment | null>(null)
  let voidOpen = $state(false)

  $effect(() => {
    if (!open || unitId === null) return
    const id = unitId
    void app.dataVersion
    const year = app.year
    payments = null
    Promise.all([api.unitBalances(year), api.listUnitPayments(id)]).then(([b, p]) => {
      balance = b.find((x) => x.unitId === id) ?? null
      payments = p
    })
  })
</script>

<Sheet
  bind:open
  title={balance ? balance.code : ''}
  subtitle={balance ? `${balance.categoryName} · ${balance.ownerName ?? t('units.no_owner')}` : ''}
>
  {#if balance}
    <div class="flex items-center justify-between">
      <span class="text-sm text-fg-2">{t('sheet.year', { year: app.year })}</span>
      <StatusBadge status={balance.status} />
    </div>
    <dl class="mt-3 grid grid-cols-2 gap-3">
      {#each [['sheet.due', balance.due], ['sheet.paid', balance.paid], ['sheet.remaining', balance.remaining], ['sheet.arrears', balance.arrears]] as const as [label, value] (label)}
        <div class="rounded-control border border-line px-3 py-2.5">
          <dt class="text-xs text-fg-2">{t(label)}</dt>
          <dd class="mt-1 text-[15px] font-medium tabular-nums {label === 'sheet.arrears' && value > 0 ? 'text-neg' : 'text-fg'}">
            {app.money(value)}
          </dd>
        </div>
      {/each}
    </dl>
  {:else}
    <Skeleton class="h-24 w-full" />
  {/if}

  <h3 class="mt-6 text-sm font-medium text-fg">{t('sheet.payments')}</h3>
  {#if payments === null}
    <div class="mt-3 flex flex-col gap-2"><Skeleton class="h-12 w-full" /><Skeleton class="h-12 w-full" /></div>
  {:else if payments.length === 0}
    <p class="mt-2 text-sm text-fg-3">{t('sheet.no_payments')}</p>
  {:else}
    <ul class="mt-2 divide-y divide-line">
      {#each payments as p (p.id)}
        <li class="flex items-center gap-3 py-2.5 {p.voided ? 'opacity-60' : ''}">
          <div class="min-w-0 flex-1">
            <div class="flex items-baseline gap-2">
              <span class="text-sm tabular-nums {p.voided ? 'line-through' : ''}">{app.money(p.amount)}</span>
              <span class="text-xs text-fg-3">{p.fiscalYear}</span>
            </div>
            <div class="truncate text-xs text-fg-3">
              <span class="font-mono">N° {p.receiptNo}</span> · {formatDate(p.paidOn, i18n.locale)} · {methodLabel(p.method)}
              {#if p.recordedBy}· {p.recordedBy}{/if}
              {#if p.voided}· <span class="text-neg">{t('status.voided')}</span>{/if}
            </div>
          </div>
          <IconButton
            icon={FileText}
            label={t('journal.receipt', { receipt: p.receiptNo })}
            onclick={() => app.openDocument({ kind: 'receipt', id: p.id }, t('doc.receipt_title', { receipt: p.receiptNo }))}
          />
          {#if !p.voided}
            <IconButton icon={Pencil} label={t('journal.edit', { receipt: p.receiptNo })} onclick={() => app.editPayment(p)} />
            <IconButton
              icon={Ban}
              tone="danger"
              label={t('journal.void', { receipt: p.receiptNo })}
              onclick={() => {
                voiding = p
                voidOpen = true
              }}
            />
          {/if}
        </li>
      {/each}
    </ul>
  {/if}

  {#snippet footer()}
    <Button variant="primary" onclick={() => app.recordPayment(unitId)}><Plus size={16} strokeWidth={1.5} />{t('sheet.record')}</Button>
  {/snippet}
</Sheet>

<VoidDialog bind:open={voidOpen} payment={voiding} />
