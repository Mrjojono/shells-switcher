# Shells Switcher

[![CI](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml)
[![Licence MIT](https://img.shields.io/badge/licence-MIT-168443)](LICENSE)

Passe du bureau natif d’[Omarchy](https://omarchy.org/) à
[Caelestia](https://github.com/caelestia-dots/shell) sans te déconnecter.
Gère séparément tes profils de terminal, compare les fichiers avant de les
appliquer et retrouve les sauvegardes dans une interface locale.

[English quick start](docs/desktop.md) · [Installation](#démarrage-rapide) ·
[Profils](docs/usage.md) · [Dépannage](#dépannage) ·
[Contribuer](CONTRIBUTING.md) · [Discussions](https://github.com/Mrjojono/shells-switcher/discussions)

![Systèmes : Omarchy actif, Caelestia prêt et deux profils de configuration](docs/screenshots/systems.png)

**Préversion pour Omarchy 4.6.1.** Projet communautaire indépendant. Les captures
montrent l’interface réelle avec des données de démonstration. Pour une première
bascule, utilise une session de test et lis la [procédure de retour](#test-rapide).

<details>
<summary>Voir la confirmation de bascule et l’historique des sauvegardes</summary>

La confirmation indique ce qui va changer et d’où vient le code du bureau.

![Confirmation de l’activation de Caelestia avec l’adresse de son dépôt](docs/screenshots/switch.png)

L’historique distingue les sauvegardes de profils et de thèmes.

![Historique en thème clair avec date, nombre de fichiers et action Restaurer](docs/screenshots/history.png)

</details>

## Bureau ou profil ?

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
Si aucune version n’a encore été publiée, utilise les [sources](#depuis-les-sources).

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

### Relier le sélecteur à Omarchy 4.6

Depuis la session Hyprland, après l’installation (archive ou sources) :

```bash
~/.local/bin/omarchy-shells integrate
~/.local/bin/omarchy-shells doctor
```

`integrate` sauvegarde `~/.config/hypr/bindings.lua`, ajoute une ligne gérée,
recharge Hyprland et vérifie les raccourcis réels. En cas d’échec, le fichier
précédent est restauré. Aucun bureau n’est arrêté. Pour retirer cette liaison :
`omarchy-shells integrate --remove`. Le gestionnaire de profils seul n’en a pas besoin.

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

1. identifier le bureau réellement affiché, indépendamment de la sélection enregistrée ;
2. contrôler les dépendances, puis lancer le nouveau bureau avec son environnement ;
3. vérifier ses surfaces Wayland et les raccourcis chargés par Hyprland ;
4. revenir au bureau précédent en cas d’échec et conserver la dernière sélection réussie.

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

Depuis la session Hyprland, `./uninstall.sh --dry-run` puis `./uninstall.sh`
retirent la ligne gérée, le sélecteur, le widget et le menu, mais laissent
le registre, les sauvegardes, les anciens fragments et les deux commandes
`linux-customizer` et `linux-customizer-omarchy`.

---

## Test rapide

```bash
omarchy-shells list
omarchy-shells doctor

# Seulement si Caelestia et ses dépendances sont déjà installés :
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
omarchy-shells integrate          branche les raccourcis et la reprise à la connexion
             [--remove]           retire cette intégration
omarchy-shells use <nom>          active le bureau et ses raccourcis
             [--no-restart]       change les raccourcis sans basculer ni mémoriser le bureau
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

Sous Caelestia uniquement, `Super+Espace` et `Super+Échap` ouvrent son lanceur
et son menu de session à la place des menus Omarchy. Revenir à `ii` rétablit
les affectations natives. `Super+M` et les raccourcis de fenêtres restent inchangés.

---

## Architecture

```
~/.config/omarchy/shells/
├── active -> caelestia/          dernière bascule réussie, pas une preuve d’activité
├── .bindings                     session et variante des raccourcis Omarchy 4.6
├── .logs/<variante>.log          sortie du dernier lancement
├── personal.lua                  préférences perso (fileManager, etc.)
├── catalog.conf                  dépôts installables connus
├── common/
│   ├── env.lua
│   ├── omarchy.lua               intégration Omarchy 4.6 et reprise à la connexion
│   ├── keybinds.lua              anciennes configurations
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

Omarchy 4.6 charge `hypr/bindings.lua` après ses raccourcis par défaut.
Le module `common/omarchy.lua` lit la sélection de la session courante.
Il n’exécute pas les anciens fragments Lua des variantes. À la connexion,
Omarchy démarre normalement. Le sélecteur attend jusqu’à 60 secondes que
le bureau natif soit visible et prêt, puis tente de réactiver la dernière
variante choisie si elle diffère de `ii`. Une session verrouillée, un choix
plus récent ou des dépendances manquantes empêchent cette reprise.
Journal : `~/.config/omarchy/shells/.logs/login.log`.

Les anciennes configurations qui chargent `~/.config/hypr/custom/` gardent
les quatre fichiers générés `env.lua`, `variables.lua`, `keybinds.lua` et `execs.lua`.

`custom/rules.lua` et `custom/general.lua` ne sont **jamais** touchés : tes
règles de fenêtres restent les mêmes quel que soit le shell.

---

## Ce qui n'est pas automatique

- **Les raccourcis d’une variante importée.** Sur Omarchy 4.6, seules les
  correspondances explicites de `common/omarchy.lua` sont utilisées.
  Les autres variantes gardent les deux raccourcis communs du sélecteur.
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

Le CLI clone le dépôt dans `~/.config/quickshell/mon-shell/` et crée les
fichiers de configuration. Avant de définir des raccourcis, compare ceux du nouveau shell
aux raccourcis existants :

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
- Sur les anciennes configurations, les fichiers `custom/*.lua` concernés sont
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

## Contribuer

- [Signaler un bug ou proposer une amélioration](https://github.com/Mrjojono/shells-switcher/issues/new/choose).
- [Poser une question ou partager une variante](https://github.com/Mrjojono/shells-switcher/discussions).
- [Tester une modification et ouvrir une pull request](CONTRIBUTING.md).
- [Signaler un problème de sécurité en privé](SECURITY.md).

La [CI](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml) exécute Clippy, les tests Rust, les bascules
simulées, les tests Chromium et une installation isolée de l’archive.
Les branches et pull requests ne publient rien. Un tag `vX.Y.Z` correspondant
à la version Cargo déclenche la publication après réussite des contrôles.
Voir la [procédure de validation et de publication](docs/releases.md).

## Licence

Shells Switcher est distribué sous [licence MIT](LICENSE). Omarchy,
[Quickshell](https://quickshell.org/), [Hyprland](https://hypr.land/) et les
bureaux installés séparément conservent leurs propres licences.
