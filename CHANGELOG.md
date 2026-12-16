# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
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
