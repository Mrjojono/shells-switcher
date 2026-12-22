# Contribuer à Shells Switcher

Issues and pull requests are welcome in English or French. See the
[English quick start](docs/desktop.md) for setup.

## Par où commencer ?

- Pour une question ou un nouvel adaptateur, ouvre une [discussion](https://github.com/Mrjojono/shells-switcher/discussions).
- Pour un problème reproductible, cherche un [ticket existant](https://github.com/Mrjojono/shells-switcher/issues)
  puis utilise le [formulaire adapté](https://github.com/Mrjojono/shells-switcher/issues/new/choose).
- Pour un problème de sécurité, utilise le [canal privé](SECURITY.md).

Cache les noms d’utilisateur, chemins personnels, URL privées et secrets dans
les captures et journaux. Respecte le [code de conduite](CODE_OF_CONDUCT.md).

## Modifier et tester

Crée une branche depuis `main` dans ton fork. Limite chaque pull request à
un changement identifiable. Les tests ci-dessous n’exigent pas de remplacer
ton bureau. Lance les commandes pertinentes depuis la racine du dépôt.

**Sélecteur, adaptateurs et intégration Hyprland** (`bin/`, `registry/`) :
avec Bash, Lua, jq et util-linux, simule la bascule et son échec :

```bash
bash -n bin/omarchy-shells
bash tools/test-switch.sh
```

**Moteur, profils et API** (`core/`) : Rust stable, Clippy et compilateur C.

```bash
cargo clippy --locked --manifest-path core/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path core/Cargo.toml
```

**Interface** (`surfaces/gui/index.html`) : avec uv et Chromium.

```bash
uv run --no-project --with playwright==1.66.1 python tools/test-dialogs.py
# Si l’apparence a changé, régénère et relis les trois captures du README :
uv run --no-project --with playwright==1.66.1 python tools/screenshots.py
```

Les captures utilisent des données fictives et une API simulée. Si Chromium
n'est pas installé, lance `uv run --no-project --with playwright==1.66.1 playwright install chromium`.

**Installation et archives** : suis le [guide de validation](docs/releases.md).
Pour une bascule réelle, utilise une session Omarchy dédiée avec un terminal
de secours et vérifie aussi le retour à `ii`. Ne teste jamais l’arrêt du
bureau dans une session contenant du travail non sauvegardé.

## Proposer la modification

Décris le problème, le résultat obtenu, les commandes exécutées et ce qui
reste à tester. Pour un correctif, ajoute si possible un test qui échouait
avant la modification. Pour une nouvelle variante, indique sa source, ses
dépendances et les raccourcis concernés. Ne joins pas les fichiers d’un
projet tiers sans autorisation. Les contributions sont proposées sous la
[licence MIT](LICENSE) du dépôt.
