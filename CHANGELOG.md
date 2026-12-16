# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Application skeleton: Tauri 2 + Svelte 5 + Tailwind CSS v4, IBM Plex fonts bundled offline.
- Local SQLite database in `%APPDATA%\SyndicManager\syndic.db`, schema v1 (categories, owners,
  units, fiscal years, fees, payments, receipt counters), automatic backup before migrations.
- App shell: sidebar, fiscal year selector, Aperçu / Recettes / Dépenses / Paramètres pages.
- Paramètres > Communauté: residence identity, RIB, custom accent colour with live preview and
  contrast check, light / dark / system theme.
- CI on Windows: type check, unit tests, rustfmt, clippy, Rust tests, release build.
