# M3 — Legacy database import

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Import the old Python app's `syndic_data.db` losslessly — units, owners, categories, every
payment with its receipt number — after showing a report the user confirms.

**Architecture:** `src-tauri/src/import/legacy.rs` has two pure-ish functions over SQLite connections:
`inspect` (read-only, builds a report) and `apply` (one transaction into the app DB, then a
cross-check of totals). The legacy file is first copied to a temp file; the original is never opened.
The UI picks the file with `tauri-plugin-dialog`, shows the report, lets the user confirm fees, applies.

**Tech Stack:** as M2 + `tauri-plugin-dialog`.

**Spec:** `docs/superpowers/specs/2026-12-16-syndic-manager-design.md` §8, §9.9

## Global Constraints

- Legacy schema: `residents(id, house_number, resident_name, house_type, created_date)`,
  `payments(id, resident_id, amount REAL, payment_date TEXT, payment_method, description,
  invoice_number, created_date)`, `settings(key, value)`.
- Never write to the selected file: copy to `<temp>/syndic-import-<ts>.db`, open the copy read-only.
- Import only into a residence with no units and no payments; otherwise refuse with a clear message.
- Amount = `round(amount × 1000)` millimes. Receipt numbers kept verbatim; a missing one becomes
  `ANCIEN-<legacy id>`. `receipt_counters[year]` = number of imported payments of that year.
- Fiscal year = year of `payment_date` (`YYYY-MM-DD` or `DD/MM/YYYY`); unparseable → date part of
  `created_date`, with a warning. Payments with amount ≤ 0 are not imported and are listed as warnings.
- Methods: contains `esp` → Espèces, `vir` → Virement, `vers` → Versement, `ch` → Chèque, else kept.
- Owners: one per normalized name (M2 `normalize_name`), first spelling kept. Category colours from
  the old app's map when names match, else the M2 palette.
- After apply: per-year count and total in the app DB must equal the report, else roll back.
- Settings copied only when the app's value is empty: community_name, community_address→address,
  community_city→city, community_phone→phone, invoice_prefix→receipt_prefix. Sets `setup_done = 1`.
- Real data never enters the repo; tests build synthetic legacy DBs in code.

## Review Focus

1. A legacy file that is not the old app's database (any other SQLite, a text file) → "Ce fichier
   n'est pas une base de l'ancienne application", nothing written.
2. Payment whose resident row was deleted (impossible in the old UI, but possible by hand) → no unit to attach →
   not imported, listed as a warning with its receipt number and amount; the total check accounts for it.
3. `amount` like `80.0`, `79.9999999`, `1300` → 80 000 / 80 000 / 1 300 000.
4. Importing twice → second attempt refused (residence not empty).
5. Same owner on 3 units with different spacing/case → one owner with 3 units in the report.

---

### Task 1: inspect + apply (Rust, TDD)

**Files:** Create `src-tauri/src/import/{mod.rs, legacy.rs, legacy_tests.rs}`; modify `lib.rs`, `error.rs` if needed.

**Produces:**
- `legacy::inspect(src: &Connection, target: &Connection) -> AppResult<LegacyReport>`
- `legacy::apply(src: &Connection, target: &Connection, fees: &[FeeChoice]) -> AppResult<ImportResult>`
- `LegacyReport { communityName, unitCount, owners: Vec<OwnerGroup{ name, units: Vec<String> }>,
  categories: Vec<CategoryPreview{ name, color, unitCount, proposedFee }>, years: Vec<YearTotal{ year,
  count, total }>, legacyTotal, warnings: Vec<String>, blocking: Option<String> }`
- `FeeChoice { category: String, year: i32, amount: i64 }`; `ImportResult { units, owners, categories, payments, years: Vec<YearTotal> }`
- `legacy::copy_to_temp(path: &Path) -> AppResult<PathBuf>`, `legacy::open_source(path) -> AppResult<Connection>` (read-only, schema check)

- [ ] Tests (synthetic legacy DB helper `legacy_db(residents, payments, settings)`):
  `rejects_non_legacy_db`, `report_counts_units_owners_categories`, `report_merges_owner_spellings`,
  `report_years_and_totals_match_legacy_sum`, `report_flags_bad_dates_and_orphans_and_non_positive`,
  `report_blocks_when_target_not_empty`, `apply_preserves_receipt_numbers_and_amounts`,
  `apply_sets_counters_years_fees_settings`, `apply_maps_methods`, `apply_twice_refused`,
  `apply_rounds_real_amounts`, `copy_to_temp_leaves_original_untouched` (mtime + bytes unchanged).
- [ ] RED → implement → GREEN, clippy clean. Commit `feat(import): legacy database inspect and apply`.

### Task 2: Commands, dialog plugin, check on the real old DB

**Files:** Create `src-tauri/src/commands/import.rs`; modify `lib.rs`, `Cargo.toml`, `capabilities/default.json`, `package.json`.

- [ ] Commands `inspect_legacy(path) -> LegacyReport`, `apply_legacy(path, fees) -> ImportResult`
  (each copies to temp, opens read-only, deletes the temp copy afterwards).
- [ ] `#[ignore]` test `real_legacy_db_dry_run` reading `SYNDIC_LEGACY_DB`: inspect + apply into a
  temp DB, print the report. Run locally against a copy of `../old/syndic_data.db`.
- [ ] Commit `feat(import): commands and file picker`.

### Task 3: UI — wizard import path and Paramètres > Données

**Files:** Create `src/lib/components/LegacyImport.svelte`, `src/pages/settings/Donnees.svelte`;
modify `src/pages/Setup.svelte`, `src/pages/Parametres.svelte`, `src/lib/api/index.ts`, `src/pages/Apercu.svelte`.

- [ ] LegacyImport: "Choisir le fichier" → report (figures row, categories table with fee inputs per
  year, owners with several units, payments per year with legacy total cross-check, warnings,
  blocking message) → "Importer" → result → `onimported`.
- [ ] Wizard: import card enabled → LegacyImport → then Identité (logo, accent, RIB) → Terminé.
- [ ] Données section: "Importer une base existante" (disabled with reason when residence not empty),
  data folder path. Aperçu checklist step 4 links there.
- [ ] check clean; commit `feat(ui): legacy import flow`. CHANGELOG, merge to main, push.
