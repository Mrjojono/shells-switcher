# 07 — Architecture du système de plugins

| | |
| --- | --- |
| Statut | Contrat d'adaptateur et règles d'isolation |
| S'appuie sur | Décision 7 et 12, [03](03-cahier-des-charges-fonctionnel.md), [06](06-architecture-logicielle.md) |
| Ouvert | Runtime WASM, document 05 |

## 1. Trois catégories

| Catégorie | Nature | Confiance |
| --- | --- | --- |
| Adaptateur natif | Code Rust livré avec le produit | Même niveau de revue que le moteur. Il ne reçoit pas pour autant le droit d'écrire seul |
| Plugin externe | WASM isolé, installé ensuite | Non fiable. Aucun droit par défaut |
| Intégration de plateforme | Omarchy, et plus tard d'autres surfaces | Cliente de l'API. Ce n'est pas un adaptateur de composant |

Un adaptateur connaît un logiciel. L'intégration Omarchy connaît une surface. Les mélanger obligerait le moteur à dépendre d'Omarchy, ce que la décision 2 interdit.

## 2. Contrat conceptuel

Le contrat ci-dessous est une base. Les types, les erreurs et l'asynchronisme se figent dans la spécification d'implémentation, pas dans ce document.

```rust
pub trait ComponentAdapter {
    fn id(&self) -> &str;

    fn detect(&self) -> DetectionResult;

    fn inspect(&self) -> InspectionResult;

    fn validate(&self, config: &Configuration) -> ValidationResult;

    fn merge(
        &self,
        base: &Configuration,
        override_config: &Configuration,
    ) -> MergeResult;

    fn plan(
        &self,
        desired: &Configuration,
        current: &Configuration,
    ) -> OperationPlan;
}
```

Chaque méthode peut répondre « non supporté ». Ce refus est une capacité absente, pas une erreur de l'utilisateur.

| Méthode | Obligation |
| --- | --- |
| `id` | Identifiant stable, unique dans le registre |
| `detect` | Installation et confiance de la détection. Ne pas conclure qu'une config prouve l'installation |
| `inspect` | Fichiers trouvés, validité, fait que le produit les gère ou non |
| `validate` | Syntaxe et règles que l'adaptateur connaît vraiment |
| `merge` | Uniquement si la fusion de ce format est implémentée. Sinon `PROF-09` demande un choix |
| `plan` | Opérations proposées, avec réversibilité honnête. Aucune écriture |

Capacités déclarées à côté du contrat, parce que tous les composants ne les ont pas :

- modes de studio : visuel, structuré, brut ;
- niveau de prévisualisation : statique, isolée, active ;
- traduction de tokens de thème ;
- déclaration de raccourcis ;
- dépendances requises, facultatives, techniques.

Une capacité déclarée dans un manifeste de plugin n'accorde aucun droit, décision rappelée par le document 09. L'hôte accorde une capacité pour une opération, puis vérifie le résultat.

## 3. Autorité

```mermaid
flowchart LR
  adapter[Adaptateur ou plugin] --> proposal[Proposition]
  proposal --> core[Moteur]
  core --> checks[Contrôles]
  checks --> user[Approbation]
  user --> tx[Transaction]
```

L'adaptateur détecte, inspecte, valide, fusionne lorsqu'il sait, et propose un plan. Le moteur vérifie les chemins, les droits, les conflits et l'approbation. Seule la transaction écrit.

Un plugin qui retourne un chemin hors périmètre, une commande à exécuter, ou une opération marquée réversible sans snapshot reçoit un rejet du moteur. Le rejet est journalisé. Le reste du registre continue.

## 4. Isolation des plugins WASM

Le plugin n'a pas :

- l'accès libre au système de fichiers ;
- l'accès libre au réseau ;
- le droit de lancer un processus ;
- le droit de choisir lui-même ses limites de ressources.

L'hôte peut lui fournir, sur demande explicite et pour un appel donné :

- la lecture d'un fichier déjà sélectionné par le moteur ;
- un quota de mémoire et de temps ;
- la liste des composants que ce plugin a le droit de déclarer.

Le moteur revalide toute structure renvoyée avant de l'enregistrer ou de l'inclure dans un plan. Un plugin qui dépasse son quota est arrêté. `COMP-06` s'applique : les fonctions de ce plugin deviennent manquantes, les adaptateurs natifs restent disponibles.

## 5. Cycle de vie

| Étape | Comportement |
| --- | --- |
| Installation | Copie dans les données du produit, somme de contrôle, aucune exécution hors du runtime |
| Activation | Chargement isolé, lecture des capacités annoncées, enregistrement dans le registre |
| Appel | Entrée limitée, sortie validée |
| Échec | Fonctions manquantes, pas de bascule vers un comportement deviné |
| Retrait | Le registre retire la définition. Les profils qui en dépendaient affichent le manque |

Le SDK public qui permettrait à un tiers de compiler et publier un plugin sans lire le code du moteur est ultérieur. Le MVP livre l'architecture et les adaptateurs natifs. Un plugin externe de démonstration n'est utile que pour prouver l'isolation, document 10.

## 6. Identifiants

L'identifiant recommandé suit une famille et un nom : `shell.zsh`, `terminal.kitty`, `prompt.starship`, `window-manager.hyprland`. La liste définitive des identifiants du premier cercle se fige avec les adaptateurs de la phase 2. Un identifiant publié dans un profil ne change pas sans une migration de schéma, document 08.

## 7. Ce que ce contrat ne couvre pas

L'adaptateur ne reçoit pas de méthode `apply`, `delete_user_file` ni `install_package`. Ajouter une telle méthode contredirait la décision 12. L'installation assistée, si elle arrive, vivra dans `dependency` avec ses propres gardes, pas dans le trait du composant.
