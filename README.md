<img src="docs/logo.png" width="80" alt="" />

# Syndika

Syndika helps a residence's syndic track annual dues: who paid, who still owes, receipts, and a
yearly report. It runs on Windows and keeps all data on your computer.

![Overview](docs/screenshots/apercu.png)

## Features

- **Overview** of the year: money collected, still owed, balance, and charts.
- **Payments** in one or several instalments, each with a printable receipt.
- **Syndic report**: a clear PDF of the year, ready to share.
- **Residence plan**: every unit and owner, grouped by category and block.
- **Past years**: add earlier years and import the old Syndic app's files.
- **Backup and restore** in one click.
- **Automatic updates**.

| Receipt | Syndic report |
| --- | --- |
| ![Receipt](docs/screenshots/recu.png) | ![Syndic report](docs/screenshots/rapport.png) |

## Install

1. Download `Syndika_<version>_x64-setup.exe` from [Releases](../../releases/latest).
2. Run it. If Windows says "Windows protected your PC", click **More info** → **Run anyway**.
3. Follow the setup: residence details, fees and units, or import an old Syndic database.

New versions install themselves when Syndika starts.

## Your data

- Stored in `%APPDATA%\SyndicManager\syndic.db`. Nothing is sent online.
- Make backups in **Paramètres › Données**.
- PDFs are saved in `Documents\Syndika`.

## Coming next

- **Expenses**: record what the residence spends, with invoices, and see the real balance.

## For developers

```powershell
powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1   # install tools, once
npm run dev                                                      # run the app
npm test; cargo test --manifest-path src-tauri/Cargo.toml        # tests
```

Built with Tauri 2, Rust, SQLite, Typst and Svelte 5. Design notes:
[docs/superpowers/specs](docs/superpowers/specs).

**Releasing:** set the version in `package.json` and `src-tauri/Cargo.toml`, add a CHANGELOG
section, then push a tag (`git tag v1.1.0 && git push origin v1.1.0`). GitHub builds and signs the
installer; installed copies update themselves. Signing uses the repository secrets
`TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`; keep a copy of that key
safe, or no further updates can be published.

## Licence

[MIT](LICENSE). IBM Plex fonts: SIL Open Font License.
