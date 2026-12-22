# Guide d'usage — `linux-customizer`

`linux-customizer` gère des profils de configuration utilisateur sous Linux (Bash, Zsh, Fish, Starship, Kitty, Hyprland, Waybar). Il fonctionne sans Omarchy et sans privilège `root`.

## 1. Installation locale (sans `sudo`)

Depuis la racine du dépôt :

```bash
./packaging/install-user.sh
```

Depuis les sources, le script compile le binaire Rust avec `Cargo.lock`. Depuis
l’archive Linux x86-64 d’une [release](https://github.com/Mrjojono/shells-switcher/releases),
il installe le binaire précompilé. Les deux commandes sont placées dans
`~/.local/bin/`. Vérifie la version avec `linux-customizer --version`.

Pour ajouter les bureaux Quickshell sur Omarchy 4.6, lance également `./install.sh`
depuis la racine, puis `omarchy-shells integrate` et `omarchy-shells doctor` dans
ta session Hyprland avant `linux-customizer ui`. Voir le [démarrage rapide](../README.md#démarrage-rapide).

Sur Arch Linux / Omarchy, un paquet local peut aussi être construit via `packaging/arch/PKGBUILD` :

```bash
cd packaging/arch && makepkg -si
```

## 2. Emplacements XDG

Emplacements par défaut, sauf redéfinition des variables XDG ou de `settings.toml` :

| Dossier | Contenu |
| --- | --- |
| `~/.config/linux-customizer/profiles/` | Manifestes TOML et fichiers des profils |
| `~/.config/linux-customizer/themes/` | Thèmes globaux (tokens) |
| `~/.config/linux-customizer/presets/` | Presets par composant |
| `~/.config/linux-customizer/contexts/` | Contextes manuels |
| `~/.local/state/linux-customizer/registry.sqlite` | Index local SQLite (schéma v4) |
| `~/.local/state/linux-customizer/snapshots/` | Copies complètes avant application |

## 3. Parcours principal en CLI

Toutes les commandes acceptent `--json` pour une sortie structurée.

```bash
# Découverte sans écriture active
linux-customizer status
linux-customizer component list
linux-customizer component inspect prompt.starship

# Profils
linux-customizer profile create dev --name "Dev"
linux-customizer profile list
linux-customizer profile resolve dev
preview=$(linux-customizer profile diff dev --json)
printf '%s\n' "$preview" | jq '.files'

# Après lecture, valider exactement ce plan :
linux-customizer profile apply dev --approve --plan-id "$(printf '%s' "$preview" | jq -er .plan_id)"

# Restauration d'une transaction
linux-customizer snapshot list
linux-customizer snapshot restore ID_DE_TRANSACTION
```

Le CLI accepte toujours `profile apply dev --approve` pour une application
immédiate sans aperçu préalable. Avec `--plan-id`, un changement de source,
de cible ou d’opération invalide la confirmation. Redemande alors un aperçu.

`snapshot list` distingue `profile` (fichiers actifs) de `theme` (fichiers du
profil). La restauration prépare tout le lot avant le premier remplacement.
Une copie manquante ou altérée, ou une cible modifiée depuis la transaction,
bloque la restauration. Les fichiers créés par la transaction sont retirés.
Le système de fichiers doit permettre les liens physiques pour conserver les
originaux pendant le remplacement.

## 4. Import, export et pull

Un import ou un pull ne modifie jamais les fichiers actifs (`~/.zshrc`, `~/.config/starship.toml`, etc.).

```bash
# Import d'un dossier, d'une archive .zip/.lcp ou d'un dépôt Git
linux-customizer import ./mes-dotfiles
linux-customizer import-review
linux-customizer import-accept --id mon-profil --name "Mon profil" --approve

# Export (les secrets détectés sont exclus par défaut)
linux-customizer export mon-profil --to ./export-dir
linux-customizer export mon-profil --to ./export-git --git

# Pull et push contrôlés d'un profil Git
linux-customizer pull review mon-profil
linux-customizer pull accept mon-profil --approve
linux-customizer sync push mon-profil --remote <url-ou-chemin-git> --approve
```

## 5. Studio, thèmes, presets, contextes et raccourcis

`theme apply` sauvegarde les fichiers locaux du profil qu’il va réécrire et
renvoie un `transaction_id` pour les restaurer. Les surcharges des parents
sont prises en compte dans l’ordre de résolution du profil. Les fichiers
hérités ne sont pas réécrits chez les parents. Un thème sans changement ne
crée pas de transaction.

```bash
linux-customizer theme list
linux-customizer theme apply dev mocha
linux-customizer preset list
linux-customizer preset apply dev compact
linux-customizer studio open dev prompt.starship

linux-customizer context create work --name "Work" --profile dev --theme mocha
linux-customizer context list
linux-customizer context use work

linux-customizer key list
linux-customizer dependency dev
linux-customizer catalog list --query starship
linux-customizer catalog import omarchy-pack
```

## 6. API locale, interface et client Omarchy

L'API locale suit la décision 23 (JSON version 1, sans daemon obligatoire) :

```bash
printf '%s\n' '{"api_version":1,"method":"status","params":{}}' | linux-customizer api
linux-customizer serve
linux-customizer ui
```

Depuis Omarchy, le client mince appelle la même API :

```bash
linux-customizer-omarchy status
preview=$(linux-customizer-omarchy preview dev)
printf '%s\n' "$preview" | jq '.result.files'
# Après vérification :
linux-customizer-omarchy apply dev --approve --plan-id "$(printf '%s' "$preview" | jq -er .result.plan_id)"
```

**Clients JSON à mettre à jour** : pour `profile.apply` et `theme.apply`,
les paramètres `approve: true` et `plan_id` sont obligatoires. Réutilise
`result.plan_id` de `profile.diff` ou `profile.plan` (paramètre `id`), ou de
`theme.plan` (paramètres `profile`, `theme`). Ne relance pas automatiquement
une écriture après un refus : présente le nouvel aperçu à l’utilisateur.

## 7. Limites connues du MVP

- La stratégie `merge` est prise en charge pour `prompt.starship`, `terminal.kitty` et `bar.waybar` ; les conflits bloquent l'application.
- La prévisualisation est statique (diff).
- Les plugins WASM s'exécutent dans le runtime pur Rust `wasmi` avec limite de fuel (`100 000`), limite mémoire (`1 Mio`) et aucun import système/disque/réseau ; GPUI reste ouvert.
- Les mises à jour sont manuelles. La [publication](releases.md) fournit une archive pour Linux GNU x86-64, pas de paquet `.deb` ou `.rpm`.
