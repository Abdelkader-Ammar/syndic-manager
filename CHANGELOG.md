# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Backups: "Créer une sauvegarde…" writes the whole residence to one file; "Restaurer" puts back
  that file or any automatic copy (made before updates, imports and restores), after saving the
  current data first.
- Paramètres › Reçus et monnaie: receipt number prefix with the next number shown, receipt footer,
  currency symbol and decimals (3, 2 or 0), and the folder where documents are written.
- Receipts as PDF, in the original app's layout (logo, residence, bill-to, receipt details, line
  item, totals, bank details), "ANNULÉ" watermark on voided receipts. Opened from the payments
  list, a unit's panel, or right after recording a payment ("Afficher le reçu").
- Rapport du syndic: one PDF per fiscal year with total due, collected, outstanding and balance,
  units by status, collection rate per category, collections per month, and a table per category
  (three pages for a residence of about 60 units). Written to
  `Documents\Syndic Manager\Rapport du syndic <année>.pdf` and replaced at each generation.
- Document preview inside the app with Imprimer, Enregistrer sous… and Ouvrir le dossier.
- Aperçu: cumulative collections chart against the year's dues and the previous year, units by
  status, progress per category, latest payments, and the units to follow up.
- "Par bloc" switch per category (Paramètres › Catégories): its units are shown block by block
  (Bloc A, Bloc B…) in Recettes, Toutes les années and Paramètres › Logements; other categories
  stay in one group.
- Launch screen shown from the first frame while the app loads.

### Changed
- A payment's fiscal year can no longer be changed when editing it (it is part of the receipt
  number); void it and record it again instead.
- Aperçu: fewer secondary lines; collection rate shown next to each category.
- Interface type is IBM Plex Sans (codes and receipt numbers in IBM Plex Mono).
- Recettes views renamed "Paiements" (this year's payments) and "Toutes les années" (history grid).

- Payments: record (Ctrl N or "Nouveau paiement"), edit and void with a reason, for any fiscal
  year. Receipt numbers `PREFIX-YEAR-0001`, never reused; voided payments stay in the history.
- Recettes: residence plan by category and block with status per unit, owners view, payment
  journal with totals, and a history grid of every unit across every fiscal year with payment dates.
- Unit and owner side panels: due, paid, remaining, arrears, all payments across years.
- Past fiscal years: "Ajouter l'exercice 2025" (fees copied), and import of old files year by year
  into the same database — units matched by code, owners by name, duplicates skipped, receipt
  numbers reused by the old app imported with a `/year` suffix, owner changes listed, automatic
  backup before each import.
- Aperçu shows live figures: collected (with collection rate), outstanding, balance, arrears.
- Import of the previous application's database: report before import (units, owners, categories,
  payments per year, total check against the old database, warnings), fee confirmation per category
  and year, receipt numbers kept, original file never modified. Available in the setup wizard and in
  Paramètres > Données.
- English and French interface (Paramètres > Affichage, or follows Windows), including error messages.
- Display size from 80 % to 200 % (Ctrl + scroll, Ctrl + / Ctrl −, Ctrl 0); the layout adapts and
  the sidebar switches to icons when space runs out.
- Resizable sidebar (drag its edge, arrow keys on the handle) and collapse to icons (Ctrl B).
- Loading states: boot screen, skeleton rows and figures, busy buttons, without flashing on fast loads.
- Delete confirmation for units and owners.

### Changed
- Interface guidelines and animation audit: "…" on loading labels, confirmation before deleting a
  category or removing the logo, warning before leaving unsaved settings, smoother sidebar resizing,
  no animated shadows or filters.
- Interface font is now Geist, with Geist Mono for amounts and receipt numbers.
- Shorter, plainer interface copy.
- First-launch setup wizard: identity (name, city, logo, accent), categories and yearly fees, units.
- Paramètres > Catégories et cotisations: categories with colour and yearly fee per exercice.
- Paramètres > Logements: units and owners, search, add/edit dialogs, paste from Excel
  (logement, propriétaire, catégorie) with live preview; existing units are updated, owners
  are matched regardless of case, spaces or accents.
- Paramètres > Exercices: open the next year (fees copied), opening balance of the first year.
- Community logo (PNG, JPEG, SVG ≤ 2 MB) stored in the database, shown in the sidebar; a PNG also
  becomes the window and taskbar icon.
- Aperçu checklist now reflects what is actually configured.
- `SYNDIC_DATA_DIR` environment variable for developers to test against a throwaway data folder.
- Application skeleton: Tauri 2 + Svelte 5 + Tailwind CSS v4, Geist fonts bundled offline.
- Local SQLite database in `%APPDATA%\SyndicManager\syndic.db`, schema v1 (categories, owners,
  units, fiscal years, fees, payments, receipt counters), automatic backup before migrations.
- App shell: sidebar, fiscal year selector, Aperçu / Recettes / Dépenses / Paramètres pages.
- Paramètres > Communauté: residence identity, RIB, custom accent colour with live preview and
  contrast check, light / dark / system theme.
- CI on Windows: type check, unit tests, rustfmt, clippy, Rust tests, release build.
