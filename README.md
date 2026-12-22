# Shells Switcher

[![CI](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml)
[Versions](https://github.com/Mrjojono/shells-switcher/releases) ·
[Guide des profils](docs/usage.md) · [Publier une version](docs/releases.md)

Change de bureau Quickshell sur **Omarchy** et gère tes configurations Linux
depuis une interface locale ou le terminal. Le projet est en phase de test.

- **Bureau** : `omarchy-shells` bascule la barre, le lanceur, les notifications
  et les raccourcis Hyprland. `ii` désigne le bureau natif d’Omarchy 4.6.1.
- **Profil** : `linux-customizer` gère les fichiers de Bash, Zsh, Fish, Starship,
  Kitty, Hyprland et Waybar. Appliquer un profil ne lance pas un autre bureau.

L’installation n’active aucun bureau. Le registre fournit les adaptateurs
Omarchy et Caelestia, pas les sources ni les dépendances de Caelestia.

## Démarrage rapide

Pour la bascule : Omarchy avec Hyprland, Quickshell (`quickshell` et `qs`),
Bash, `jq`, Git, `pacman`, GNU coreutils et util-linux. Python 3 ajoute
l’entrée du menu. Le moteur de profils peut fonctionner seul, sans Omarchy.
Les commandes suivantes s’exécutent **sans `sudo`**.

### Depuis une release Linux x86-64

Télécharge le `.tar.gz` **et** le `.tar.gz.sha256` de la même
[release](https://github.com/Mrjojono/shells-switcher/releases).
Choisis l’archive `shells-switcher-v…-linux-x86_64`, pas « Source code ».
Si aucune version n’a encore été publiée, utilise les sources ci-dessous.

```bash
# Depuis le dossier des téléchargements, adapte la version.
archive=shells-switcher-v0.1.0-rc.1-linux-x86_64.tar.gz
sha256sum --check "$archive.sha256" && tar -xzf "$archive"
cd "${archive%.tar.gz}"
./install.sh --dry-run
./install.sh
sh packaging/install-user.sh
```

Le binaire précompilé cible Linux GNU x86-64 (construction sur Ubuntu 24.04).
Pas besoin de Rust. En cas d’incompatibilité avec la glibc locale, compile
depuis les sources.

### Depuis les sources

Avec Rust stable, Cargo et un compilateur C pour le moteur :

```bash
git clone https://github.com/Mrjojono/shells-switcher.git
cd shells-switcher
./install.sh --dry-run
./install.sh                  # sélecteur, registre, widget et menu
sh packaging/install-user.sh  # moteur Rust et interface intégrée
```

### Ouvrir l’interface

```bash
export PATH="$HOME/.local/bin:$PATH"
omarchy-shells --version
linux-customizer --version
linux-customizer ui
```

Ouvre l’adresse `http://127.0.0.1:…` affichée dans le terminal. Arrête le
serveur avec `Ctrl+C`. Après une mise à jour, relance-le : la page est
intégrée au binaire.

1. Dans **Systèmes → Bureaux Quickshell**, vérifie le badge **Actif**.
   Clique sur **Installer** ou **Ajouter par lien**, puis **Revérifier**.
2. Résous les dépendances signalées. **Activer** demande une confirmation
   distincte. Ne lance que du QML provenant d’une source de confiance.
3. Pour tes outils, **Sélectionner** choisit le profil utilisé par Apparence
   et Outils, **Aperçu** compare les fichiers et **Appliquer** demande
   confirmation. Si le plan change, l’application refuse l’écriture :
   relance **Aperçu** et vérifie les différences.
4. Dans **Historique → Sauvegardes**, une ligne **Profil** restaure les
   fichiers actifs et une ligne **Thème** restaure les fichiers du profil.
   La restauration vérifie toutes les copies et refuse les fichiers modifiés
   entre-temps. Conserve aussi une sauvegarde indépendante.

---

## Le problème résolu

Sur Omarchy, changer de shell ne consiste pas seulement à lancer un autre
`qs -c <config>`. Il faut aussi :

1. pointer `qsConfig` vers le bon dossier de `~/.config/quickshell/` ;
2. délier les ~30 raccourcis globaux du shell précédent (`quickshell:*`) et
   lier ceux du nouveau (`caelestia:*`, etc.) ;
3. changer `settingsApp` (Nexus chez Caelestia, `settings.qml` chez II) ;
4. charger les variables d'environnement du shell (Caelestia a besoin de
   `QML2_IMPORT_PATH` et `CAELESTIA_LIB_DIR`) ;
5. arrêter uniquement le bureau concerné via Quickshell, vérifier que son
   remplaçant affiche une surface Hyprland stable et revenir en arrière en cas d’échec.

Tout ça est factorisé dans un **registre de variantes** et quatre fichiers
générés.

---

## Mise à jour et désinstallation

Les deux scripts installent par défaut :

| Chemin | Rôle |
|---|---|
| `~/.local/bin/omarchy-shells` | le CLI |
| `~/.local/bin/linux-customizer` | moteur, API et interface locale |
| `~/.local/bin/linux-customizer-omarchy` | client du moteur |
| `~/.config/omarchy/shells/` | registre : variantes, fragments, sauvegardes |
| `~/.config/omarchy/plugins/joan.shell-switcher/` | widget de barre |
| `~/.config/omarchy/extensions/omarchy-menu.jsonc` | entrée « Style → Desktop Shell » |

**Aucune modification** de `~/.config/hypr/custom/*` à l'installation.

Pour mettre à jour, relance les deux scripts depuis la nouvelle archive ou
les sources à jour. Les variantes, `common/*.lua`, `catalog.conf` et
`personal.lua` existants sont conservés par défaut. Compare les fichiers
signalés avec la nouvelle version. `./install.sh --force` remplace les
fichiers fournis, sauf `personal.lua` : sauvegarde tes adaptations avant.

`./uninstall.sh --dry-run` puis `./uninstall.sh` retirent le sélecteur, le
widget et le menu, mais laissent le registre, les sauvegardes, les fichiers
Hyprland et les deux commandes `linux-customizer` et `linux-customizer-omarchy`.

---

## Test rapide

```bash
omarchy-shells list
omarchy-shells doctor

# Seulement si Caelestia et ses dépendances sont déjà installés :
# écrit les shims et recharge Hyprland, sans redémarrer le shell
omarchy-shells use caelestia --no-restart

# bascule réelle (barre et fond peuvent disparaître pendant la transition)
omarchy-shells use caelestia
omarchy-shells use ii
```

Retour au bureau natif : `omarchy-shells use ii`. Sur Omarchy 4.6.1, `ii` est
l’identifiant historique de `/usr/share/omarchy/shell`, **pas** une installation
distincte d’Illogical Impulse.

En cas de pépin (plus de barre, raccourcis morts) : `Ctrl+Alt+F2`, connexion,
puis `omarchy restart shell`. Cette commande de secours native peut retrouver
la session Hyprland même si le switcher ne reconnaît plus le bureau.

---

## Commandes

```
omarchy-shells list [--json]      variantes du registre, actif marqué *
omarchy-shells current            nom de la variante active
omarchy-shells use <nom>          active (shims + hyprctl reload + restart)
             [--no-restart]       génère tout sans relancer le shell
omarchy-shells next               variante suivante
omarchy-shells choose             sélecteur fzf/gum/menu numéroté
omarchy-shells install <url|nom>  clone + adaptateur omarchy/ (dépôt de confiance)
             [--plain]           HTTPS, adaptateur minimal sans scripts distants
             [--name N] [--qs-config C] [--force] [--with-packages]
omarchy-shells remove <nom>       retire du registre (refuse si active)
omarchy-shells catalog            variantes installables connues
omarchy-shells doctor             diagnostic (shims, shell.qml, doublons)
```

### Raccourcis ajoutés

| Raccourci | Action |
|---|---|
| `SUPER + ALT + SHIFT + S` | sélecteur de shell |
| `SUPER + ALT + SHIFT + N` | variante suivante |

Ils vivent dans `registry/common/keybinds.lua`, donc ils **survivent aux
changements de variante** — c'est le seul point d'entrée qui marche avec tous
les shells.

---

## Architecture

```
~/.config/omarchy/shells/
├── active -> caelestia/          dernière bascule réussie, pas une preuve d’activité
├── .logs/<variante>.log          sortie du dernier lancement
├── personal.lua                  préférences perso (fileManager, etc.)
├── catalog.conf                  dépôts installables connus
├── common/
│   ├── env.lua
│   ├── keybinds.lua              raccourcis communs (switch)
│   └── execs.lua
├── caelestia/
│   ├── manifest.conf             QS_CONFIG, LAUNCH, paquets, dépôt
│   ├── env.lua / env.sh          variables (Hyprland / lancement CLI)
│   ├── variables.lua             qsConfig, settingsApp
│   ├── keybinds.lua              unbind II + binds caelestia:*
│   └── execs.lua                 filet de sécurité au démarrage
├── ii/
│   └── (mêmes fichiers, vides : les défauts Omarchy suffisent)
└── .backups/<date>/              tes anciens fichiers, au premier `use`
```

`omarchy-shells use <nom>` régénère **quatre shims** dans
`~/.config/hypr/custom/` :

```lua
-- custom/keybinds.lua (généré)
-- Généré par omarchy-shells — ne pas éditer à la main.
-- Variante active : caelestia
if is_file_exists(".../common/keybinds.lua") then dofile(".../common/keybinds.lua") end
dofile(".../caelestia/keybinds.lua")
```

Pourquoi quatre fichiers et pas un seul ? À cause de l'ordre de chargement
d'Omarchy :

- `custom/env.lua` et `custom/variables.lua` sont chargés **avant** les
  raccourcis par défaut (`hyprland/variables.lua` lit `custom/variables.lua`) ;
- `custom/execs.lua` et `custom/keybinds.lua` sont chargés **après** les
  défauts (`hyprland.lua`), donc les `hl.unbind()` fonctionnent.

Mettre tout dans un fichier chargé en dernier casserait `settingsApp` (déjà
capturé par les binds par défaut) et les exécutions au démarrage.

`custom/rules.lua` et `custom/general.lua` ne sont **jamais** touchés : tes
règles de fenêtres restent les mêmes quel que soit le shell.

---

## Ce qui n'est pas automatique

- **Le vocabulaire des raccourcis.** Caelestia expose `caelestia:launcher`,
  II expose `quickshell:searchToggleRelease`. Aucun outil ne peut deviner le
  mapping : c'est le travail d'adaptation, fait une fois par variante dans son
  `keybinds.lua`.
- **Le thème.** Caelestia gère son propre `scheme` et ignore
  `omarchy theme set`. Si tu veux resynchroniser après un switch, mets la
  commande dans `POST_SWITCH` du manifest.
- **Le widget de barre** n'existe que dans le shell Omarchy/ii : Caelestia a
  ses propres widgets. C'est pour ça que le raccourci clavier reste l'entrée
  principale.

---

## Ajouter une variante

### Depuis les cartes

Après `./install.sh` et `sh packaging/install-user.sh`, lance `linux-customizer ui`
et ouvre **Systèmes → Ajouter par lien**. Indique un nom local unique et l’URL
HTTPS d’un dépôt public GitHub, GitLab ou Codeberg avec `shell.qml` à sa racine.
L’import utilise `omarchy-shells install --plain`, sans écraser une configuration
existante. Il reprend les noms de paquets déclarés dans `omarchy/manifest.conf`,
mais n’installe pas ces paquets et n’exécute pas les scripts du dépôt.
**Activer** est une confirmation distincte : le QML s’exécutera avec tes droits.
N’active que des sources de confiance.

**Revérifier** contrôle les fichiers, commandes, dépendances déclarées et imports
locaux directs. Pour Caelestia, le switcher vérifie aussi les bibliothèques
des plugins Qt et la compatibilité du modèle `NotifStore`. La présence d’un
`shell.qml` ne garantit pas que les modules natifs sont compilés pour cette version.
Les dépendances non déclarées et les imports dynamiques ne sont pas tous détectables.

Le badge **Actif** nécessite une instance Quickshell dont le fichier de configuration
et le PID correspondent à une surface Hyprland. La bascule est refusée si la
session est verrouillée. En cas d’échec au démarrage ou au rechargement, le CLI
tente de restaurer le bureau précédent et ses fichiers.

Après une bascule réelle, si le bureau précédent et la session Hyprland sont
connus, une surveillance de **30 secondes** démarre en arrière-plan. Si le
nouveau bureau disparaît trois fois de suite des contrôles, le sélecteur
revérifie la session et tente un seul retour. Un autre bureau visible, une
nouvelle bascule ou une session verrouillée ou inaccessible annulent le retour.
Un processus figé mais toujours présent ou un plantage plus tardif ne sont
pas couverts. Journal : `~/.config/omarchy/shells/.logs/watchdog.log`.
Tests sans session : `bash tools/test-switch.sh`.

### Depuis la ligne de commande

### 1. Le dépôt fournit un adaptateur `omarchy/`

```
mon-shell/
├── shell.qml
└── omarchy/
    ├── manifest.conf
    ├── env.lua
    ├── env.sh
    ├── variables.lua
    ├── keybinds.lua
    └── execs.lua
```

```bash
omarchy-shells install https://github.com/toi/mon-shell
omarchy-shells use mon-shell
```

### 2. Pas d'adaptateur

```bash
omarchy-shells install https://github.com/toi/mon-shell --name mon-shell
```

Le CLI clone le dépôt dans `~/.config/quickshell/mon-shell/`, scaffolde les
fragments et te laisse adapter `keybinds.lua`. Au minimum, compare les
raccourcis du nouveau shell à ceux d'II :

```bash
omarchy menu keybindings --print
```

---

## Format d'un manifest

`manifest.conf` contient des affectations littérales, sans substitution shell.
`LAUNCH`, `ENV_FILE` et `POST_SWITCH` sont réservés aux adaptateurs de confiance :

```bash
NAME="caelestia"
DESC="Caelestia Shell"
QS_CONFIG="caelestia"          # dossier dans ~/.config/quickshell/
LAUNCH="qs -c caelestia"       # commande de démarrage
ENV_FILE="env.sh"              # exporté avant LAUNCH (peut être vide)
POST_SWITCH=""                 # commande après bascule (peut être vide)
PACKAGES="quickshell"          # paquets pacman
AUR_PACKAGES=""                # paquets AUR
GIT="https://github.com/caelestia-dots/shell"
```

---

## Sécurité

- Rien n'est écrit dans `/usr/share/omarchy/` : un `omarchy update` ne peut pas
  écraser ce projet.
- Avant la première bascule, les quatre fichiers `custom/*.lua` existants sont
  copiés dans `~/.config/omarchy/shells/.backups/<date>/`.
- `hyprctl configerrors` est vérifié après chaque `hyprctl reload` ; les
  erreurs sont affichées, pas avalées.
- Un binaire `omarchy-shells` existant est sauvegardé (`.bak.<timestamp>`)
  avant d'être remplacé.
- `uninstall.sh` laisse le registre et les sauvegardes en place.

---

## Dépannage

**Deux barres / deux services de notification**
```bash
pgrep -a -x qs
omarchy-shells list --json
```

**Le shell ne démarre pas**
```bash
omarchy-shells doctor
journalctl --user -b --no-pager | tail -50
```

**Raccourcis morts après un switch**
```bash
hyprctl configerrors
hyprctl reload && omarchy-shells doctor
```

**Le widget n'apparaît pas**
```bash
omarchy plugin list | grep shell-switcher
omarchy plugin enable joan.shell-switcher
omarchy bar move joan.shell-switcher --section right
```

## Développement et publication

La [CI](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml) exécute Clippy, les tests Rust, les bascules
simulées, les tests Chromium et une installation isolée de l’archive.
Les branches et pull requests ne publient rien. Un tag `vX.Y.Z` correspondant
à la version Cargo déclenche la publication après réussite des contrôles.
Voir la [procédure de validation et de publication](docs/releases.md).
