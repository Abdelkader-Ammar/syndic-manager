# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/).

## [Unreleased]

## [1.0.0] - 2026-12-18

Première version de **Syndika** : la gestion des cotisations d'une résidence, sur votre
ordinateur, sans compte ni Internet.

### Résidence
- Assistant de démarrage : nom, adresse, téléphone, RIB, logo et couleur de la résidence ;
  catégories de logements avec leur cotisation annuelle ; logements et propriétaires saisis ou
  collés depuis Excel.
- Import de la base de l'ancienne application Syndic, avec un rapport avant toute écriture
  (logements, propriétaires, catégories, paiements par année, totaux vérifiés).
- Affichage par bloc (Bloc A, Bloc B…) pour les catégories qui le demandent, comme les immeubles.

### Recettes
- Paiements en une ou plusieurs fois, corrigés ou annulés avec un motif. Numéros de reçu
  `PRÉFIXE-ANNÉE-0001`, jamais réutilisés.
- Plan de la résidence avec l'état de chaque logement, fiches propriétaires, paiements de
  l'exercice et historique de chaque logement sur toutes les années.
- Exercices antérieurs : ajout de l'année précédente et import des anciennes bases, année par
  année, dans un seul fichier (doublons ignorés, sauvegarde automatique avant chaque import).

### Aperçu
- Encaissé, reste à encaisser, solde et arriérés ; encaissements cumulés comparés à l'année
  précédente ; état des logements ; avancement par catégorie ; derniers paiements ; logements à
  relancer.

### Documents
- Reçu PDF pour chaque paiement, avec la mention « ANNULÉ » sur les reçus annulés.
- **Rapport du syndic** : un PDF par exercice (chiffres, graphiques, tableau par catégorie),
  enregistré dans `Documents\Syndika` et remplacé à chaque génération.
- Aperçu dans l'application avec Imprimer, Enregistrer sous… et Ouvrir le dossier.

### Paramètres
- Préfixe des reçus, pied de page, monnaie et nombre de décimales, dossier des documents.
- Sauvegarde dans un fichier et restauration en un clic, y compris des copies faites
  automatiquement avant chaque mise à jour, import ou restauration.
- Français ou anglais, taille d'affichage de 80 % à 200 %, thème clair, sombre ou système.

### Mises à jour automatiques
- Syndika vérifie au démarrage s'il existe une nouvelle version, affiche les nouveautés et
  l'installe en un clic. Chaque mise à jour est signée : une version modifiée est refusée.

### Vos données
- Tout reste sur cet ordinateur, dans `%APPDATA%\SyndicManager\syndic.db`.

### Prochaine version
- **Dépenses** : saisie des dépenses de la résidence (entretien, eau, électricité, gardiennage,
  réparations…) avec leurs factures, un vrai solde recettes − dépenses, et une page dépenses dans
  le Rapport du syndic. Elle s'installera automatiquement depuis cette version.
