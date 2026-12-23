<img src="docs/logo.png" width="80" alt="" />

# Syndika

L'application du syndic : les cotisations, les dépenses et l'argent en banque d'une résidence, au même
endroit. Gratuite, pour Windows, en français ou en anglais. Vos données restent sur votre ordinateur.

**[Télécharger la dernière version](../../releases/latest)**

![Aperçu de Syndika : 63 % des logements à jour, les montants de l'année et le graphique par mois](docs/screenshots/apercu.png)

## Ce que fait Syndika

- **Aperçu** : la part de logements à jour, l'encaissé, le dépensé, l'argent en banque et le reste à encaisser.
- **Recettes** : qui a payé et qui doit encore, par logement ou par propriétaire. Un reçu PDF pour chaque paiement.
- **Dépenses** : salaires, STEG, SONEDE et autres frais, avec ce qui reste à payer chaque mois.
- **Rapports PDF** : les cotisations, les dépenses, et un bilan d'une page.
- **Exercices** : une année à la fois, les précédentes restent consultables.
- **Plusieurs PC** : partagez la résidence si vous le voulez.

## Installation

1. Téléchargez `Syndika_<version>_x64-setup.exe` depuis les [versions publiées](../../releases/latest) et lancez-le.
2. Si Windows affiche « Windows a protégé votre ordinateur », cliquez sur **Informations
   complémentaires**, puis sur **Exécuter quand même**.
3. Indiquez la résidence, les cotisations et les logements, ou importez une base de l'ancienne application Syndic.

Les mises à jour s'installent ensuite d'elles-mêmes au démarrage.

## Vos données

Tout est enregistré dans `%APPDATA%\SyndicManager\syndic.db`. Rien n'est envoyé en ligne tant que vous
n'activez pas le partage. Pensez à faire des sauvegardes dans **Paramètres › Données**.

## Partager entre plusieurs PC

1. Créez une base vide et une clé d'accès sur [Turso](https://turso.tech) (l'offre gratuite suffit).
2. Sur le premier PC, ouvrez **Paramètres › Données › Partager cette résidence** et collez l'adresse et la clé.
3. Sur l'autre PC, choisissez **Rejoindre une résidence partagée** au premier démarrage et collez le code
   d'invitation.

Les changements arrivent sur les autres PC en moins d'une minute. Sans internet, tout reste consultable,
mais rien ne peut être enregistré. Restaurer une sauvegarde remplace les données sur tous les PC. Le code d'invitation donne accès à toutes les données : ne l'envoyez
qu'à une personne de confiance.

## Pour les développeurs

Tauri 2, Rust, SQLite, Typst et Svelte 5.

```powershell
powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1   # installe les outils, une fois
npm run dev                                                      # lance l'application
npm test; cargo test --manifest-path src-tauri/Cargo.toml        # tests
```

Pour publier une version : changez le numéro dans `package.json` et `src-tauri/Cargo.toml`, ajoutez une
section au [CHANGELOG](CHANGELOG.md), puis poussez un tag `vX.Y.Z`. GitHub compile, signe et publie
l'installateur (gardez une copie de la clé de signature : sans elle, plus de mises à jour). Détails dans les [notes de conception](docs/superpowers/specs).

## Licence

[MIT](LICENSE). Polices DM Sans et Figtree : SIL Open Font License.
