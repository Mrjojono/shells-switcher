# Guide d'usage — `linux-customizer`

`linux-customizer` gère des profils de configuration utilisateur sous Linux (Bash, Zsh, Fish, Starship, Kitty, Hyprland, Waybar). Il fonctionne sans Omarchy et sans privilège `root`.

## 1. Installation locale (sans `sudo`)

Depuis la racine du dépôt :

```bash
./packaging/install-user.sh
```

Le script compile le binaire Rust en mode release et l'installe dans `~/.local/bin/linux-customizer`. Si `surfaces/omarchy/linux-customizer-omarchy` est présent, il installe aussi ce client mince dans `~/.local/bin/`.

Sur Arch Linux / Omarchy, un paquet local peut aussi être construit via `packaging/arch/PKGBUILD` :

```bash
cd packaging/arch && makepkg -si
```

## 2. Emplacements XDG

Le moteur n'écrit jamais dans `/usr/share/omarchy/` ni hors du répertoire personnel.

| Dossier | Contenu |
| --- | --- |
| `~/.config/linux-customizer/profiles/` | Manifestes TOML et fichiers des profils |
| `~/.config/linux-customizer/themes/` | Thèmes globaux (tokens) |
| `~/.config/linux-customizer/presets/` | Presets par composant |
| `~/.config/linux-customizer/contexts/` | Contextes manuels |
| `~/.local/state/linux-customizer/registry.sqlite` | Index local SQLite (schéma v3) |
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
linux-customizer profile diff dev
linux-customizer profile plan dev

# Application : rien n'est écrit sans --approve
linux-customizer profile apply dev --approve

# Restauration d'une transaction
linux-customizer snapshot list
linux-customizer snapshot restore <transaction_id>
```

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
linux-customizer-omarchy preview dev
linux-customizer-omarchy apply dev --approve
```

## 7. Limites connues du MVP

- La stratégie `merge` est prise en charge pour les formats structurés (`prompt.starship` en TOML et `terminal.kitty` en clé-valeur) sur clés disjointes ; tout conflit de valeur ou fichier shell non structuré bloque l'application.
- La prévisualisation est statique (diff).
- Les plugins WASM s'exécutent dans le runtime pur Rust `wasmi` avec limite de fuel (`100 000`), limite mémoire (`1 Mio`) et aucun import système/disque/réseau ; GPUI reste ouvert.
- Le paquetage par distribution (PKGBUILD, `.deb`, `.rpm`) et le canal de mise à jour restent à étudier.
