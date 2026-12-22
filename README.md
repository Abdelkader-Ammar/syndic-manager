<img src="docs/logo.png" width="80" alt="" />

# Syndika

Syndika aide le syndic d'une résidence à suivre les cotisations annuelles : qui a payé, qui doit
encore, les reçus et le rapport de l'année. L'application fonctionne sous Windows et garde
les données sur votre ordinateur, avec un partage entre plusieurs PC si vous l'activez.

![Aperçu](docs/screenshots/apercu.png)

## Fonctionnalités

- **Aperçu** de l'exercice : encaissé, reste à encaisser, solde et graphiques.
- **Paiements** en une ou plusieurs fois, chacun avec son reçu PDF.
- **Rapport des cotisations** : l'exercice en PDF, prêt à partager.
- **Plan de la résidence** : chaque logement et son propriétaire, par catégorie et par bloc.
- **Exercices précédents** : ajout des années passées et import de l'ancienne application Syndic.
- **Partage entre plusieurs PC**, facultatif, par une base en ligne qui vous appartient.
- **Sauvegarde et restauration** en un clic.
- **Mises à jour automatiques**.

| Reçu | Rapport des cotisations |
| --- | --- |
| ![Reçu](docs/screenshots/recu.png) | ![Rapport des cotisations](docs/screenshots/rapport.png) |

## Installation

1. Téléchargez `Syndika_<version>_x64-setup.exe` depuis les [versions publiées](../../releases/latest).
2. Lancez-le. Si Windows affiche « Windows a protégé votre ordinateur », cliquez sur
   **Informations complémentaires** puis **Exécuter quand même**.
3. Suivez la configuration : la résidence, les cotisations et les logements, ou l'import d'une
   ancienne base Syndic.

Les nouvelles versions s'installent d'elles-mêmes au démarrage de Syndika.

## Vos données

- Elles sont enregistrées dans `%APPDATA%\SyndicManager\syndic.db`. Rien n'est envoyé en ligne
  tant que vous n'activez pas le partage.
- Faites des sauvegardes dans **Paramètres › Données**.
- Les reçus et le rapport ne sont enregistrés en PDF que si vous cliquez sur **Enregistrer sous…**, par
  défaut dans `Documents\Syndika`.

## Partager entre plusieurs PC

1. Créez une base vide sur [Turso](https://turso.tech) (l'offre gratuite suffit) et une clé d'accès.
2. Sur le premier PC, dans **Paramètres › Données**, cliquez sur **Partager cette résidence**, collez l'adresse et la clé, puis cliquez sur **Partager**.
3. Copiez le code d'invitation. Sur l'autre PC, choisissez **Rejoindre une résidence partagée** au premier démarrage, ou
   **Rejoindre avec un code** dans **Paramètres › Données**, et collez-le.

- Il faut internet pour enregistrer. Hors ligne, tout reste consultable.
- Les changements des autres PC arrivent en moins d'une minute.
- Le code d'invitation donne accès à toutes les données : ne l'envoyez qu'à une personne de confiance.
- Restaurer une sauvegarde remplace les données sur tous les PC.

## Prochaine version

- **Dépenses** : ce que la résidence dépense, avec les factures, et le vrai solde.

## Pour les développeurs

```powershell
powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1   # installe les outils, une fois
npm run dev                                                      # lance l'application
npm test; cargo test --manifest-path src-tauri/Cargo.toml        # tests
```

Construit avec Tauri 2, Rust, SQLite, Typst et Svelte 5. Notes de conception :
[docs/superpowers/specs](docs/superpowers/specs).

**Publier une version :** mettez le numéro dans `package.json` et `src-tauri/Cargo.toml`, ajoutez
une section au CHANGELOG, puis poussez un tag (`git tag v1.1.0 && git push origin v1.1.0`). GitHub
compile et signe l'installateur ; les copies installées se mettent à jour d'elles-mêmes. La
signature utilise les secrets du dépôt `TAURI_SIGNING_PRIVATE_KEY` et
`TAURI_SIGNING_PRIVATE_KEY_PASSWORD`. Gardez une copie de cette clé en lieu sûr : sans elle, aucune
mise à jour ne pourra plus être publiée.

## Licence

[MIT](LICENSE). Police DM Sans : SIL Open Font License.
