# 04 — Analyse Linux et Omarchy

| | |
| --- | --- |
| Statut | Contraintes d'environnement |
| S'appuie sur | [01](01-vision-objectifs-positionnement.md), [02](02-etude-fonctionnelle-perimetre.md), [03](03-cahier-des-charges-fonctionnel.md) |
| Décisions | 1, 2, 4, 13 |

Ce document fixe ce que « Linux en général » et « intégration Omarchy » veulent dire pour le MVP. Il ne choisit pas les bibliothèques. Le document 05 s'en charge comme propositions.

## 1. Linux visé

Le produit tourne sur un poste Linux et n'agit que sur les configurations de l'utilisateur, décision 4.

Cela comprend les fichiers de son répertoire personnel, en pratique sous les emplacements déjà utilisés par les logiciels : `~/.config`, `~/.local/share` lorsque l'application y range une config utilisateur, et les dotfiles historiques à la racine du home (`~/.zshrc`, `~/.bashrc`, et équivalents).

Cela exclut `/etc`, `/usr`, les unités système, les paquets installés pour toute la machine, et toute écriture qui demande root ou sudo.

Un chemin du plan est acceptable lorsqu'il se résout, après élimination des `..` et après résolution des liens, à l'intérieur du périmètre utilisateur autorisé. Le document 09 détaille les refus.

Les configurations actives restent à leur emplacement natif. Le produit range ses propres données à part, document 08.

## 2. Ce qu'une machine n'a pas en commun avec une autre

Un profil portable ne suppose pas les mêmes paquets, le même compositeur, ni les mêmes chemins.

| Fait à détecter | Usage |
| --- | --- |
| Distribution et identifiant OS | Compatibilité et texte des instructions |
| Architecture | Filtre du manifeste |
| Gestionnaires de paquets présents | Instructions de `DEP-03`, sans installation |
| Session graphique ou non, Wayland ou X11 lorsque c'est détectable | Avertissement, pas un prérequis universel |
| Logiciels et versions | Axes d'installation du document 02 |
| Fichiers de configuration existants | Inspection, diff, plan |

Le MVP prépare ces métadonnées, `EXP-08`. Il ne promet pas qu'un profil Omarchy s'applique tel quel sur Ubuntu ou Fedora. Il promet un rapport de compatibilité et une application limitée à ce qui est réellement supporté sur la machine.

## 3. Familles de composants

Le registre doit pouvoir grandir par familles. Le MVP n'a pas à livrer un adaptateur pour chaque ligne.

| Famille | Exemples cités par l'étude | Rôle |
| --- | --- | --- |
| Shell et terminal | Bash, Zsh, Fish, Kitty, Ghostty, Starship | Premier cercle recommandé |
| Bureau | Hyprland, Sway, KDE, GNOME, Waybar | Selon la machine. Hyprland et Waybar comptent pour Omarchy |
| Développement | Neovim, Git, éditeurs | Dès qu'un adaptateur existe. Git est surtout une source, pas seulement un composant configuré |
| Apparence | GTK, icônes, curseurs, polices, fonds d'écran | Cibles du thème global lorsque l'adaptateur sait traduire des tokens |

### Première tranche recommandée

L'étude recommande de commencer par Bash, Zsh, Fish, Starship et Kitty : fichiers texte, chemins stables, utiles hors Omarchy. Cette liste est un ordre de construction, document 10. Elle n'interdit pas de détecter les autres logiciels plus tôt, en les affichant comme connus ou inconnus sans les appliquer.

Un composant sans adaptateur reste listable. Il ne gagne pas de fusion, de thème ni de prévisualisation active.

## 4. Gestionnaires de paquets

`DEP-02` borne la détection : pacman, apt, dnf, zypper, Flatpak, AppImage, Nix.

Règles communes :

- plusieurs gestionnaires peuvent coexister ; le rapport le dit ;
- un paquet Flatpak ou Nix n'a pas les mêmes chemins qu'un paquet de la distribution ;
- l'instruction montrée à l'utilisateur est celle du gestionnaire qui fournit réellement le logiciel, lorsque le produit le sait ;
- sinon l'instruction est présentée comme une piste, pas comme une commande déjà vérifiée ;
- le produit ne lance pas ces commandes.

## 5. Distributions

La matrice suivante est une priorité de essais, pas une promesse de support de tous leurs composants.

| Environnement | Priorité recommandée | Pourquoi |
| --- | --- | --- |
| Omarchy / Arch | Très haute | Intégration privilégiée, pacman, Hyprland |
| Arch Linux | Haute | Même famille de paquets, sans supposer le shell Omarchy |
| Ubuntu | Haute | Deuxième famille, apt, bureau souvent différent |
| Fedora | Moyenne | dnf, autre famille |
| Debian | Moyenne | Proche d'Ubuntu, pas identique |
| NixOS | Ultérieure | Modèle de configuration différent. Le détecter ne veut pas dire le gérer |

Le MVP est réussi sur Omarchy et au moins une distribution non Omarchy pour le parcours sans intégration native, critère 1 du document 01. Le document 10 précise les essais.

## 6. Omarchy

Omarchy est une distribution Arch avec Hyprland et un shell Quickshell. Ses réglages par défaut vivent dans `/usr/share/omarchy/`, que les mises à jour de la distribution remplacent. Les réglages de l'utilisateur vivent sous `~/.config/`, notamment Hyprland, le thème et les plugins.

Conséquences pour l'intégration :

| Règle | Application |
| --- | --- |
| Le moteur ignore le fait d'être sur Omarchy pour fonctionner | Décision 2. Le parcours CLI existe sans le shell |
| L'intégration ne réécrit pas `/usr/share/omarchy/` | Une mise à jour Omarchy ne doit pas être le seul endroit où vivent les profils |
| L'intégration parle au moteur | Elle ne contient pas un second résolveur ni un second moteur de transaction, `SUR-01` |
| Le shell Omarchy est une surface | Quickshell / QML est la proposition d'interface native, document 05 |
| Les raccourcis et le thème Omarchy sont des composants | Ils entrent par les adaptateurs, pas par une exception permanente dans le moteur |

Fonctions attendues sur cette surface, `SUR-07` : profil actif, changement de contexte manuel, composants, prévisualisation, conflits, application après validation.

Le CLI `omarchy-shells` de ce dépôt bascule des variantes Quickshell en régénérant des shims Hyprland. C'est un outil séparé. Une future adaptation pourra le considérer comme un composant ou comme une source de configurations. Ce document ne lui donne pas ce rôle tant que le contrat d'adaptateur n'est pas implémenté.

## 7. Formes de configuration rencontrées

Les adaptateurs du premier cercle doivent annoncer lesquels de ces formes ils comprennent :

- texte libre de shell ;
- TOML, JSON, YAML, INI ;
- formats propres à un logiciel ;
- fichiers que le produit ne fait que copier, remplacer ou lier, sans les interpréter.

La stratégie d'application (`symlink`, copie, fusion) est un choix du profil pour ce fichier, `PROF-09`. Un lien symbolique vers une cible hors périmètre est refusé.

Les polices, icônes, curseurs et fonds sont des fichiers ressources. Les copier dans le périmètre utilisateur est possible. Les installer pour toute la machine ne l'est pas dans le MVP.

## 8. Ce que l'environnement peut faire échouer

| Contrainte | Comportement attendu |
| --- | --- |
| Logiciel absent | `DEP-01` à `DEP-05` |
| Fichier appartenant à un autre utilisateur ou illisible | Opération refusée, motif affiché |
| Fichier modifié pendant la préparation du plan | Conflit d'écriture, `APP-07` |
| Session Wayland qui ne recharge pas un outil à chaud | Prévisualisation active non proposée, `STU-05` |
| Mise à jour Omarchy qui change un défaut système | Les fichiers utilisateur déjà gérés ne sont pas écrasés. Le diff signale l'écart si le produit les suit |
| Home chiffré, chemin unicode, `~` non développé | Les chemins sont normalisés avant comparaison et avant écriture |

## 9. Limite de cette analyse

Le document ne fige pas le schéma des manifestes, le protocole entre Quickshell et le moteur, ni la liste définitive des identifiants d'adaptateurs. Il fixe les contraintes que ces choix devront respecter : périmètre utilisateur, détection sans privilège, Omarchy comme surface, et un rapport honnête quand la machine ne peut pas appliquer tout le profil.
