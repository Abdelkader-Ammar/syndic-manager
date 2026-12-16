import type { Key } from './i18n/index.svelte'

// Category colours offered in the UI. Same values as `db::categories::PALETTE` in Rust.
export const CATEGORY_COLORS: { hex: string; name: Key }[] = [
  { hex: '#2F7D4F', name: 'color.green' },
  { hex: '#7B4FA0', name: 'color.purple' },
  { hex: '#C2621A', name: 'color.orange' },
  { hex: '#B23A35', name: 'color.red' },
  { hex: '#0F6E7A', name: 'color.petrol' },
  { hex: '#B7791F', name: 'color.ochre' },
  { hex: '#475569', name: 'color.slate' },
  { hex: '#8A5A44', name: 'color.brown' },
]
