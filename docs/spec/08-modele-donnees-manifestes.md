# 08 — Modèle de données et manifestes

| | |
| --- | --- |
| Statut | Modèle conceptuel. Le stockage SQLite et le format TOML sont des propositions |
| S'appuie sur | [02](02-etude-fonctionnelle-perimetre.md), [03](03-cahier-des-charges-fonctionnel.md), [05](05-etude-technique.md) |

Les fichiers de configuration restent sur le disque. La base locale, si la proposition SQLite est retenue, ne contient que des métadonnées, des rapports et des historiques.

Le [document 11](11-manifestes-et-metadonnees.md) est le schéma 1 retenu, décisions 21 et 22. Le moteur de la phase 1 dans `core/` le charge.

## 1. Entités

| Entité | Responsabilité |
| --- | --- |
| Environment | Machine courante : OS, architecture, gestionnaires détectés |
| Component | Définition connue, native ou plugin |
| Installation | Détection réelle d'un composant sur la machine |
| Configuration | Fichier ou ensemble de fichiers associé à une installation |
| Profile | Définition d'un profil, parent inclus |
| ProfileComponent | Lien profil–composant : hérité, activé, désactivé, stratégie |
| Preset | Configuration préconstruite d'un composant |
| Theme | Tokens du thème |
| ThemeOverride | Valeur locale qui prime |
| Context | Référence à un profil et réglages complémentaires |
| Repository | Source distante ou locale suivie |
| ImportJob | Déroulement d'une importation et son rapport |
| Adapter | Adaptateur ayant produit une détection ou un plan |
| Plugin | Extension installée, état et capacités accordées |
| Operation | Action d'un plan, avec statut |
| Snapshot | Sauvegarde liée à une transaction |
| CompatibilityReport | Écart profil / machine |
| Dependency | Dépendance identifiée et instruction |
| Keybinding | Raccourci normalisé et classe de conflit |

Les six axes de statut de `COMP-02` ne sont pas une seule colonne « état ».

## 2. Relations

```mermaid
flowchart LR
  profile[Profile]
  pc[ProfileComponent]
  component[Component]
  install[Installation]
  config[Configuration]
  context[Context]
  theme[Theme]
  override[ThemeOverride]
  operation[Operation]
  snapshot[Snapshot]
  repo[Repository]
  job[ImportJob]
  plugin[Plugin]
  adapter[Adapter]
  key[Keybinding]

  profile --> pc
  pc --> component
  component --> install
  install --> config
  context --> profile
  context --> theme
  override --> theme
  operation --> snapshot
  repo --> job
  job --> profile
  plugin --> adapter
  adapter --> component
  adapter --> key
```

Règles de relation déjà fixées par le cahier des charges :

- un profil MVP pointe vers zéro ou un parent de type Profile ;
- un contexte pointe vers un profil, il n'en embarque pas une copie ;
- une opération de transaction référence le snapshot qui la protège, lorsqu'elle est réversible ;
- un plugin fournit des adaptateurs. Un adaptateur natif existe sans plugin ;
- une importation réussie crée ou met à jour un profil. Elle ne crée pas une transaction.

## 3. Trois états à ne pas fusionner

| État | Support recommandé |
| --- | --- |
| Définition de profil | Fichiers du profil, versionnés, exportables |
| Historique et détection | Base locale |
| Environnement actif | Fichiers natifs de l'utilisateur |

Le pull met à jour la définition. L'application met à jour l'environnement actif et ajoute opérations et snapshots. Afficher « à jour » n'est vrai que si ces deux écarts — distant contre local, local contre actif — ont été regardés, `EXP-06`.

## 4. Emplacements

L'identifiant `linux-customizer` est provisoire. La forme XDG, elle, est la recommandation à conserver quel que soit le nom.

```text
~/.config/linux-customizer/
  settings.toml
  profiles/
    developer/
      manifest.toml
      configs/
  plugins/
  adapters/

~/.local/share/linux-customizer/
  repositories/
  assets/
  cache/

~/.local/state/linux-customizer/
  registry.sqlite
  logs/
  operations/
  snapshots/
```

`profiles/` contient les définitions gérées par le produit. `snapshots/` contient les copies de protection. Ni l'un ni l'autre ne remplace `~/.zshrc` tant que le plan n'a pas été appliqué.

Un déplacement de ces dossiers est un réglage. Les chemins natifs ciblés par un profil restent des champs du manifeste, pas une convention unique.

## 5. Manifeste de profil

Exemple illustratif, pas un schéma figé :

```toml
[profile]
id = "developer"
name = "Developer Environment"
version = "1.0.0"
description = "Development focused Linux environment"
schema_version = "1"

[profile.metadata]
author = "Local User"
category = "development"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[components.zsh]
enabled = true
adapter = "shell.zsh"

[components.zsh.configuration]
source = "configs/zsh/.zshrc"
target = "~/.zshrc"
strategy = "symlink"
```

Le schéma définitif devra exprimer, au minimum :

| Sujet | Exigence |
| --- | --- |
| Version de schéma | `schema_version`. Une version inconnue déclenche `ERR` : refus ou migration existante |
| Identifiants | Stables, uniques dans un profil, compatibles avec le document 07 |
| Chemins | Relatifs à l'intérieur du paquet. Cible native explicitée. Pas de `..` qui sort du paquet |
| Stratégie | `PROF-09` : remplacement, fusion, lien, ou valeur que l'adaptateur comprend |
| Parent | Un identifiant, ou aucun |
| Désactivation | Champ explicite, pour respecter `PROF-05` |
| Dépendances | Requise, facultative, technique, avec contrainte de version optionnelle |
| Compatibilité | Plateformes et architectures |
| Overrides | Token, composant, valeur |
| Provenance | Source, révision, date d'import |
| Secrets | Marqueurs qui forcent `EXP-02` |

Les mêmes contraintes s'appliquent au manifeste de thème, de preset, de contexte et de plugin. Un plugin déclare des capacités. Il ne déclare pas des droits, document 07.

## 6. Paquet exporté

Structure illustrative :

```text
developer.lcp
├── manifest.toml
├── metadata.toml
├── configs/
├── assets/
├── previews/
└── checksums/
```

Les sommes couvrent chaque fichier retenu. L'import recalcule et compare. Un écart arrête l'enregistrement du profil. Le nom d'extension reste provisoire.

## 7. Versions et migrations

À spécifier avant la première publication, pas encore décidé :

- règle de version du profil face à la version du schéma ;
- migrations écrites par le produit, jamais un script venu du paquet ;
- conservation de l'ancienne définition dans l'historique des profils avant migration ;
- refus propre si aucune migration ne connaît la version lue.

## 8. Rétention

La politique de conservation des snapshots, la compression et la déduplication par hash sont des optimisations ouvertes, `APP-10`. Le modèle doit déjà permettre de retrouver, pour une opération réversible, le snapshot qui la justifie. Supprimer ce snapshot retire le droit d'annoncer la restauration.
