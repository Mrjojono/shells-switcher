# 06 — Architecture logicielle détaillée

| | |
| --- | --- |
| Statut | Architecture cible recommandée |
| S'appuie sur | [02](02-etude-fonctionnelle-perimetre.md), [03](03-cahier-des-charges-fonctionnel.md), [05](05-etude-technique.md) |
| Réserve | Les technologies non décidées restent celles du document 05 |

Ce document décrit les responsabilités et les flux. Il ne crée pas de nouvelle règle métier.

## 1. Règle de dépendance

Le domaine métier ne référence ni GPUI, ni Quickshell, ni un gestionnaire de paquets particulier.

```mermaid
flowchart TB
  subgraph surfaces [Surfaces]
    cli[CLI]
    gui[Interface graphique]
    oma[Intégration Omarchy]
  end
  subgraph core [Moteur]
    api[API versionnée]
    domain[Domaine]
    engines[Moteurs]
  end
  cli --> domain
  gui --> api
  oma --> api
  api --> domain
  domain --> engines
```

La CLI peut lier le moteur en bibliothèque. L'interface graphique et Omarchy passent par l'API locale lorsqu'elles sont dans un autre processus. Les deux chemins exécutent les mêmes cas d'usage.

Un daemon n'est pas un composant de départ. Le point d'entrée « une commande, un chargement, une réponse » doit rester valide. Un service local pourra envelopper la même API le jour où les verrous partagés le justifieront, document 05.

## 2. Découpage recommandé

Noms de modules recommandés, alignés sur les domaines du document 02 :

```text
core/
├── application/          cas d'usage appelés par les surfaces
├── domain/
│   ├── profiles/
│   ├── components/
│   ├── configurations/
│   ├── themes/
│   ├── contexts/
│   ├── repositories/
│   └── operations/
├── discovery/
├── registry/
├── adapters/
├── plugins/
├── import_engine/
├── export_engine/
├── dependency/
├── compatibility/
├── resolver/
├── customization/
├── keybindings/
├── synchronization/
├── snapshots/
├── transactions/
├── storage/
├── security/
└── ipc/
```

| Module | Domaine du document 02 | Ne fait pas |
| --- | --- | --- |
| `discovery`, `registry`, `adapters` | Découverte et registre | Écrire un fichier actif |
| `resolver`, `domain/profiles` | Profils | Choisir une technologie d'interface |
| `import_engine`, `export_engine`, `synchronization` | Acquisition et diffusion | Exécuter un script importé |
| `customization`, thèmes dans `domain/themes` | Personnalisation | Appliquer un plan |
| `domain/contexts`, `keybindings` | Contextes et raccourcis | Remapper sans plan |
| `dependency`, `compatibility` | Dépendances | Installer un paquet |
| `snapshots`, `transactions`, `security` | Protection et application | Court-circuiter l'approbation |
| `application`, `ipc` | Surfaces | Dupliquer une règle de fusion |

`security` est appelé par l'import et par les transactions. Il ne remplace pas leurs règles, document 09.

## 3. Flux d'importation

```mermaid
flowchart TD
  src[Source choisie] --> val[Contrôles du document 09]
  val --> acq[Copie en espace temporaire]
  acq --> scan[Détection et lecture]
  scan --> dep[Dépendances et compatibilité]
  dep --> report[Rapport]
  report --> review{Revue utilisateur}
  review -->|accepte| save[Profil local]
  review -->|corrige ou abandonne| stop[Aucun profil actif modifié]
```

L'enregistrement local écrit le profil dans les données du produit. Il ne lance pas `transactions`.

## 4. Flux de modification

```mermaid
flowchart TD
  open[Ouverture dans le studio] --> load[Chargement]
  load --> edit[Édition]
  edit --> syntax[Validation syntaxique]
  syntax --> preview[Prévisualisation disponible]
  preview --> plan[Plan]
  plan --> ok{Approbation}
  ok -->|oui| tx[Transaction]
  ok -->|non| idle[Fichiers actifs inchangés]
```

Le studio appelle `customization` puis `transactions`. Il ne possède pas de chemin d'écriture directe.

## 5. Flux transactionnel

```mermaid
flowchart TD
  proposal[Proposition d'adaptateur] --> planner[Plan]
  planner --> checks[Chemins, droits, liens, conflits]
  checks --> preview[Aperçu]
  preview --> approve[Approbation]
  approve --> snap[Snapshot]
  snap --> run[Exécution]
  run --> verify{Résultat conforme}
  verify -->|oui| commit[Conclure et journaliser]
  verify -->|non| back[Retour arrière si garanti]
  back --> journal[Journal d'échec]
```

L'adaptateur s'arrête à la proposition. `transactions` est le seul module qui enchaîne snapshot et écriture.

## 6. Flux de pull

`synchronization` produit un écart entre état distant et profil local. La résolution de conflit met à jour le profil. Si l'utilisateur demande d'appliquer ensuite, le flux rejoint la section 5 à partir du plan. Les trois états du document 02 — distant, local, actif — ne sont pas stockés dans le même enregistrement.

## 7. Thèmes

`domain/themes` résout la valeur effective, `THM-02`. Chaque adaptateur capable traduit les tokens dans son format. `customization` rassemble ces sorties en un plan. Un adaptateur qui ne sait pas représenter un token renvoie un signal, pas une valeur inventée.

## 8. Résolution de profil

`resolver` charge la définition, le parent, refuse les cycles, applique `PROF-04` et `PROF-05`, interroge `compatibility` et `dependency`, et rend un profil résolu plus un état souhaité. Les surfaces affichent cet résultat. Elles ne recalculent pas l'héritage.

## 9. Erreurs et journaux

Chaque cas d'usage de `application` renvoie un résultat explicite : réussi, refusé avant écriture, ou échoué après tentative. Le texte montré à l'utilisateur reprend la table d'erreurs du document 03. Le journal d'opérations reçoit le même statut. `ERR-01` interdit à `ipc` de traduire un échec en succès.

## 10. Évolution prévue sans casser ce découpage

| Évolution | Où elle s'ajoute |
| --- | --- |
| Héritage multiple | `resolver`, sans nouveau chemin d'écriture |
| Push | `synchronization`, après le pull |
| Installation assistée | `dependency`, toujours hors de `transactions` tant qu'elle demanderait root |
| Catalogue | nouveau module derrière `export_engine`, après le MVP |
| Assistance intelligente | productrice de plans, soumise à `transactions` |
| Daemon | implémentation d'`ipc`, même API |

Le document 07 précise la frontière entre `adapters` et `plugins`. Le document 08 précise ce que `storage` persiste.
