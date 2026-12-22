# Publier Shells Switcher

La [CI](https://github.com/Mrjojono/shells-switcher/actions/workflows/ci.yml)
teste les branches, les pull requests et les tags `v*`. **Seul le push d’un tag
de version publie une release.** Le bouton *Run workflow* et les pushes sur
`main` permettent de tester sans publier.

## Contrôles de fiabilité

`core/tests/reliability.rs` couvre les sauvegardes incomplètes ou altérées,
l’échec d’enregistrement SQLite, les aperçus périmés et la restauration
des thèmes avec plusieurs parents. `tools/test-switch.sh` simule notamment
un plantage après le démarrage, une déconnexion et une seconde bascule.

Avant une version stable, confirmer sur une session Omarchy de test que le
retour automatique fonctionne dans les 30 premières secondes et que la
barre, les raccourcis et le badge **Actif** correspondent au bureau rétabli.
Mettre à jour les clients de l’API pour transmettre le
[`plan_id` de l’aperçu](usage.md#6-api-locale-interface-et-client-omarchy).

## Avant la première publication

1. Fusionner le workflow dans `main`. Vérifier dans **Settings → Actions**
   que les actions officielles GitHub sont autorisées et que le job de
   publication peut demander `contents: write`. Aucun jeton personnel à ajouter.
2. Protéger `main` et les tags `v*` dans **Settings → Rules → Rulesets**.
   Réserver la création des tags aux responsables des releases ; interdire
   leur modification et leur suppression. Le workflow seul n’impose pas que
   le commit tagué appartienne à `main`.
3. Exiger les deux jobs de test pour les pull requests. Ne pas exiger le job
   de publication, ignoré hors push de tag.

## Vérifier une version

La version de l’archive provient de `core/Cargo.toml`. Pour la changer,
modifier `package.version` et `VERSION` dans `bin/omarchy-shells`, exécuter
`cargo check --manifest-path core/Cargo.toml`, puis inclure `core/Cargo.lock`
dans le même changement. Le test de l’archive vérifie que les deux commandes
`linux-customizer --version` et `omarchy-shells --version` annoncent cette version.
Pour une version stable, aligner aussi `pkgver` dans `packaging/arch/PKGBUILD`
et remettre `pkgrel` à `1`.
Le paquet Arch reste une construction locale indépendante.

Depuis la racine sur Linux x86-64 avec Rust stable, un compilateur C, Git,
Bash, jq, Lua (commande `lua`), Python 3, tar et les utilitaires GNU :

```bash
cargo clippy --locked --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path core/Cargo.toml
bash tools/test-switch.sh
# Avec uv et Chromium installés :
uv run --no-project --with playwright==1.66.1 python tools/test-dialogs.py
bash packaging/release.sh
# Remplacer la version si nécessaire.
bash tools/test-release.sh dist/shells-switcher-v0.1.0-rc.1-linux-x86_64.tar.gz
```

La CI utilise Ubuntu 24.04 et conserve l’archive testée pendant 7 jours dans
**Actions → exécution → Artifacts → linux-x86_64**. Le test extrait l’archive
dans un `HOME` temporaire, installe les deux outils, contrôle leur API et le
registre, puis teste la réinstallation et le retrait du sélecteur.

**Contrôle manuel avant de taguer** : sur une session Omarchy de test, installer
l’archive du commit candidat. Sur Omarchy 4.6, lancer `omarchy-shells integrate`.
Vérifier `omarchy-shells doctor`, la sélection
du profil et l’annulation d’une confirmation. Avec une deuxième variante
compatible, vérifier l’aller-retour depuis `ii`, la barre, les raccourcis,
les notifications et `hyprctl configerrors`. Vérifier aussi qu’après reconnexion
le bureau choisi reprend la main et qu’un retour à `ii` persiste.
Les simulations CI ne vérifient
ni les modules Qt de la machine ni l’affichage réel sous Hyprland.

## Déclencher la publication

Sur un `main` propre et testé, après fusion, par exemple pour `0.1.0` :

```bash
git switch main
git pull --ff-only origin main
git tag -a v0.1.0 -m "Shells Switcher v0.1.0"
git push origin refs/tags/v0.1.0
```

Le tag doit être exactement `v` suivi de la version Cargo. Pour une préversion,
utiliser par exemple `0.1.0-rc.1` dans Cargo et `v0.1.0-rc.1` comme tag :
GitHub la marque comme préversion, sans remplacer la dernière version stable.

Les deux jobs doivent réussir. Le job de publication récupère l’archive
testée sans recompiler, contrôle son SHA-256 et le commit du tag, puis crée
la [release](https://github.com/Mrjojono/shells-switcher/releases) avec notes
automatiques, archive `.tar.gz` et somme `.tar.gz.sha256`. La somme sert à
vérifier l’intégrité du téléchargement ; ce n’est pas une signature.

En cas d’échec transitoire, relancer les jobs en échec depuis **Actions**.
Vérifier au préalable qu’aucune release ni aucun brouillon pour le même tag
n’existe déjà. Si le code doit changer, corriger via une pull request puis
publier une nouvelle version ; ne pas déplacer un tag publié.
