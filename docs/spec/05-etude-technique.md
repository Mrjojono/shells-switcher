# 05 — Étude technique et choix technologiques

| | |
| --- | --- |
| Statut | Propositions, avec critères pour les trancher |
| S'appuie sur | [01](01-vision-objectifs-positionnement.md) section 11, [04](04-analyse-linux-omarchy.md) |
| Déjà décidé | Adaptateurs Rust et plugins WASM isolés, décision 7 |

Ce document ne transforme pas une proposition en décision. Un choix ne devient acquis que lorsqu'il entre dans le registre du document 01.

## 1. Ce qui est déjà fixé

La décision 7 impose deux familles d'extensions : des adaptateurs écrits en Rust dans le produit, et des plugins WASM isolés. Le moteur qui les appelle doit donc pouvoir héberger du Rust et un runtime WASM. Le langage du moteur n'est pas écrit comme une décision séparée. Rust est la proposition cohérente avec cette décision, et le reste de ce document part de là.

Est également acquis, au niveau du comportement et non de l'outil : intégrité vérifiable, pas d'exécution automatique, capabilities explicites, fonctionnement local sans compte.

## 2. Grille des propositions

| Couche | Proposition | Statut | À vérifier avant de figer |
| --- | --- | --- | --- |
| Moteur | Rust | Proposition cohérente avec la décision 7 | Que l'équipe livre le moteur, la CLI et les adaptateurs natifs dans ce langage |
| CLI | Rust et Clap | Proposition | Parité avec `SUR-02` à `SUR-04`, sorties humaines et JSON |
| Interface graphique | GPUI | À vérifier | Maturité, accessibilité, empaquetage Linux, maintenance |
| Manifestes | TOML via Serde | Proposition | Schémas versionnés, messages d'erreur exploitables |
| Métadonnées | SQLite | Proposition | Les dotfiles restent des fichiers. SQLite ne devient pas leur stockage |
| Plugins | WASM, capacités contrôlées par l'hôte | Architecture décidée, runtime ouvert | WASI ou équivalent, limite CPU et mémoire, surface réelle des capacités |
| IPC | Sockets Unix versionnés | Proposition | Un schéma d'API versionné. Pas de daemon obligatoire au départ |
| Import Git | Git en ligne de commande | Proposition | Comportement sans Git installé, dépôts privés, annulation |
| Surface Omarchy | Quickshell / QML | Proposition | Client mince, aucune règle métier dupliquée |
| Intégrité | SHA-256 | Proposition | Vérification des paquets, détection de changement, déduplication éventuelle |
| Validation | Schémas et parseurs dédiés | Exigence de comportement | Un parseur par format réellement pris en charge, pas un parseur universel |

## 3. Moteur et CLI

Le moteur porte les règles des documents 03 et 09. La CLI est un binaire qui appelle ce moteur en processus, sans passer par le réseau.

Critères pour accepter la proposition Rust + Clap :

- les commandes d'inspection n'ouvrent aucun droit d'écriture ;
- `plan`, `apply` et `rollback` passent par le même plan que l'interface graphique ;
- une sortie JSON stable est versionnée à part du texte humain ;
- le binaire fonctionne sur Arch et sur une distribution apt, document 04.

Un daemon local n'est pas requis pour ces critères. Il devient justifiable lorsque plusieurs surfaces doivent partager une opération en cours, un verrou de transaction ou un cache de détection. Jusque-là, chaque commande charge le moteur, fait son travail et s'arrête.

## 4. Interface graphique

GPUI est la proposition de l'étude. Elle reste conditionnelle.

Critères minimaux avant de la traiter comme le choix du MVP :

- rendu correct sur Wayland, session d'Omarchy comprise ;
- possibilité de construire les parcours de `SUR-05` sans y déplacer la logique de profils ;
- empaquetage réaliste à côté du binaire Rust ;
- maintenance du projet GPUI compatible avec la durée de vie du produit.

Si ces critères échouent, l'interface graphique change de technologie. Les exigences `SUR` ne changent pas. Le document 06 interdit déjà au domaine métier de dépendre de GPUI, pour que ce remplacement reste local.

## 5. WASM

La décision 7 fixe l'isolation, pas le runtime.

Le runtime retenu devra permettre :

- aucun accès libre au disque, au réseau ou aux processus ;
- des capacités accordées par appel, et non par la seule présence d'une ligne dans un manifeste ;
- une limite de mémoire et de temps ;
- un résultat typé que l'hôte revalide avant de produire un plan ;
- un échec de plugin qui n'interrompt pas la détection des adaptateurs natifs.

WASI est un candidat, pas un choix. La version précise se tranche au début de la phase plugins, document 10, avec un prototype d'un plugin sans droit d'écriture.

## 6. Données

Deux propositions vont ensemble.

TOML pour les manifestes que l'utilisateur peut lire et versionner dans Git. Serde pour les lire en Rust. Le schéma est versionné, document 08. Un TOML illisible produit une erreur de `ERR`, pas un profil partiel.

SQLite pour le registre local, les historiques et les rapports. Les fichiers de configuration gérés restent sur le disque, à leur chemin natif ou dans le dossier du profil. Une sauvegarde du seul fichier SQLite ne reconstitue pas les dotfiles. Une sauvegarde des seuls dotfiles ne reconstitue pas l'historique. Le produit doit pouvoir le dire.

SHA-256 est suffisant pour l'intégrité des paquets et la détection de changement dans le MVP. Il ne chiffre rien. Le chiffrement au repos n'est pas une exigence du MVP.

## 7. Git, réseau et IPC

L'import Git proposé appelle l'exécutable `git` déjà installé. S'il manque, l'import de dépôt échoue avec une instruction, dans le même esprit que `DEP-03` : le produit ne l'installe pas. Les dossiers locaux, les ZIP et les paquets restent disponibles.

Le réseau n'est utilisé que pour une source demandée par l'utilisateur. Il n'y a pas d'appel périodique vers un catalogue dans le MVP.

La décision 23 fige l'API locale : JSON version 1, sur l'entrée standard ou un socket Unix. Une version inconnue est refusée. Aucun daemon n'est exigé. La CLI du même binaire peut encore appeler le moteur en bibliothèque. L'interface graphique et Omarchy passent par cette API.

## 8. Ordre de validation

| Moment | Choix à trancher | Peut attendre |
| --- | --- | --- |
| Avant le premier code du moteur | Langage du moteur, format des manifestes, emplacement des métadonnées | GPUI, runtime WASM, daemon |
| Avant la première écriture réelle | Intégrité, modèle de snapshot | Compression, déduplication |
| Avant l'intégration Omarchy | Forme de l'API locale | Technologie exacte du widget |
| Avant les plugins externes | Runtime WASM et capacités | SDK public |

Jusqu'à ces validations, les documents 06 à 08 décrivent l'architecture cible **sous réserve** des propositions de cette grille.
