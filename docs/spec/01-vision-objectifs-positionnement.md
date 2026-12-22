# 01 — Vision, objectifs et positionnement

| | |
| --- | --- |
| Statut | Référence de direction |
| Source | Étude fonctionnelle et technique consolidée |
| Décisions couvertes | 1 à 20, au niveau du produit |
| Nom du produit | Provisoire |

Ce document fixe la raison d'être du produit, son positionnement et les décisions déjà validées. Le détail des comportements, des modules, des formats et de la roadmap vit dans les documents 02 à 10.

## 1. Vision

Construire un gestionnaire modulaire, intelligent et sécurisé de personnalisation des environnements Linux.

Il découvre, importe, comprend, adapte, organise, applique et partage des configurations. Il reste une application Linux indépendante. Omarchy est sa première intégration native privilégiée, pas une condition de fonctionnement.

L'utilisateur garde le contrôle. Le système analyse, explique et propose. Il applique une opération seulement après validation lorsque l'opération le nécessite.

## 2. Le problème

Personnaliser un environnement Linux aujourd'hui veut dire accumuler des fichiers, des dépôts de dotfiles, des thèmes et des raccourcis qui ne se connaissent pas.

Changer de machine, de distribution ou de composant oblige à réinterpréter ces fichiers à la main. Un dépôt importé peut contenir un chemin inattendu, un secret, un script ou une configuration prévue pour un autre logiciel. Appliquer le tout d'un bloc mélange ce qui est voulu, ce qui est déjà modifié localement et ce qui ne concerne pas la machine.

Le produit existe pour rendre cette personnalisation lisible, portable et réversible, sans enfermer l'utilisateur dans une distribution, un gestionnaire de fenêtres ou un ensemble de logiciels.

## 3. Positionnement

Le produit est une application locale de gestion de configurations utilisateur.

```mermaid
flowchart LR
  user[Utilisateur]
  app[Application indépendante]
  core[Moteur local]
  omarchy[Intégration Omarchy]
  linux[Environnement Linux]

  user --> app
  app --> core
  omarchy --> core
  core --> linux
```

Trois choix fixent cette place.

| Choix | Décision validée |
| --- | --- |
| Plateforme | Linux en général |
| Intégration | Application indépendante, avec intégration Omarchy |
| Unité de personnalisation | Profils complets multi-composants |

Omarchy peut offrir une interface native. Le moteur qui découvre, résout et applique les profils reste commun à toutes les interfaces. Une installation sans Omarchy doit pouvoir réaliser le parcours principal.

Le produit gère des configurations utilisateur. Les modifications système qui exigent root ou sudo sont hors du MVP.

## 4. Philosophie

Sept principes dirigent les choix fonctionnels.

1. **Contrôle humain.** Une modification sensible de l'environnement réel attend une validation. Le système peut préparer, expliquer et prévisualiser sans écrire.
2. **Autorité du moteur.** Les adaptateurs comprennent un logiciel et proposent un plan. Le moteur décide de l'appliquer.
3. **Réversibilité.** Une application réelle s'accompagne d'une sauvegarde et d'un moyen de revenir en arrière lorsque la restauration peut être garantie.
4. **Transparence.** L'utilisateur voit les fichiers reconnus, les fichiers inconnus, les différences, les conflits et la provenance.
5. **Isolation.** Un dépôt importé et un plugin restent des entrées non fiables. Aucun script importé n'est exécuté automatiquement.
6. **Autonomie locale.** Le produit fonctionne sans compte et sans connexion. Le réseau sert à acquérir une source que l'utilisateur a demandée.
7. **Honnêteté des capacités.** Un composant, un adaptateur ou une prévisualisation annonce seulement ce qu'il sait réellement faire.

## 5. Objectifs

### 5.1 Objectif principal

Simplifier la gestion d'un environnement Linux personnel tout en laissant le choix des logiciels, de la distribution et du niveau de contrôle.

### 5.2 Capacités visées

1. Découvrir les composants installés sur une machine.
2. Analyser leurs configurations.
3. Importer des configurations depuis plusieurs sources.
4. Transformer ces configurations en profils réutilisables.
5. Personnaliser les profils visuellement ou directement dans les fichiers.
6. Gérer les dépendances et les compatibilités au niveau de la détection.
7. Prévisualiser les modifications.
8. Appliquer et restaurer des configurations en sécurité.
9. Exporter et synchroniser les profils.
10. Préparer le partage communautaire, sans le livrer dans le MVP.

### 5.3 Résultat attendu pour l'utilisateur

Un utilisateur peut constituer un environnement nommé, par exemple Developer ou Minimal, le comprendre, l'activer sur sa machine après revue, le restaurer, puis l'emporter vers une autre machine Linux sans supposer que les deux machines ont les mêmes logiciels.

## 6. Utilisateurs

Le même produit s'adresse à trois niveaux d'usage. L'interface avancée reste accessible. L'interface simple ne la remplace pas.

| Niveau | Ce que la personne fait |
| --- | --- |
| Débutant | Choisit un profil prêt à l'emploi, suit une importation guidée, lit une explication avant d'appliquer |
| Intermédiaire | Ajuste un preset, un thème et des paramètres reconnus |
| Avancé | Édite le fichier brut, le manifeste, le diff, et pilote le produit depuis le terminal |

La CLI est une interface de premier ordre. Elle porte les mêmes règles que l'interface graphique : inspection libre, modification réelle seulement à travers le moteur transactionnel, aperçu des opérations sensibles.

## 7. Périmètre de direction

Le tableau suivant fixe la frontière du MVP. Le document 02 détaille chaque domaine. Le document 10 en fait la roadmap.

| Domaine | MVP | Évolution |
| --- | --- | --- |
| Profils | Oui | Héritage multiple |
| Composants | Oui | Catalogue étendu |
| Dotfiles | Oui | Gestion avancée |
| Importation | Oui | Sources supplémentaires |
| Exportation | Oui | Catalogue communautaire |
| Plugins | Adaptateurs natifs et architecture WASM | SDK public |
| Dépendances | Détection uniquement | Installation assistée |
| Personnalisation | Studio hybride | Éditeurs avancés |
| Thèmes globaux | Oui | Bibliothèque étendue |
| Contextes | Manuels | Automatiques |
| Raccourcis | Détection et revue | Éditeur centralisé |
| Sauvegardes | Transactionnelles | Optimisation avancée |
| Synchronisation | Pull contrôlé | Push bidirectionnel |
| Omarchy | Intégration hybride | Intégrations supplémentaires |
| Multi-machines | Préparation architecturale | Synchronisation étendue |
| Catalogue en ligne | Non | Version ultérieure |

La ligne « sauvegardes transactionnelles » décrit l'intention validée par le périmètre. La stratégie de stockage exacte, notamment la sauvegarde transactionnelle hybride, reste une recommandation. Elle n'est pas la décision 21.

## 8. Hors périmètre du MVP

- Modifications système nécessitant root ou sudo.
- Installation automatique des logiciels.
- Catalogue communautaire complet.
- Activation automatique des contextes selon l'heure, le réseau ou les applications.
- Synchronisation bidirectionnelle.
- Exécution automatique de scripts provenant de dépôts importés.
- Gestion universelle de tous les formats et de tous les composants Linux.
- Daemon permanent obligatoire. Le moteur peut d'abord s'exécuter à la demande.

## 9. Critères de réussite

Le MVP est utilisable lorsqu'une personne peut :

1. Installer l'application sans dépendre d'Omarchy.
2. Découvrir ses composants Linux.
3. Créer un profil.
4. Importer un dépôt de configurations.
5. Examiner les fichiers reconnus et les fichiers inconnus.
6. Résoudre les problèmes d'importation.
7. Prévisualiser les changements.
8. Activer un profil après validation.
9. Restaurer l'état précédent.
10. Exporter son profil.
11. Gérer ses profils depuis la CLI et l'interface graphique.
12. Utiliser l'intégration Omarchy sans seconde implémentation du moteur.

Une erreur d'application doit rester visible. L'interface ne présente jamais un environnement comme modifié lorsque la transaction n'a pas abouti.

## 10. Registre des décisions validées

Ces décisions sont acquises. Les documents suivants les précisent.

| Nº | Domaine | Décision retenue |
| --- | --- | --- |
| 1 | Plateforme | Linux en général |
| 2 | Intégration | Application indépendante, plus Omarchy |
| 3 | Shells | Profils complets multi-composants |
| 4 | Périmètre des modifications | Configurations utilisateur uniquement |
| 5 | Activation des profils | Hybride : remplacement ciblé et fusion |
| 6 | Modifications manuelles | Détection, diff et confirmation |
| 7 | Plugins | Adaptateurs Rust et plugins WASM isolés |
| 8 | Héritage | Profils héritables |
| 9 | Parents | Héritage simple dans le MVP, multiple ensuite |
| 10 | Fusion | Fusion intelligente et explicite |
| 11 | Component Registry | Registre hybride |
| 12 | Autorité des adaptateurs | Ils proposent, le moteur décide |
| 13 | Dépendances | Détection uniquement dans le MVP |
| 14 | Synchronisation | Progressive |
| 15 | Catalogue communautaire | Développement ultérieur |
| 16 | Configuration Studio | Hybride |
| 17 | Prévisualisation | Progressive |
| 18 | Thèmes | Globaux, avec overrides locaux |
| 19 | Contextes | Activation manuelle |
| 20 | Raccourcis | Détection et résolution assistée |
| 21 | Manifestes | Schéma 1 en TOML, document 11 |
| 22 | Index local | SQLite schéma 1, document 11. Les définitions restent des fichiers |
| 23 | API locale | JSON version 1, sur l'entrée standard ou un socket Unix. Une version inconnue est refusée. Aucun daemon n'est exigé |

Lecture courte des décisions qui engagent la direction :

- Un profil est un environnement nommé, composé de plusieurs composants. L'absence d'un composant dans un profil enfant ne signifie pas sa suppression.
- L'activation mélange remplacement ciblé et fusion. La fusion est explicite.
- Une modification faite à la main sur un fichier suivi est détectée, montrée et confirmée avant d'être écrasée.
- Le registre des composants est hybride : définitions intégrées et apports des plugins.
- Le studio mélange édition visuelle, édition structurée et édition brute. Tous les composants n'offrent pas les trois modes.
- La prévisualisation progresse selon ce que l'adaptateur sait réellement fournir : statique, isolée, puis active.
- Un thème global fournit des tokens. Un override local prime sur la valeur globale correspondante.
- Un contexte est une situation d'usage. Il référence un profil. Il ne le modifie pas. L'utilisateur l'active lui-même.
- Les conflits de raccourcis sont expliqués. Le MVP propose une correction. Il ne remappe rien en silence.

## 11. Sujets ouverts

L'étude technique propose des choix. Ils restent des propositions tant qu'ils ne figurent pas dans le registre ci-dessus.

| Sujet | Proposition actuelle | Statut |
| --- | --- | --- |
| Stratégie exacte de sauvegarde | Transactionnelle hybride | À valider |
| Multi-machines | Compatibilité préparée dans le MVP, synchronisation automatisée plus tard | À formaliser |
| Interface graphique | GPUI | À vérifier techniquement |
| Processus long | Pas de daemon obligatoire au départ | Proposition |
| Runtime des plugins | WASM à capacités contrôlées | Architecture validée par la décision 7, runtime à choisir. La décision 23 ne choisit pas ce runtime |
| Paquet exporté | `.lcp` | Nom provisoire |
| Mises à jour, migrations de schéma, packaging, publication | Non spécifiés | À étudier |

Le document 05 reprendra ces propositions avec leurs critères d'acceptation. Il ne les transformera pas en décisions.

## 12. Identité provisoire

En attendant un nom validé, les documents utilisent :

- **Produit :** gestionnaire de personnalisation Linux.
- **Identifiant technique :** `linux-customizer`.
- **Paquet exporté :** `.lcp` (Linux Customization Package).
- **Données applicatives :** arborescence XDG sous ce même identifiant. Les configurations actives restent à leurs emplacements natifs.

Le dépôt `omarchy-shells` contient aujourd'hui un basculeur de shells Quickshell. Cette spécification ne redéfinit pas ce CLI. Elle décrit le produit dans lequel une bascule de shell pourrait devenir un composant parmi d'autres.

## 13. Documents suivants

| Document | Ce qu'il ajoutera sans rouvrir ce registre |
| --- | --- |
| 02 | Domaines fonctionnels, acteurs, limites précises du MVP |
| 03 | Comportements attendus des profils, imports, thèmes, contextes et raccourcis |
| 04 | Contraintes Linux, distributions cibles, place d'Omarchy |
| 05 | Choix technologiques encore ouverts et critères pour les trancher |
| 06 | Modules, flux et responsabilités |
| 07 | Contrat des adaptateurs, sandbox, capacités |
| 08 | Entités, relations, manifestes |
| 09 | Menaces, transactions, importations non fiables, confidentialité |
| 10 | Phases, tests, critères de livraison |
| 11 | Schéma de manifeste et index local proposés |
