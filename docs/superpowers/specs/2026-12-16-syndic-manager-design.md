# Syndic Manager — Design

Date: 2026-12-16 · Status: draft, awaiting approval

## 1. Intent

The treasurer of a residence (syndic de copropriété / gated community) needs to know, for any year,
who has paid their annual dues, how much is still owed, what was spent, and what the balance is —
and to hand every payer a proper receipt.

Today this lives in a quick Tkinter + ReportLab script (`../old/syndic_manager.py`). It works, but it
looks amateur, only remembers the *latest* payment per house (no notion of years), hard-codes the
community (name, RIB, colours) and ships as a PyInstaller exe.

We are replacing it with a professional Windows desktop app that:

- any residence can download from GitHub, install in one click, and configure for itself
  (name, logo, accent colour, categories, fees, units);
- the author can point at their existing database (with all 2026 payments) and keep building on it
  year after year without losing a single payment or receipt number.

## 2. Goals, non-goals, anti-goals

**Goals**
- Annual-dues model (option A): one yearly fee per unit, paid in one or several instalments;
  status per unit and year = Payé / Partiel / Impayé / Exonéré.
- Multi-year: every figure is scoped to a selected *exercice* (fiscal year); arrears from previous
  years stay visible. Past years (e.g. 2025) can be opened and managed like the current one:
  fees, payments, receipts, report.
- Receipts managed entirely inside the app: open, preview, print (Windows print dialog) and save,
  without browsing folders. Same layout as the old app's receipt.
- One-click residence report ("Rapport du syndic") for the other syndic member: summary figures,
  charts and per-category tables. Each generation replaces the previous file of that year.
- Overview (home): current year at a glance, donut chart of collection.
- Recettes (earnings): browse by residence plan, by owner (cards), or as a payment journal; record a
  payment; print a PDF receipt.
- Dépenses: recurring and occasional expenses, bank balance, yearly reports.
- Fully customizable community: name, address, contact, RIB, logo/icon upload, accent colour,
  categories, fees, receipt prefix, currency.
- Import of the legacy SQLite database, non-destructively.
- Local-only data, one file, one-click backup/restore.
- One-click installer `.exe` with icon; GitHub repo with SemVer tags and automated releases.
- UI that is professional and not "AI-looking" (see §9).

**Non-goals (for v1)**
- Other income sources, budgets, scanned invoices.
- Multi-user, network sync, cloud, login.
- Code signing (unsigned installers show a SmartScreen warning; documented in README).
- macOS/Linux builds (Tauri allows them later; not tested now).
- Auto-updater (planned post-v1, see §13).

**Anti-goals (would be a failure even if it "works")**
- Losing or renumbering an existing payment/receipt during import or migration.
- Silently overwriting a past payment (the old app's "edit = overwrite latest" behaviour).
- Anything community-specific (residence names, RIB, colours) baked into the shipped app or committed
  to the public repo.
- Rounding drift in totals.
- Gradient/glow/emoji "template" UI.

## 3. Constraints

- Windows 10/11 x64. WebView2 is preinstalled on Win 11; installer embeds the bootstrapper for Win 10.
- Fully offline: no CDN fonts or scripts; everything bundled.
- French UI (all labels, receipts, number/date formats `fr-TN`-style: `1 300,000 DT`, `16/12/2026`).
- Installed under the user profile (no admin rights), data in `%APPDATA%`.
- The real legacy database contains residents' personal names: it must never be committed. Test
  fixtures use synthetic data.

## 4. Approaches considered

| | Approach | Trade-off | Verdict |
|---|---|---|---|
| 1 | **Tauri 2** — Rust core + Svelte/TypeScript UI in WebView2 | Best UI/animation quality, mature tables/charts ecosystem, built-in installer bundler and GitHub release action. Two languages. | **Chosen** |
| 2 | Slint — declarative UI, Rust logic | Close to "all Rust", tiny binary. Few ready components (data tables, charts, dialogs hand-built); polished animation is much more work. | Rejected |
| 3 | egui / iced | egui looks like a dev tool; iced's animation story is thin. | Rejected |

## 5. Architecture

```
syndic-manager/
├─ src-tauri/                 Rust: everything that touches data, money or files
│  ├─ src/
│  │  ├─ main.rs / lib.rs     app setup, plugins, command registration
│  │  ├─ error.rs             AppError (thiserror) → serialized to UI
│  │  ├─ db/                  connection, migrations (rusqlite_migration), repositories
│  │  ├─ domain/              pure logic: money (millimes), dues/status, years, receipt numbering
│  │  ├─ commands/            #[tauri::command] thin wrappers, one module per area
│  │  ├─ import/legacy.rs     legacy DB detection + migration
│  │  ├─ pdf/                 Typst rendering of receipts and statements
│  │  └─ backup.rs
│  ├─ templates/              receipt.typ, statement.typ
│  ├─ fonts/                  IBM Plex Sans / Mono (OFL) embedded into PDFs
│  ├─ icons/                  generated by `tauri icon`
│  └─ tauri.conf.json
├─ src/                       Svelte 5 + TypeScript UI
│  ├─ lib/api/                typed wrappers over invoke (generated bindings)
│  ├─ lib/stores/             selected year, settings/theme, toasts
│  ├─ lib/components/         design-system primitives (Button, Field, Sheet, Dialog, Table…)
│  ├─ lib/charts/             Donut, CategoryBars (hand-built SVG + d3-shape)
│  ├─ lib/theme/              tokens.css, accent derivation (OKLCH contrast)
│  ├─ lib/format.ts           money/date formatting (fr)
│  └─ pages/                  Overview, Recettes, Depenses, Parametres, Setup
├─ scripts/bootstrap.ps1      dev prerequisites check/install (winget)
├─ .github/workflows/         ci.yml, release.yml
├─ docs/                      specs, plans, screenshots
├─ README.md, CHANGELOG.md, LICENSE
```

**Responsibility split.** The UI never computes money. Rust owns the database, every total, status,
receipt number and PDF. The UI calls commands and renders results. This keeps the business rules in
one testable place.

**Stack**
- Rust: `tauri 2`, `rusqlite` (feature `bundled`), `rusqlite_migration`, `serde`, `thiserror`,
  `time` (dates), PDF via `typst` (through a thin embedding wrapper such as `typst-as-lib`) with
  embedded fonts.
- Tauri plugins: `dialog` (file pickers), `opener` (open PDF/folder), `single-instance`,
  `window-state`.
- Frontend: Svelte 5 + Vite + TypeScript, Tailwind CSS v4 (tokens via CSS variables), `bits-ui`
  (accessible headless dialogs/selects/popovers), `lucide-svelte` icons, `d3-shape` for chart paths,
  Svelte built-in transitions and `Tween` for motion. No GSAP.
- Typed IPC: generate TS bindings from Rust commands with `tauri-specta` (builder may fall back to
  hand-written types if the crate version is unstable).

**Data location.** `%APPDATA%\SyndicManager\syndic.db` (SQLite, WAL). PDFs go to
`Documents\Syndic Manager\Reçus\<année>\` and `…\États\` (user-changeable). Logo stored as a BLOB in
the DB so a backup is a single file.

## 6. Data model

All money is `INTEGER` **millimes** (1 DT = 1000). Currency label and decimals are settings, so a
non-Tunisian community can use e.g. EUR/2.

```sql
settings(key TEXT PRIMARY KEY, value TEXT NOT NULL)
  -- community_name, address, city, phone, email, rib, receipt_prefix, receipt_footer,
  -- accent_color (#hex), theme (light|dark|system), currency_label, currency_decimals,
  -- documents_dir, setup_done
assets(key TEXT PRIMARY KEY, mime TEXT, data BLOB)            -- 'logo'

categories(id INTEGER PK, name TEXT UNIQUE, color TEXT, sort_order INT)
owners(id INTEGER PK, full_name TEXT, phone TEXT, email TEXT, notes TEXT,
       created_at TEXT, updated_at TEXT)
units(id INTEGER PK, code TEXT UNIQUE, category_id INT REF categories, block TEXT,
      owner_id INT NULL REF owners, notes TEXT, active INT DEFAULT 1, sort_order INT)

fiscal_years(year INTEGER PK, opened_at TEXT, closed_at TEXT NULL)
bank_readings(date TEXT PK, amount INT, created_at TEXT)       -- balance given by the bank
year_fees(year INT REF fiscal_years, category_id INT REF categories, amount INT,
          PRIMARY KEY(year, category_id))
unit_fee_overrides(year INT, unit_id INT, amount INT, reason TEXT,
                   PRIMARY KEY(year, unit_id))                  -- amount 0 = exonéré

payments(id INTEGER PK, unit_id INT REF units, fiscal_year INT REF fiscal_years,
         amount INT CHECK(amount > 0), paid_on TEXT /*YYYY-MM-DD*/, method TEXT,
         reference TEXT, note TEXT,
         payer_name TEXT,               -- snapshot printed on the receipt
         receipt_no TEXT UNIQUE NOT NULL,
         created_at TEXT, updated_at TEXT,
         voided_at TEXT NULL, void_reason TEXT NULL,
         legacy_id INT NULL)            -- id in the imported DB, for traceability
receipt_counters(year INT PRIMARY KEY, last_seq INT)
```

Schema versioning via SQLite `user_version` with forward-only migrations. Before any migration runs
on an existing file, the app copies it to `syndic.db.bak-<version>-<timestamp>`.

## 7. Domain rules

- **Due** for (unit, year) = override if present, else `year_fees[category]`, else 0.
- **Paid** = sum of non-voided payments for (unit, year).
- **Status**: due = 0 → *Exonéré*; paid = 0 → *Impayé*; paid < due → *Partiel*; paid ≥ due → *Payé*
  (paid > due shows the surplus as "avance", not auto-carried).
- **Arrears**: for a unit, Σ(due − paid) over earlier open years where positive; shown in the unit
  panel and as a total on the Overview.
- **Year lifecycle**: "Ouvrir l'exercice N+1" copies fee table from N. "Ajouter un exercice
  antérieur" creates the year before the earliest one (e.g. 2025), copying the earliest year's fees
  as a starting point.
  Every year, past or current, accepts payments, fee changes and receipts. Default selected year =
  current calendar year if it exists, else the latest. Closing a year is optional and only makes it
  read-only.
- **Bank balance (en banque)**: the user enters the balance given by the bank, with its date
  (`bank_readings`). The balance on a day = the latest reading up to that day + payments − expenses
  dated after it. A new reading corrects any drift without changing earlier years. Before the first
  reading it is unknown (—); with no reading at all the account starts from 0.
- **Expected expense**: a type with a frequency is due every N months from its first month. It stays
  in "À payer" until an expense of that type is recorded for the period.
- **Unusual bill**: at least 20 % above the average of the bills before it (2 needed, 5 at most).
- **Receipt numbers**: `{PREFIX}-{YEAR}-{SEQ:04}` from `receipt_counters`, assigned in the same
  transaction as the insert. Numbers are never reused.
- **Editing a payment** keeps its receipt number and updates `updated_at`; the receipt can be
  reprinted. **Deleting** is replaced by *Annuler* (void, with reason): the row stays, the number
  stays, the reprinted receipt carries "ANNULÉ".
- Payment methods: Espèces, Virement, Versement, Chèque (+ free reference field).

## 8. Legacy import

Detection: a SQLite file with tables `residents(id, house_number, resident_name, house_type)`,
`payments(id, resident_id, amount, payment_date, payment_method, description, invoice_number)` and
`settings(key, value)`.

The file is **copied** to a temp location and read from there; the original is never opened for
writing. Mapping:

| Legacy | New |
|---|---|
| distinct `house_type` | `categories` (colours from the old `CATEGORY_COLORS` map when names match) |
| `resident_name` (trimmed, case/space-normalized, deduplicated) | `owners` — e.g. one owner for J1/6, C-1, C-2 |
| `house_number` | `units.code`; `block` derived from the code (`A-R-1`→`A`, `J1/3`→`J1`, `I-2`→`I`, `C-1`→`C` within its own category) |
| `payments.payment_date` | `paid_on`; `fiscal_year` = its year (editable after import). Unparseable date → year of `created_date`, flagged |
| `amount REAL` | `round(amount × 1000)` millimes |
| `invoice_number` | `receipt_no` kept verbatim (e.g. `VJ-202602-0001`); `receipt_counters[year]` set past the imported count |
| `description` | `note`; `resident_name` → `payer_name` |
| settings `community_*`, `invoice_prefix` | same settings; `fee_villa` / `fee_apartment` proposed as fees for villa / non-villa categories, confirmed by the user |

The import ends on a report screen: units, owners (and merges), payments per year, total amount
cross-checked against the legacy `SUM(amount)`, and any warnings. The user confirms before anything
is written. RIB and logo are not in the legacy DB; the wizard asks for them.

### 8.1 History import (old files for previous years)

The user has one old `.db` file per past year. Each can be attached to an existing residence, so
the whole history ends up in the app's single database (Paramètres › Exercices › "Importer un
fichier d'un exercice antérieur").

- **Fiscal year chosen by the user** for the whole file; the app proposes the most frequent year
  of the file's payment dates. The year is created if it does not exist (this is also how 2025 gets
  added). Payment dates are kept as they are.
- **Units matched by code** (case-insensitive). Units missing from the residence are created with
  their category (created if needed) and owner.
- **Owners matched by normalized name.** A unit whose current owner differs from the file's name
  keeps its current owner; the payment keeps the file's name as payer (snapshot), so each year's
  receipt shows who paid that year. The report lists these "owner changed" units.
- **Duplicates skipped:** a receipt number already in the database is not imported and is listed.
  Re-importing the same file changes nothing.
- Fees for that year proposed from the file's `fee_villa` / `fee_apartment` when the year has none.
- Settings, logo and accent are never touched by a history import.
- **Automatic backup** of the database (`syndic.db.avant-import-<ts>`) before writing; one-click
  restore comes with backup/restore (M7).
- Same cross-check as §8 before commit: per-year count and total written = report.

## 9. UI

### 9.1 Direction (from ui-ux-pro-max + unslop)

- **Product**: the accounts book of one residence, for its treasurer.
- **Character**: precise, sober, a little warm.
- **World**: a treasurer's ledger and receipt book; the residence plan.
- **Moments** (the only places with rich colour): the Overview donut; the residence plan tiles.
- **Signature**: receipt numbers set in mono like a stamped counter (`N° VJ-2026-0042`), on paid
  items and on the printed receipt.

### 9.2 Tokens

- Neutrals: graphite ramp (unslop tokens), light default, dark + system modes. Surfaces stay grey.
- **Accent: user-defined** (e.g. orange, default ink blue `#2F55D4`). From one hex the
  app derives, in OKLCH: `--accent` (fills), `--on-accent` (black or white, whichever reaches 4.5:1),
  `--accent-ink` (darkened/lightened until 4.5:1 on the surface, used for accent text/links),
  `--accent-soft` (selection/background tint). Colour picker shows presets + hex and a live contrast
  preview. The same accent drives receipts.
- Status: Payé green, Partiel amber, Impayé red, Exonéré neutral — toned to the ramp; always paired
  with a label or icon, never colour alone.
- Category colours: user-editable, shown only as small dots/bars.
- Type: IBM Plex Sans (UI, 400/500, 600 rare, tabular figures for amounts), IBM Plex Mono for
  unit codes and receipt numbers,
  `tabular-nums`, sentence case, no uppercase tracked labels.
- Icons: lucide 16 px, stroke 1.5, text colour.
- Spacing on a 4 px grid; radii: controls 8, cards 12, panels 16.
- Motion: one easing `cubic-bezier(0.22,1,0.36,1)`; hover 150 ms (colour only); page enter
  fade + 8 px rise 300 ms; sheets slide 320 ms; figures tween on change; respects
  `prefers-reduced-motion`. No looping, bouncing or hover-scale.

### 9.3 Community identity

The uploaded logo (PNG/JPG/SVG, stored as PNG) appears in the sidebar header, on receipts and
statements, and is set at runtime as the window/taskbar icon. The installer/shortcut icon is the
product's own icon (fixed at build time — Windows reads it from the `.exe`).

### 9.4 Shell

Sidebar (248 px): community logo + name, then **Aperçu**, **Recettes**, **Dépenses**, and
**Paramètres** at the bottom. Top bar: page title, year selector (`Exercice 2026 ▾`), primary action
"Nouveau paiement" (Ctrl+N), global search (Ctrl+K) over units/owners/receipt numbers.

### 9.5 Aperçu (home, opens on launch)

```
Exercice 2026                                         [2026 ▾]  [+ Nouveau paiement]
┌ 63 %                      houses with arched windows ───────────────────┐
│ 15 logements sur 24 à jour                                                  │
├ Encaissé ────────┬ Dépensé ─────────┬ En banque  ✎ ─────┬ Reste à encaisser ┤
└──────────────────┴──────────────────┴───────────────────┴───────────────────┘
┌ Recettes et dépenses par mois ──────────────────────────────────────────────┐
└─────────────────────────────────────────────────────────────────────────────┘
┌ Recettes par catégorie ┐┌ Dépenses par type ┐┌ Derniers mouvements ────────┐
├ À relancer ────────────┤├ Dépenses à payer ─┤│                             │
└────────────────────────┘└───────────────────┘└─────────────────────────────┘
```
Income uses the accent, expenses a neutral ink (`--out`; ochre when the accent is itself a grey).
The drawing is always the same (white houses, a dome, cypresses, 24 arched windows), whatever the
size of the residence: the share of lit, half-lit and dark windows is the share of units paid, partly paid and
unpaid. Fully lit only when everyone has paid. Exempt units are left out. Clicking it opens Recettes.
The large figures use Figtree, the rest of the interface DM Sans.
Category list = thin bars, one accent, ranked.

### 9.6 Recettes

Toolbar: search, filters (catégorie, statut), segmented view switch, "Exporter l'état (PDF)".

- **Plan** (default): grouped by category, then block. Each unit is a tile: code (mono), owner short
  name, a status edge + label; partial shows a thin progress line. Dense, keyboard-navigable.
- **Propriétaires**: cards — owner name, their units as chips, due/paid for the year, status.
  Owners with several units show one combined figure.
- **Journal**: table of all payments of the year — N° reçu, date, logement, payeur, mode, montant,
  actions (Reçu, Modifier, Annuler). Sortable, voided rows struck through.
- **Historique**: one row per unit (code, current owner), one column per fiscal year; each cell
  shows the payment date (or dates) and status for that year — payé / partiel / impayé / exonéré.
  The whole history of the residence on one screen. Excel export comes with documents (M5).

Clicking a tile, card or row opens a **right sheet** (420 px): unit or owner header, due / paid /
remaining for the year, arrears, payment history across all years, "Enregistrer un paiement".

**Payment dialog**: amount (pre-filled with the remaining due), date (today), mode, référence, note.
Buttons: *Enregistrer* and *Enregistrer et imprimer le reçu*. Validation inline. On success a toast
shows the receipt number with "Ouvrir le reçu".

### 9.7 Dépenses

First use offers a ready-made list of types (gardien, STEG, SONEDE, jardinage…) to keep or drop.

- **Par mois** (default): bar chart that is also the month menu; the month's list, À payer (button
  Payer, amount asked when it varies) then Payé; the latest bills of each kind, an unusual one in red.
- **Historique**: every expense of the year, with search. Clicking a row opens it.

Expenses can be edited and deleted (no receipt number depends on them). Types live in Paramètres.

### 9.8 Paramètres

Sections: Communauté (identity, contact, RIB, logo, accent, theme) · Catégories et cotisations (per
year) · Logements et propriétaires (CRUD, assign owner, paste-from-Excel rows) · Dépenses (types) ·
Exercices (bank balance, open new year, close) · Reçus (prefix, footer text, output folder) · Données (backup, restore,
open data folder, import a legacy database) · À propos (version, licence, GitHub link).

### 9.9 First launch

Setup wizard with two paths:
1. **Créer une résidence**: identity (name, logo, accent) → categories and this year's fees → units
   and owners (add rows or paste from Excel: `code ⇥ propriétaire ⇥ catégorie`) → done.
2. **Importer une base existante**: pick file → import report (§8) → confirm fees → logo, RIB,
   accent → done.

## 10. Documents (PDF)

Rendered in Rust with Typst templates and embedded fonts. Nothing has to be found in a folder:
every document opens in an in-app preview with **Imprimer** (Windows print dialog),
**Enregistrer sous…** and **Ouvrir le dossier**.

**Reçu** — the old app's layout is kept as is (the user likes it), only the data source changes:
- header: logo left, residence name / address / city / phone right; thin divider;
- left block "FACTURER À": payer name (large), "<catégorie> N° <logement>";
- right block: NUMÉRO DE REÇU `#…`, DATE, PAIEMENT;
- items table DESCRIPTION / MONTANT (dark header `#2C3E50`), description defaults to
  "Frais de syndic / Cotisation";
- totals: Sous-total (grey), TOTAL (green `#27AE60`, bold);
- boxed "COORDONNÉES BANCAIRES" with the RIB from settings (no longer hard-coded);
- footer "Merci pour votre confiance." (or the receipt footer setting);
- only addition: an "ANNULÉ" watermark on voided receipts. A4, same proportions as the old one.
Receipts are generated on demand from the database (always reproducible, nothing to store or
clean up); the receipt list lives in Recettes › Journal and in each unit's panel.

**Rapport du syndic** (A4, replaces the old "Exporter Tableau"), button in Recettes:
- page 1: residence header, exercice, generation date; summary figures (collected, outstanding,
  balance, arrears); donut of units by status; collection rate per category (bars); collections
  per month (bars);
- following pages: one table per category — logement, propriétaire, dû, payé, reste, statut
  (unpaid rows highlighted, colour never the only signal); totals per category and overall;
- written to `Documents\Syndic Manager\Rapport du syndic <année>.pdf`, **overwritten at every
  generation** so there is never a pile of old copies; the preview opens right after, with
  "Ouvrir le dossier" to share the file.

**Rapport des dépenses** (button in Dépenses): figures, expenses per month, table of types by month,
latest expenses. **Bilan** (button in Aperçu): one page with income, expenses and the bank balance.

## 11. Packaging, GitHub, releases

- Bundler: **NSIS** installer, `installMode: currentUser`, French language, desktop + Start-menu
  shortcuts, launches the app at the end, embeds the WebView2 bootstrapper. Output:
  `Syndic-Manager_<version>_x64-setup.exe`.
- App icon: a new product icon (generic ledger/building mark) drawn as SVG/1024 px PNG, then
  `npm run tauri icon` generates every size. The old 16/24 px `icon.ico` is too small to reuse.
- Version single source: `package.json`; `tauri.conf.json` points to it; Cargo version kept in sync
  by a `scripts/bump-version` step.
- Git: `main` always releasable; feature branches; Conventional Commits; `CHANGELOG.md`
  (Keep a Changelog). Tags `vMAJOR.MINOR.PATCH`.
- CI (`ci.yml`, on push/PR): `cargo fmt --check`, `cargo clippy -D warnings`, `cargo test`,
  `npm ci`, `svelte-check`, `vitest`, `tauri build` smoke on `windows-latest`.
- Release (`release.yml`, on tag `v*`): `tauri-apps/tauri-action` builds the installer and attaches
  it to a draft GitHub Release with the changelog section.
- Dev one-liner: `scripts/bootstrap.ps1` checks/installs VS Build Tools (C++), rustup, Node via
  winget, then `npm ci`; `npm run dev` starts the app.
- **The repo ships no data.** `.gitignore` excludes every database (`*.db`, WAL/SHM, backups),
  generated PDFs, local branding, `.env`/keys, `target/`, `node_modules/`, `dist/`. Nothing about any
  community (name, RIB, logo, residents) exists in source code or defaults.
- **Created on first launch**: when someone installs from GitHub, the app creates
  `%APPDATA%\SyndicManager\` and an empty `syndic.db` (migrations applied), then opens the setup
  wizard (§9.9), which writes their community info, logo, accent, categories, fees and units into
  that local file. Documents folders are created on first PDF.

## 12. Testing

- Rust unit tests: millimes parsing/formatting, status calculation, arrears, receipt numbering
  (concurrency within a transaction), void/edit rules, amount-in-words.
- Migration tests: empty DB → latest; each migration on a fixture.
- Import tests on a **synthetic** legacy fixture (`src-tauri/tests/fixtures/legacy.db`, built by a
  script) covering duplicate owners, malformed dates, REAL rounding, receipt-number preservation and
  total cross-check. The real DB in `../old/` is used only for a manual local check.
- Frontend: vitest for formatting and accent-contrast derivation; svelte-check.
- Manual release checklist: fresh install on a clean Windows user, import, record payment, print
  receipt, backup/restore, uninstall keeps data.

## 13. Milestones

1. ✅ Scaffold (Tauri + Svelte + Tailwind), tokens, shell, DB + migrations, settings, CI. → `v0.1.0`
2. ✅ Setup wizard (create path), categories/fees/units/owners CRUD.
3. ✅ Legacy import with report. → `v0.2.0` — plus FR/EN, zoom, resizable sidebar, loading states.
4. ✅ Recettes and past years: audit fixes (interface guidelines, animation performance); "Ajouter un
   exercice antérieur"; history import of old files per year (§8.1); plan, owners, journal,
   historique, unit/owner panel, payment dialog, edit/void, arrears.
5. ✅ Documents: receipt (old layout) and Rapport du syndic generated in Rust, in-app preview,
   Windows print dialog, save as, open folder; report overwritten per year. → `v0.3.0`
6. ✅ Aperçu with live figures, donut and category bars, latest payments.
7. ✅ Paramètres complete: backup/restore, receipt settings, currency. → `v0.4.0`
8. ✅ Icon, installer polish, release workflow, README with screenshots. → `v1.0.0`
9. ✅ Dépenses: types, à payer, bank balance, Rapport des dépenses, Bilan.
Later: auto-updater (`tauri-plugin-updater` with signed GitHub releases), other
income, code signing.

## 14. Calls made by Claude (for review)

- Product name "Syndic Manager", repo `syndic-manager`, MIT licence, public repo.
- Owners and units are separate entities; "Users" tab became "Propriétaires" inside Recettes.
- Money in millimes; currency label/decimals configurable (default `DT`, 3 decimals).
- Legacy payments assigned to the year of their payment date.
- Overpayment shown as "avance", not carried to next year.
- Payments are voided, never deleted; edits keep the receipt number.
- New receipt format `PREFIX-YEAR-SEQ`; legacy numbers kept as-is.
- Logo stored inside the DB; PDFs written to `Documents\Syndic Manager`.
- Receipt: the old layout kept as is, on A4; no amount in words (user prefers the old layout).
- Report file named per year and overwritten, so the 2025 and 2026 reports can coexist while
  regenerating never piles up copies.
- Previous years are added one at a time before the earliest existing year.
- NSIS per-user installer, unsigned for now.

## 15. Left to the builder

Exact crate/package versions; Typst embedding wrapper choice; component internals; icon artwork;
empty-state wording; keyboard shortcut details beyond Ctrl+N / Ctrl+K; how paste-from-Excel parses
edge cases.

## Shared residence (added 2026-12-22)

- Optional. The local SQLite file stays the working copy; Turso holds the shared copy, reached over its HTTP API (`src-tauri/src/sync`).
- Every change goes through `AppState::write`: local transaction, changed rows sent online as version n+1, local commit only once accepted. If another PC was first: roll back, fetch, run again.
- Online: mirrors of the shared tables, `syndika_meta` (residence, schema, version) and `syndika_log` (one entry per change).
- No internet: reading works, saving is refused. Fetch at startup, every 45 s, on window focus and before the report.
- Per-PC settings (theme, language, zoom, sidebar, PDF folder) are never sent. The key lives in Windows Credential Manager.
- Restoring a backup replaces the data for every PC. A PC with an older schema than the online copy must update first.
