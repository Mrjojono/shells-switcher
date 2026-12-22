# 11 — Manifestes et métadonnées

| | |
| --- | --- |
| Statut | Validé. Décisions 21 et 22 du document 01 |
| S'appuie sur | [03](03-cahier-des-charges-fonctionnel.md), [08](08-modele-donnees-manifestes.md), [09](09-securite-regles-metier.md) |
| Schéma visé | Manifeste `1`, base locale `1` |

Ce document est le schéma 1 retenu pour le moteur. La décision 21 fixe les manifestes TOML. La décision 22 fixe l'index SQLite. Les définitions exportables restent des fichiers.

## 1. Deux supports, deux rôles

| Donnée | Support | Pourquoi |
| --- | --- | --- |
| Définition exportable : profil, thème, preset, contexte, plugin | Fichiers TOML et fichiers de configuration | L'utilisateur les lit, Git les versionne, le paquet les emporte |
| Détection, historiques, index, verrou d'application | Un fichier SQLite dans l'état XDG | Ce sont des faits locaux, pas un profil à partager |
| Environnement actif | Fichiers natifs | Inchangé tant qu'un plan n'est pas appliqué |

La base ne contient pas le texte des dotfiles. L'index d'un profil pointe vers son `manifest.toml` et vers l'empreinte de ce fichier. Reconstruire les dotfiles à partir de la seule base est impossible, et le produit doit pouvoir le dire.

JSON reste la proposition pour les sorties de script, `SUR-03`. Il ne remplace pas les manifestes. YAML n'est pas retenu pour les manifestes : l'indentation et la coercition de types (`no` lu comme faux) rendent un profil dangereux à éditer à la main. TOML garde les commentaires et des types explicites. L'imbrication profonde y devient pénible : le schéma 1 utilise des tableaux de tables, pas des arbres sans fin.

## 2. Règles communes à tous les manifestes

Chaque fichier commence par :

```toml
schema_version = 1
```

| Règle | Effet |
| --- | --- |
| `schema_version` absent ou différent de `1` | Refus. Aucune migration n'existe encore |
| Clé inconnue | Refus. Une faute de frappe ne doit pas être ignorée |
| Tableau là où une table est attendue, ou l'inverse | Refus, avec le chemin de la clé |
| Identifiant | `^[a-z0-9][a-z0-9._-]{0,63}$` |
| Chemin interne (`source`, assets) | Relatif, séparateur `/`, sans `..`, sans lien qui sort du dossier du manifeste |
| Chemin natif (`target`) | `~/...` ou absolu. Après résolution des liens, il reste dans le périmètre utilisateur du document 04 |
| Date | RFC 3339, UTC, suffixe `Z` |
| Empreinte | SHA-256, 64 hexadécimales minuscules |
| Texte | UTF-8 sans BOM |

Le moteur est le seul auteur des migrations. Un manifeste ne contient pas de script de migration.

## 3. Profil

Fichier : `profiles/<id>/manifest.toml`. `<id>` est égal à `profile.id`.

```toml
schema_version = 1

[profile]
id = "developer"
name = "Developer"
version = "1.0.0"
description = "Environnement de développement."

[profile.parent]
id = "base"

[profile.metadata]
authors = ["Local User"]
categories = ["development"]
license = ""

[profile.provenance]
kind = "local"
url = ""
revision = ""
imported_at = ""

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
distros = []

[[components]]
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "configs/zsh/.zshrc"
target = "~/.zshrc"
strategy = "symlink"

[[components.dependencies]]
id = "starship"
kind = "required"
version = ">=1.0.0"

[[machine_overrides]]
match_os = "omarchy"
component = "terminal.default"
target = "~/.config/kitty/kitty.conf"

[[overrides]]
token = "colors.primary"
component = "terminal.kitty"
scope = "user"
value = "#cba6f7"

[[secrets]]
path = "configs/private/token"
reason = "marqué par l'utilisateur"
```

En TOML, `[components.configuration]` et `[[components.dependencies]]` se rattachent au dernier élément de `[[components]]`. Un second composant ouvre un nouveau `[[components]]`.

### Champs

| Champ | Présence | Règle |
| --- | --- | --- |
| `profile.id`, `name`, `version` | Requis | `version` suit SemVer. Elle versionne le contenu, pas le schéma |
| `profile.description` | Optionnel | Chaîne |
| `profile.parent` | Optionnel | Absent : pas de parent. Présent : un seul `id`, `PROF-02` |
| `profile.parent.id` égal à `profile.id` | Interdit | Cycle direct. Les cycles plus longs sont refusés à la résolution, `PROF-03` |
| `metadata` | Optionnel | Listes de chaînes. Vide autorisé |
| `provenance.kind` | Requis si le bloc existe | `local`, `git`, `archive`, `url`, `package` |
| `compatibility.platforms` | Requis | Le MVP n'accepte que `linux` |
| `components` | Requis, éventuellement vide | Identifiants uniques dans le fichier |
| `presence` | Requis | `enabled`, `disabled`, `inherit` |
| `configuration` | Requis si `presence = "enabled"` et que le composant porte des fichiers | `strategy` : `replace`, `merge`, `symlink`, `copy` |
| `dependencies` | Optionnel | `kind` : `required`, `optional`, `technical`, `DEP-01` |
| `machine_overrides` | Optionnel | Préparation `EXP-08`. Le MVP ne contacte aucune autre machine |
| `overrides` | Optionnel | `scope` : `user` ou `component`, `THM-02` |
| `secrets` | Optionnel | Force l'exclusion à l'export, `EXP-02` |

`presence = "disabled"` est la désactivation explicite, `PROF-06`. Un composant absent de la liste n'est pas une désactivation, `PROF-05`. `inherit` ne retire ni ne remplace le parent.

`strategy = "merge"` n'est acceptée que si l'adaptateur déclare savoir fusionner. Sinon le chargement du profil réussit, et l'application demande un choix, `PROF-09`. Elle ne fusionne pas toute seule.

Un `machine_overrides` dont `match_os` égale l'identifiant OS détecté s'ajoute à la résolution locale, comme un override de chemin. Il ne synchronise rien.

### Dossier du profil

```text
profiles/developer/
├── manifest.toml
├── configs/
│   └── zsh/.zshrc
└── assets/
```

Tout fichier hors `manifest.toml`, `configs/` et `assets/` est signalé à l'import et n'est pas appliqué.

## 4. Thème, preset, contexte, plugin

Mêmes règles communes.

### Thème — `themes/<id>/manifest.toml`

```toml
schema_version = 1

[theme]
id = "catppuccin-mocha"
name = "Catppuccin Mocha"
version = "1.0.0"

[tokens.colors]
background = "#1e1e2e"
text = "#cdd6f4"
primary = "#cba6f7"

[tokens.typography]
font_family = "JetBrainsMono Nerd Font"
```

Les groupes sous `tokens` sont `colors`, `typography`, `spacing`. Une autre groupe est une clé inconnue, donc un refus en schéma 1. Un token non représentable par un composant reste un signal de l'adaptateur, `THM-04`, pas une erreur de manifeste.

### Preset — `presets/<id>/manifest.toml`

```toml
schema_version = 1

[preset]
id = "starship-developer"
name = "Starship Developer"
component = "prompt.starship"
version = "1.0.0"

[preset.files]
source = "starship.toml"
target = "~/.config/starship.toml"
strategy = "replace"
```

Le fichier source vit à côté du manifeste. Appliquer un preset copie ces champs dans le composant du profil, puis l'utilisateur peut les modifier, `STU-06`.

### Contexte — `contexts/<id>.toml`

```toml
schema_version = 1

[context]
id = "work"
name = "Work"
profile = "developer"
theme = "catppuccin-latte"
```

`profile` référence un profil existant, `CTX-01`. Le fichier ne contient pas une copie du profil, `CTX-02`.

### Plugin — `plugins/<id>/manifest.toml`

```toml
schema_version = 1

[plugin]
id = "example.shells"
name = "Example"
version = "0.1.0"
api = "1"

[plugin.artifact]
path = "plugin.wasm"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[[plugin.adapters]]
id = "shell.example"

[[plugin.capabilities]]
name = "read-selected-file"
```

`capabilities` est une déclaration. Elle n'accorde rien, document 07. `api` différent de `"1"` est refusé.

## 5. Paquet exporté

Extension provisoire `.lcp`. C'est une archive dont les membres sont des chemins relatifs sûrs, document 09.

```text
manifest.toml
metadata.toml
configs/...
assets/...
previews/...
checksums/sha256sums
```

`manifest.toml` est le profil. `metadata.toml` reprend `provenance` plus :

```toml
schema_version = 1

[export]
created_at = "2026-12-17T16:00:00Z"
product_schema = 1
```

`checksums/sha256sums` suit le format `sha256sum` : 64 hex, deux espaces, chemin relatif. L'import recalcule chaque fichier listé, refuse un écart, et refuse un fichier présent non listé. Les membres `secrets` sont absents du paquet, sauf consentement enregistré dans `metadata.toml` sous `[[included_secrets]]` avec `path` et `accepted_at`.

## 6. Réglages de l'application

`~/.config/linux-customizer/settings.toml` :

```toml
schema_version = 1

[paths]
config_home = ""
data_home = ""
state_home = ""
```

Une chaîne vide veut dire « défaut XDG ». Un chemin personnalisé est absolu et doit rester inscriptible par l'utilisateur. L'identifiant de dossier `linux-customizer` suit le nom provisoire du document 01.

Emplacements par défaut, repris du document 08 :

```text
$XDG_CONFIG_HOME/linux-customizer/     manifestes, réglages
$XDG_DATA_HOME/linux-customizer/       dépôts importés, assets, cache utile
$XDG_STATE_HOME/linux-customizer/      registry.sqlite, logs, snapshots
```

Si la variable XDG est absente : `~/.config`, `~/.local/share`, `~/.local/state`.

Les snapshots sont des fichiers sous `state/snapshots/<transaction-id>/`. La base ne stocke que leur index. Copier la base sans ce dossier ne restaure pas les fichiers utilisateur.

## 7. Base locale

Fichier : `$XDG_STATE_HOME/linux-customizer/registry.sqlite`.

Proposition d'ouverture, à coder telles quelles si SQLite est retenu :

| Réglage | Valeur | Motif |
| --- | --- | --- |
| `journal_mode` | `WAL` | Un lecteur (prévisualisation, index) peut rester ouvert pendant une écriture courte. WAL ne rend pas les écritures parallèles sûres |
| `busy_timeout` | 5000 ms | Une attente bornée, puis une erreur visible, pas une réussite |
| `foreign_keys` | `ON` | Les liens du document 08 sont de vraies contraintes |
| `synchronous` | `FULL` | Un historique de transactions perdu est pire qu'une écriture un peu plus lente |
| Écrivains | Un seul à la fois | Le verrou applicatif de `APP` complète SQLite. Deux commandes n'appliquent pas les mêmes fichiers ensemble |

`PRAGMA user_version` porte la version de la base. Le schéma 1 l'initialise à `1`. `PRAGMA application_id` est réservé à une constante du produit, fixée dans le code, pour refuser d'ouvrir un fichier SQLite quelconque.

Une sauvegarde de la base passe par l'API de backup SQLite, ou par `VACUUM INTO`. Copier `registry.sqlite` seul pendant que `-wal` existe n'est pas une sauvegarde valide. Un dump SQL qui oublie `user_version` produit une base que le moteur doit refuser : des tables présentes et `user_version = 0` sont un fichier étranger, pas une base du produit.

### Tables du schéma 1

La phase 1 crée ces tables. Les suivantes attendent leur phase, plutôt que de rester vides et de laisser croire que la fonction existe.

```sql
CREATE TABLE environment (
  id INTEGER PRIMARY KEY CHECK (id = 1),
  os_id TEXT NOT NULL,
  os_version TEXT NOT NULL DEFAULT '',
  arch TEXT NOT NULL,
  detected_at TEXT NOT NULL
);

CREATE TABLE package_manager (
  name TEXT PRIMARY KEY,
  available INTEGER NOT NULL CHECK (available IN (0, 1))
);

CREATE TABLE component (
  id TEXT PRIMARY KEY,
  origin TEXT NOT NULL CHECK (origin IN ('builtin', 'plugin')),
  plugin_id TEXT
);

CREATE TABLE installation (
  component_id TEXT PRIMARY KEY REFERENCES component(id),
  install_state TEXT NOT NULL CHECK (install_state IN ('installed', 'missing', 'unknown')),
  detect_state TEXT NOT NULL CHECK (detect_state IN ('detected', 'not_detected', 'unverified')),
  version TEXT NOT NULL DEFAULT '',
  executable TEXT NOT NULL DEFAULT '',
  checked_at TEXT NOT NULL
);

CREATE TABLE observed_file (
  id INTEGER PRIMARY KEY,
  component_id TEXT NOT NULL REFERENCES component(id),
  path TEXT NOT NULL,
  content_sha256 TEXT,
  config_state TEXT NOT NULL CHECK (config_state IN ('configured', 'unconfigured', 'invalid')),
  UNIQUE (component_id, path)
);

CREATE TABLE profile_index (
  id TEXT PRIMARY KEY,
  manifest_path TEXT NOT NULL,
  content_sha256 TEXT NOT NULL,
  parent_id TEXT,
  schema_version INTEGER NOT NULL,
  loaded_at TEXT NOT NULL
);

CREATE TABLE compatibility_report (
  id INTEGER PRIMARY KEY,
  profile_id TEXT NOT NULL REFERENCES profile_index(id),
  status TEXT NOT NULL CHECK (status IN ('compatible', 'warning', 'unsupported')),
  summary TEXT NOT NULL,
  created_at TEXT NOT NULL
);

CREATE TABLE dependency (
  id INTEGER PRIMARY KEY,
  profile_id TEXT NOT NULL REFERENCES profile_index(id),
  name TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('required', 'optional', 'technical')),
  version_constraint TEXT NOT NULL DEFAULT '',
  resolution TEXT NOT NULL CHECK (resolution IN ('present', 'missing', 'unknown'))
);
```

Les six axes de `COMP-02` restent des colonnes distinctes. `install_state`, `detect_state` et `config_state` ne se déduisent pas l'un de l'autre. L'axe « lien au profil » vit dans le manifeste (`presence`), pas dans `installation`. L'axe compatibilité vit dans `compatibility_report`.

Tables différées :

| Table | Phase |
| --- | --- |
| `operation`, `snapshot` | 3, ajoutées par la migration de `user_version` 1 vers 2. La sauvegarde est une copie complète du fichier, pas un différentiel |
| `import_job`, `repository` | 4 |
| `keybinding`, `plugin`, `plugin_grant` | 7, ajoutées par la migration de `user_version` 2 vers 3. `plugin_grant` reste vide tant qu'une capacité n'est pas accordée par l'hôte |

Le manifeste de plugin est déjà un fichier en phase 7. La base n'enregistre alors que l'identifiant, l'empreinte et les capacités **accordées**, séparées des capacités déclarées.

## 8. Chargement

1. Lire le fichier entier en UTF-8.
2. Refuser un `schema_version` inattendu ou une clé inconnue.
3. Vérifier identifiants, présences, stratégies et chemins internes sans ouvrir de cible hors du dossier.
4. Calculer le SHA-256 du fichier.
5. Mettre à jour `profile_index` dans une transaction SQLite.
6. Ne pas toucher aux fichiers natifs.

Un échec à l'étape 2 ou 3 laisse l'index précédent en place. Le profil n'apparaît pas comme chargé.

## 9. Après validation

Les décisions 21 et 22 couvrent la syntaxe TOML, l'index SQLite, le refus des clés inconnues et les `machine_overrides` locaux. L'extension `.lcp` reste un nom provisoire. La stratégie de snapshot au-delà de « fichiers sous `state/snapshots` + index » reste ouverte, `APP-10`.
