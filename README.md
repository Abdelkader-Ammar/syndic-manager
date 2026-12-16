# Syndic Manager

Application Windows pour gérer les cotisations annuelles d'une résidence : qui a payé, ce qui reste
à encaisser, les reçus et le bilan de chaque exercice.

> Statut : en développement (v0.1). La saisie des logements, des paiements et les reçus PDF arrivent
> dans les prochaines versions — voir [CHANGELOG.md](CHANGELOG.md).

## Installation

1. Téléchargez `Syndic-Manager_<version>_x64-setup.exe` depuis la page
   [Releases](../../releases).
2. Lancez-le. L'installation se fait pour l'utilisateur courant, sans droits administrateur.
3. Au premier lancement, configurez votre résidence dans **Paramètres** : nom, adresse, RIB,
   couleur d'accent.

L'installeur n'est pas encore signé : Windows SmartScreen peut afficher « Windows a protégé votre
ordinateur ». Cliquez sur **Informations complémentaires** puis **Exécuter quand même**.

## Vos données

- Tout reste sur votre ordinateur, dans un seul fichier :
  `%APPDATA%\SyndicManager\syndic.db`.
- Aucune donnée n'est envoyée sur Internet. Le dépôt GitHub ne contient aucune donnée de résidence.
- Avant chaque mise à jour du format, une copie de sauvegarde est créée à côté du fichier
  (`syndic.db.bak-…`).

## Développement

Prérequis installés automatiquement par le script : Visual Studio C++ Build Tools, Rust, Node.js.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1   # une seule fois
npm run dev                                                      # lance l'application
npm run tauri build                                              # crée l'installeur
```

Pour tester sans toucher à vos vraies données : `$env:SYNDIC_DATA_DIR = "$env:TEMP\syndic-dev"; npm run dev`.

Tests : `npm test` (interface) et `cargo test --manifest-path src-tauri/Cargo.toml` (cœur Rust).

Architecture et décisions du projet :
[docs/superpowers/specs](docs/superpowers/specs).

## Licence

[MIT](LICENSE)
