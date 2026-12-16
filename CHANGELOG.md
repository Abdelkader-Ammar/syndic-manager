# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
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
- Application skeleton: Tauri 2 + Svelte 5 + Tailwind CSS v4, IBM Plex fonts bundled offline.
- Local SQLite database in `%APPDATA%\SyndicManager\syndic.db`, schema v1 (categories, owners,
  units, fiscal years, fees, payments, receipt counters), automatic backup before migrations.
- App shell: sidebar, fiscal year selector, Aperçu / Recettes / Dépenses / Paramètres pages.
- Paramètres > Communauté: residence identity, RIB, custom accent colour with live preview and
  contrast check, light / dark / system theme.
- CI on Windows: type check, unit tests, rustfmt, clippy, Rust tests, release build.
