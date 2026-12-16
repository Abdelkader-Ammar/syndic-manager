// Typed wrappers over Tauri commands (src-tauri/src/commands). Keep names in sync with Rust.
import { invoke } from '@tauri-apps/api/core'

export type Settings = Record<string, string>

export interface AppInfo {
  version: string
  data_dir: string
}

export const api = {
  getSettings: () => invoke<Settings>('get_settings'),
  updateSettings: (values: Settings) => invoke<Settings>('update_settings', { values }),
  listYears: () => invoke<number[]>('list_years'),
  appInfo: () => invoke<AppInfo>('app_info'),
}
