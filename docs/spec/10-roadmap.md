# 10 — Roadmap et stratégie de développement

| | |
| --- | --- |
| Statut | Ordre recommandé |
| S'appuie sur | Documents 01 à 09 |
| Rappel | Les propositions du document 05 se tranchent au début de la phase qui en a besoin |

Le produit se construit par fondations. Une interface graphique complète avant le moteur transactionnel n'est pas le chemin recommandé.

## 1. Phases

### Phase 0 — Spécification

Documents 01 à 10. Il reste à trancher, avant le code concerné, les lignes ouvertes du document 01 : stratégie de snapshot, format des manifestes, base locale, et plus tard GPUI, IPC et runtime WASM.

Livrable : ce dossier `docs/spec/`, plus les décisions manquantes au moment où une phase en dépend.

### Phase 1 — Moteur

Dépôt Rust recommandé, domaine, registre, détection, profils, résolveur. Aucune écriture sur les fichiers actifs. Les exigences `COMP` et `PROF-01` à `PROF-08` sont démontrables par la CLI d'inspection.

### Phase 2 — Configurations

Adaptateurs recommandés en premier : Bash, Zsh, Fish, Starship, Kitty, document 04. Lecture, validation, diff. Les autres familles sont détectées sans être appliquées.

### Phase 3 — Transactions

Planneur, snapshots, application, retour arrière, historiques. `APP` et les essais du document 09 deviennent bloquants. La stratégie de stockage des snapshots est tranchée au début de cette phase.

### Phase 4 — Import et export

Dossier local, ZIP, Git, rapport, revue, paquet et dépôt Git. `IMP` et `EXP-01` à `EXP-03`.

### Phase 5 — Personnalisation

Studio, presets, thèmes, overrides, prévisualisation selon les capacités réelles. `STU` et `THM`.

### Phase 6 — Surfaces

CLI complète au sens de `SUR-04`, API locale versionnée, interface graphique, intégration Omarchy mince. La technologie graphique est tranchée ici, pas avant.

### Phase 7 — Compléments

Contextes manuels, raccourcis, pull, preuve d'isolation WASM, rapports de compatibilité déjà esquissés dès la phase 1 et complétés ici.

### Phase 8 — Publication

Essais de sécurité, essais sur Omarchy et sur une distribution non Omarchy, documentation d'usage, paquetage, première version. Le paquetage par distribution et le canal de mise à jour de l'application elle-même sont encore à étudier. Ils font partie de cette phase, pas du moteur.

### Phase 9 — Écosystème

Push, catalogue, héritage multiple, SDK de plugins, synchronisation multi-machines, assistance intelligente. Chaque ligne reste hors MVP, documents 01 et 03.

## 2. Carte vers les exigences

| Phase | Exigences principalement couvertes |
| --- | --- |
| 1 | `COMP`, `PROF-01` à `PROF-08` |
| 2 | `PROF-09`, `PROF-10`, lecture des premiers adaptateurs |
| 3 | `APP`, `ERR-01` |
| 4 | `IMP`, `EXP-01` à `EXP-03` |
| 5 | `STU`, `THM` |
| 6 | `SUR` |
| 7 | `CTX`, `KEY`, `EXP-04` à `EXP-06`, `DEP` |
| 8 | Essais du document 09, critères du document 01 |
| 9 | Lignes marquées ultérieures |

`DEP` commence dès la phase 1 pour la détection simple, et se termine en phase 7 pour les instructions par gestionnaire. Il n'y a pas de phase d'installation automatique.

## 3. Critères de MVP

Reprise du document 01. La version est utilisable lorsqu'une personne peut :

1. installer l'application sans Omarchy ;
2. découvrir ses composants ;
3. créer un profil ;
4. importer un dépôt ;
5. distinguer fichiers reconnus et inconnus ;
6. corriger l'importation ;
7. prévisualiser ;
8. activer après validation ;
9. restaurer ;
10. exporter ;
11. piloter depuis la CLI et l'interface graphique ;
12. retrouver ces actions dans Omarchy sans second moteur.

`ERR-01` s'ajoute à cette liste : un échec n'est jamais montré comme une activation réussie.

## 4. Essais

| Niveau | Cible |
| --- | --- |
| Unitaire | Résolveur, parseur de manifeste, registre, dépendances, compatibilité, thèmes, raccourcis, planneur, snapshots |
| Intégration | Adaptateur et registre, import et profil, studio et transaction, snapshot et restauration, surface et moteur, plugin et capacités |
| Sécurité | Liste du document 09 |
| Environnements | Omarchy en priorité très haute, Arch et Ubuntu en priorité haute, Fedora et Debian ensuite, NixOS plus tard |

Les essais d'environnement prouvent le parcours sur cette distribution. Ils ne promettent pas un adaptateur pour chaque logiciel qui y est installé.

## 5. Qualité attendue à chaque phase

Une phase est franchie lorsque :

- les exigences de sa ligne sont couvertes par des essais automatisés là où le comportement est déterministe ;
- les refus du document 09 qui la concernent sont testés ;
- aucune surface nouvelle n'a réimplémenté le résolveur ou la transaction ;
- les propositions encore ouvertes dont la phase a besoin sont devenues des décisions écrites, ou la phase attend.

## 6. Après cette spécification

Le schéma 1 est validé (décisions 21 et 22) et la décision 23 fige l'API JSON version 1. `core/` couvre les phases 1 à 8 : détection, profils, adaptateurs, transactions avec contrôle entre plan et application, import/export, studio/thèmes/presets, surfaces (CLI, API locale, interface locale, client Omarchy mince), contextes manuels, raccourcis, pull, et essais de sécurité du document 09 (`core/tests/security.rs`). Le guide d'usage vit dans `docs/usage.md` et l'installation utilisateur locale dans `packaging/install-user.sh`. Restent ouverts : GPUI, runtime WASM, paquetage par distribution et canal de mise à jour.

## 7. Suivi des documents

| Question | Document |
| --- | --- |
| Pourquoi ce produit | 01 |
| Quoi est dedans | 02 |
| Quel comportement | 03 |
| Quelles machines | 04 |
| Quelles technologies, et lesquelles restent ouvertes | 05 |
| Quels modules et quels flux | 06 |
| Quel contrat de plugin | 07 |
| Quelles données | 08 |
| Quelles interdictions | 09 |
| Dans quel ordre | 10 |
| Quel schéma de fichier et quelle base | 11, en attente de validation |
