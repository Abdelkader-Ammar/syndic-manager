<img src="docs/logo.png" width="80" alt="" />

# Syndika

Application Windows pour gérer les cotisations annuelles d'une résidence : qui a payé, ce qui reste
à encaisser, les reçus et le rapport du syndic de chaque exercice. Tout reste sur votre ordinateur.

![Aperçu de l'exercice](docs/screenshots/apercu.png)

## Ce que fait l'application

- **Aperçu** de l'exercice : encaissé, reste à encaisser, solde, arriérés, encaissements cumulés
  comparés à l'année précédente, état des logements, avancement par catégorie, derniers paiements
  et logements à relancer.
- **Recettes** : plan de la résidence par catégorie (et par bloc si vous le souhaitez), fiches
  propriétaires, liste des paiements de l'exercice, historique de chaque logement sur toutes les
  années.
- **Paiements** en une ou plusieurs fois, corrigés ou annulés avec un motif ; numéros de reçu
  `PRÉFIXE-ANNÉE-0001` jamais réutilisés.
- **Reçus PDF** et **Rapport du syndic** (un fichier par exercice, remplacé à chaque génération),
  avec aperçu, impression et enregistrement depuis l'application.
- **Exercices antérieurs** : ajout d'une année précédente et import des anciennes bases, année par
  année, dans un seul fichier.
- **Personnalisation** : nom, adresse, RIB, logo, couleur, catégories et cotisations, préfixe des
  reçus, monnaie, français ou anglais, taille d'affichage.
- **Sauvegarde et restauration** en un clic.

| Reçu | Rapport du syndic |
| --- | --- |
| ![Reçu](docs/screenshots/recu.png) | ![Rapport du syndic](docs/screenshots/rapport.png) |

## Installation

1. Téléchargez `Syndika_<version>_x64-setup.exe` depuis la page
   [Releases](../../releases/latest).
2. Lancez-le. L'installation se fait pour l'utilisateur courant, sans droits administrateur.
3. Au premier lancement, l'assistant vous guide : identité de la résidence, cotisations, logements.
   Vous pouvez aussi importer la base de l'ancienne application Syndic.

Ensuite, Syndika se met à jour tout seul : au démarrage, il vérifie s'il existe une nouvelle version
et propose de l'installer (aussi depuis **Paramètres › À propos**).

L'installeur n'est pas signé : Windows SmartScreen peut afficher « Windows a protégé votre
ordinateur ». Cliquez sur **Informations complémentaires** puis **Exécuter quand même**.

## Vos données

- Un seul fichier : `%APPDATA%\SyndicManager\syndic.db`. Aucune donnée n'est envoyée sur Internet,
  et ce dépôt ne contient aucune donnée de résidence.
- **Paramètres › Données** : créez une sauvegarde à garder hors de l'ordinateur, ou restaurez-en une.
- Avant chaque mise à jour du format, import ou restauration, une copie est faite automatiquement à
  côté du fichier ; elle apparaît dans la liste « Restaurer ».
- Les documents sont enregistrés dans `Documents\Syndika` (modifiable dans
  **Paramètres › Reçus et monnaie**).

## Développement

Prérequis installés par le script : Visual Studio C++ Build Tools, Rust, Node.js.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1   # une seule fois
npm run dev                                                      # lance l'application
npm run tauri build                                              # crée l'installeur
```

Pour tester sans toucher à vos vraies données : `$env:SYNDIC_DATA_DIR = "$env:TEMP\syndic-dev"; npm run dev`.
Une résidence de démonstration (noms inventés) :
`$env:SYNDIC_DEMO_DIR = "$env:TEMP\syndic-demo"; cargo test --manifest-path src-tauri/Cargo.toml demo_residence -- --ignored`.

Tests : `npm test` (interface) et `cargo test --manifest-path src-tauri/Cargo.toml` (cœur Rust).

Tauri 2, Rust (SQLite, Typst pour les PDF), Svelte 5 et Tailwind. Architecture et décisions :
[docs/superpowers/specs](docs/superpowers/specs).

### Publier une version

1. Mettez à jour `version` dans `package.json` et `src-tauri/Cargo.toml`, et la section du
   [CHANGELOG](CHANGELOG.md).
2. `git tag v1.1.0 && git push origin v1.1.0` : GitHub construit l'installeur et publie la version
   avec les notes du CHANGELOG.
3. Les installations existantes la proposent automatiquement. GitHub signe l'installeur avec la clé
   privée enregistrée dans les secrets du dépôt (`TAURI_SIGNING_PRIVATE_KEY` et son mot de passe) ;
   la clé publique est dans `src-tauri/tauri.conf.json`. Sans cette clé, plus aucune mise à jour ne
   peut être publiée : gardez-en une copie hors de l'ordinateur.

## Licence

[MIT](LICENSE). Polices IBM Plex sous licence SIL Open Font License
([src-tauri/fonts/OFL.txt](src-tauri/fonts/OFL.txt)).
