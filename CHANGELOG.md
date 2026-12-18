# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- Automatic updates: Syndika checks GitHub for a newer version at startup and from
  Paramètres › À propos, shows what's new, then downloads, verifies the signature, installs and
  restarts. Installers are signed; an update with a bad signature is refused.

## [1.1.1] - 2026-12-17

### Changed
- New app icon: a paid receipt on a sky-blue tile, filling the whole icon.

## [1.1.0] - 2026-12-17

### Changed
- The app is now called **Syndika**, with a new icon.
  Your data stays where it was (`%APPDATA%\SyndicManager`).
- New documents are written to `Documents\Syndika`.

## [1.0.0] - 2026-12-17

First release.

### Résidence
- Setup wizard: residence identity (name, address, city, phone, email, RIB, logo, accent colour),
  categories with their yearly fee, units and owners typed in or pasted from Excel.
- Import of the previous Syndic application's database, with a report before anything is written
  (units, owners, categories, payments per year, totals checked against the old file).
- Categories can show their units block by block ("Par bloc"), e.g. apartment buildings.

### Recettes
- Payments in one or several instalments, edited or voided with a reason. Receipt numbers
  `PREFIX-YEAR-0001` are never reused; a payment keeps its fiscal year.
- Views: residence plan with the status of every unit, owners, payments of the year, and every
  unit across all years with payment dates.
- Unit and owner panels: due, paid, remaining, arrears and every payment.
- Past fiscal years: add the year before the earliest one, and import old files year by year into
  the same database (duplicates skipped, owner changes listed, backup first).

### Aperçu
- Collected, outstanding, balance and arrears; cumulative collections against the year's dues and
  the previous year; units by status; progress per category; latest payments; units to follow up.
- Figures count up and charts draw in; nothing moves when Windows asks for reduced motion.

### Documents
- Receipt PDF in the original layout, "ANNULÉ" on voided receipts; shown after a payment is
  recorded, or from the payments list and unit panels.
- Rapport du syndic: one PDF per fiscal year (figures, charts, a table per category), written to
  `Documents\Syndic Manager` and replaced at each generation.
- Preview in the app with Imprimer, Enregistrer sous… and Ouvrir le dossier.

### Paramètres
- Receipt prefix with the next number shown, receipt footer, currency symbol and decimals,
  documents folder.
- Backup to a file and restore from a file or from the automatic copies made before updates,
  imports and restores.
- French and English, display size from 80 % to 200 %, resizable and collapsible sidebar,
  light, dark or system theme.

### Data
- Everything is stored on this computer in `%APPDATA%\SyndicManager\syndic.db`; a copy is made
  automatically before every format update.
