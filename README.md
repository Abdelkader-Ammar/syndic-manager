<img src="docs/logo.png" width="80" alt="" />

# Syndika

A Windows app for managing a residence's annual dues: who has paid, what is still owed, receipts,
and the syndic's report for each fiscal year. Everything stays on your computer.

![Fiscal year overview](docs/screenshots/apercu.png)

## What it does

- **Overview** of the fiscal year: collected, outstanding, balance, arrears, cumulative collections
  compared with the previous year, units by status, progress per category, latest payments and
  units to follow up.
- **Income**: a plan of the residence by category (and by block if you want), owner cards, the
  year's payments, and every unit's history across all years.
- **Payments** in one or several instalments, edited or voided with a reason; receipt numbers
  `PREFIX-YEAR-0001` are never reused.
- **PDF receipts** and the **syndic report** (one file per fiscal year, replaced each time it is
  generated), with preview, printing and saving from inside the app.
- **Past fiscal years**: add the previous year and import old databases, year by year, into a
  single file.
- **Customisation**: name, address, bank details, logo, colour, categories and fees, receipt
  prefix, currency, French or English, display size.
- **Backup and restore** in one click.
- **Automatic updates**: each new version is signed and installs itself.

The interface and documents are in French by default, with English available in the settings.

| Receipt | Syndic report |
| --- | --- |
| ![Receipt](docs/screenshots/recu.png) | ![Syndic report](docs/screenshots/rapport.png) |

## Installation

1. Download `Syndika_<version>_x64-setup.exe` from the [Releases](../../releases/latest) page.
2. Run it. It installs for the current user, with no administrator rights needed.
3. On first launch, a wizard walks you through the residence's identity, fees and units. You can
   also import the database from the old Syndic application.

After that, Syndika keeps itself up to date: at startup it checks for a new version and offers to
install it (also available from **Paramètres › À propos**).

The installer is not code-signed, so Windows SmartScreen may show "Windows protected your PC".
Click **More info**, then **Run anyway**.

## Your data

- One file: `%APPDATA%\SyndicManager\syndic.db`. Nothing is sent over the Internet, and this
  repository contains no residence data.
- **Paramètres › Données**: create a backup to keep off the computer, or restore one.
- Before every format update, import or restore, a copy is made automatically next to the file;
  it appears in the "Restaurer" list.
- Documents are saved in `Documents\Syndika` (can be changed in **Paramètres › Reçus et monnaie**).

## Roadmap

- **Expenses**: record the residence's spending (cleaning, water, electricity, security, repairs…)
  with invoices attached, a real income − expenses balance, and an expenses page in the syndic
  report. It will arrive as an automatic update.

## Development

The setup script installs the prerequisites: Visual Studio C++ Build Tools, Rust, Node.js.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1   # once
npm run dev                                                      # run the app
npm run tauri build                                              # build the installer
```

To test without touching your real data: `$env:SYNDIC_DATA_DIR = "$env:TEMP\syndic-dev"; npm run dev`.
A demo residence (invented names):
`$env:SYNDIC_DEMO_DIR = "$env:TEMP\syndic-demo"; cargo test --manifest-path src-tauri/Cargo.toml demo_residence -- --ignored`.

Tests: `npm test` (interface) and `cargo test --manifest-path src-tauri/Cargo.toml` (Rust core).

Built with Tauri 2, Rust (SQLite, Typst for PDFs), Svelte 5 and Tailwind. Architecture and
decisions: [docs/superpowers/specs](docs/superpowers/specs).

### Publishing a version

1. Update `version` in `package.json` and `src-tauri/Cargo.toml`, and add its section to the
   [CHANGELOG](CHANGELOG.md).
2. `git tag v1.1.0 && git push origin v1.1.0`: GitHub builds the installer and publishes the
   release with the CHANGELOG notes.
3. Existing installations offer it automatically. GitHub signs the installer with the private key
   stored in the repository secrets (`TAURI_SIGNING_PRIVATE_KEY` and its password); the public key
   is in `src-tauri/tauri.conf.json`. Without that key no further update can be published, so keep
   a copy off the computer.

## Licence

[MIT](LICENSE). IBM Plex fonts under the SIL Open Font License
([src-tauri/fonts/OFL.txt](src-tauri/fonts/OFL.txt)).
