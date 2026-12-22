# M2 — Residence setup: categories, fees, units, owners, logo, wizard

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A new user can describe their residence (identity + logo, categories with yearly fees, units
and owners, pasted from Excel or typed) through a first-launch wizard or Paramètres, and open the
next fiscal year.

**Architecture:** Rust gets pure helpers in `domain/` (block derivation, owner-name normalization,
Excel paste parsing) and repositories in `db/` (categories, owners, units, assets, years). Commands
stay thin. The UI parses/formats money in `src/lib/format.ts` and always sends integer millimes.

**Tech Stack:** as M1, plus `base64` (logo transfer) and Tauri feature `image-png` (runtime window icon).

**Spec:** `docs/superpowers/specs/2026-12-16-syndic-manager-design.md` (§6, §7 year lifecycle, §8 block
rule, §9.3, §9.8, §9.9)

## Global Constraints

- Money: integer millimes (1 unit = 1000), `amount >= 0` for fees. UI shows `1 300,000 DT` with the
  `currency_decimals` / `currency_label` settings; narrow no-break space as thousands separator.
- Unit codes are unique and trimmed; owner names are matched case/space/accent-insensitively.
- Block rule: text before the first `-` or `/` of the code (`A-R-1`→`A`, `J1/3`→`J1`, `I-2`→`I`,
  `C-1`→`C`); no separator → whole code. Editable per unit.
- Deleting a category that still has units is refused; deleting a unit that has payments is refused.
- Logo: PNG, JPEG or SVG, ≤ 2 MB, stored in `assets` under key `logo`; PNG also becomes the window icon.
- Wizard shows while `setup_done = "0"`; "Configurer plus tard" sets it to `"1"`. Import path is
  visible but disabled ("Disponible dans la prochaine version").
- All M1 UI rules (tokens, Plex, lucide 16/1.5, sentence case, no exclamation marks, motion tokens).

## Review Focus

1. Pasted text from Excel with a header row, CRLF line endings, trailing blank lines, `;` instead of
   tabs, or extra spaces → header skipped, rows parsed, bad lines reported with their line number.
2. Same owner written two ways (`KARIM  Trabelsi` / `karim trabelsi`) → one owner.
3. Pasting a code that already exists → that unit is updated (category/owner), not duplicated.
4. Fee typed as `1 300,5`, `1300.5`, `1300` or `abc` → 1 300 500 / 1 300 500 / 1 300 000 / rejected
   inline; negative rejected.
5. Opening the next year when fees exist → fees copied; opening it twice → no duplicate year.

---

### Task 1: Domain helpers (Rust)

**Files:** Create `src-tauri/src/domain/{mod.rs, units.rs}`; modify `lib.rs`.

**Produces:**
- `domain::units::derive_block(code: &str) -> String`
- `domain::units::normalize_name(name: &str) -> String` (trim, collapse spaces, lowercase, strip accents)
- `domain::units::parse_paste(text: &str) -> PasteResult { rows: Vec<PasteRow>, errors: Vec<PasteError> }`
  with `PasteRow { line: usize, code: String, owner: String, category: String }`,
  `PasteError { line: usize, message: String }`; separators tab or `;`; 1–3 columns (code required);
  first line skipped when its first cell is `code`, `logement`, `n°`, `numéro` (case-insensitive).

- [ ] Tests: `block_examples` (the four spec examples + `V12`→`V12`), `normalize_merges_variants`,
  `paste_tabs_with_header_crlf_blank_lines`, `paste_semicolons`, `paste_reports_missing_code_with_line`,
  `paste_code_only_row`. RED → implement → GREEN. Commit `feat(domain): block rule and Excel paste parser`.

### Task 2: Repositories + commands (Rust)

**Files:** Create `src-tauri/src/db/{categories.rs, owners.rs, units.rs, assets.rs}`,
`src-tauri/src/commands/{residence.rs, assets.rs}`; modify `db/years.rs`, `commands/years.rs`,
`error.rs` (add `Validation(String)`), `lib.rs`.

**Produces (all `AppResult`, serde camelCase structs):**
- categories: `list(conn, year) -> Vec<Category { id, name, color, sortOrder, fee: Option<i64>, unitCount }>`,
  `create(conn, name, color) -> i64`, `update(conn, id, name, color)`, `delete(conn, id)`,
  `set_fee(conn, year, category_id, amount)`.
- owners: `list -> Vec<Owner { id, fullName, phone, email, unitCount }>`, `create(conn, &OwnerInput) -> i64`,
  `update(conn, id, &OwnerInput)`, `delete(conn, id)`, `find_or_create(conn, name) -> i64`.
- units: `list -> Vec<Unit { id, code, block, categoryId, categoryName, ownerId, ownerName, active }>`,
  `create(conn, &UnitInput) -> i64`, `update(conn, id, &UnitInput)`, `delete(conn, id)`,
  `import(conn, &[PasteRow]) -> ImportSummary { unitsCreated, unitsUpdated, ownersCreated, categoriesCreated }`
  (one transaction; unknown categories created with a palette colour).
- assets: `set_logo(conn, mime, bytes)`, `get_logo(conn) -> Option<(String, Vec<u8>)>`, `clear_logo(conn)`.
- years: `open_next(conn) -> i32` (max+1, copies `year_fees`), `set_opening_balance(conn, year, amount)`,
  `list_detailed -> Vec<FiscalYear { year, openingBalance, closed }>`.
- Commands: `list_categories(year)`, `create_category`, `update_category`, `delete_category`,
  `set_category_fee(year, categoryId, amount)`, `list_owners`, `create_owner`, `update_owner`,
  `delete_owner`, `list_units`, `create_unit`, `update_unit`, `delete_unit`, `preview_paste(text)`,
  `import_paste(text)`, `get_logo() -> Option<String /*data URL*/>`, `set_logo(dataUrl)`, `clear_logo()`,
  `open_next_year`, `list_fiscal_years`, `set_opening_balance(year, amount)`, `complete_setup()`.

- [ ] Tests (temp DB): `category_crud_and_fee`, `category_delete_refused_when_used`,
  `unit_code_unique_and_trimmed`, `unit_block_derived_when_empty`, `owner_find_or_create_normalizes`,
  `import_creates_then_updates_by_code`, `import_creates_missing_categories`,
  `unit_delete_refused_with_payments`, `fee_negative_rejected`, `open_next_copies_fees_and_is_idempotent_per_call`,
  `logo_roundtrip_and_size_limit` (> 2 MB → Validation), `logo_rejects_unknown_mime`.
- [ ] RED → implement → GREEN; clippy clean. Commit `feat(db): categories, fees, units, owners, logo, years`.

### Task 3: Money formatting (UI)

**Files:** Create `src/lib/format.ts`, `src/lib/format.test.ts`.

**Produces:** `formatMoney(millimes: number, opts?: { decimals?: number; label?: string }): string`,
`parseMoney(input: string): number | null`.

- [ ] Tests: `formatMoney(1300000)` → `"1 300,000 DT"` (U+202F), decimals 0 → `"1 300 DT"`,
  decimals 2 label EUR → `"1 300,00 EUR"`, `formatMoney(0)` → `"0,000 DT"`; `parseMoney` cases from
  Review Focus 4, `"-5"` → null, `""` → null. RED → GREEN. Commit `feat(ui): money formatting`.

### Task 4: Paramètres — Catégories, Logements, Propriétaires, Exercices, logo

**Files:** Create `src/lib/components/{Dialog,Table,MoneyInput,LogoPicker,PastePanel}.svelte`,
`src/pages/settings/{Communaute,Categories,Logements,Exercices,APropos}.svelte`; modify
`src/pages/Parametres.svelte` (becomes the section router), `src/lib/api/index.ts`,
`src/lib/stores/app.svelte.ts` (logo data URL), `src/lib/components/Sidebar.svelte` (logo replaces monogram).

- [ ] Catégories et cotisations: table name (colour dot) · logements · cotisation for the selected
  exercice (inline MoneyInput, saves on blur/Enter) · actions; "Ajouter une catégorie" dialog.
- [ ] Logements: segmented Logements / Propriétaires. Units table (code mono, bloc, catégorie dot,
  propriétaire, actions) with search; add/edit dialog (code, bloc auto-filled, catégorie select,
  propriétaire combobox with "créer"); "Coller depuis Excel" PastePanel with live preview
  (rows + line errors) then Importer → toast summary. Owners table with edit dialog.
- [ ] Exercices: list with opening balance (editable for the earliest year only), "Ouvrir l'exercice N+1".
- [ ] Communauté: LogoPicker (preview, Remplacer / Retirer, type/size errors inline).
- [ ] `npm run check` clean; manual run. Commit `feat(ui): residence settings`.

### Task 5: First-launch wizard + Aperçu checklist

**Files:** Create `src/pages/Setup.svelte`; modify `src/App.svelte`, `src/pages/Apercu.svelte`.

- [ ] Steps: 1 Bienvenue (Créer une résidence / Importer — disabled), 2 Identité (name, city, logo,
  accent), 3 Catégories et cotisations (reuses Categories section), 4 Logements (PastePanel + count),
  5 Terminé (summary, "Ouvrir l'aperçu"). Progress indicator; Retour / Continuer; "Configurer plus tard".
- [ ] Aperçu checklist reflects real state (name set, ≥1 category with fee, ≥1 unit).
- [ ] Manual run through wizard on a fresh data folder. Commit `feat(ui): first-launch setup wizard`.
- [ ] CHANGELOG updated. Merge to main, push.
