#!/usr/bin/env bash
# Désinstalle le CLI, le widget et l'entrée de menu.
# Laisse intactes : le registre (~/.config/omarchy/shells) et les shims
# Hyprland générés — retire-les à la main si tu reviens à une config classique.

set -euo pipefail

SRC_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"

DEST_BIN="$HOME/.local/bin/omarchy-shells"
DEST_PLUGIN="$CONFIG_HOME/omarchy/plugins/joan.shell-switcher"
DEST_MENU="$CONFIG_HOME/omarchy/extensions/omarchy-menu.jsonc"

DRY=0
[[ ${1-} == --dry-run ]] && DRY=1

run() { if (( DRY )); then printf '[dry-run] %s\n' "$*"; else "$@"; fi; }

if grep -qF 'omarchy-shells:managed' "$CONFIG_HOME/hypr/bindings.lua" 2>/dev/null; then
  run "$SRC_DIR/bin/omarchy-shells" integrate --remove
fi

if [[ -e $DEST_BIN ]]; then
  run rm -f "$DEST_BIN"
  echo "supprimé: $DEST_BIN"
fi

if [[ -d $DEST_PLUGIN ]]; then
  run rm -rf "$DEST_PLUGIN"
  echo "supprimé: $DEST_PLUGIN"
fi

if [[ -f $DEST_MENU ]] && command -v python3 >/dev/null 2>&1; then
  run python3 "$SRC_DIR/tools/menu-extension.py" uninstall "$DEST_MENU"
fi

cat <<EOF

Conservé volontairement :
  $CONFIG_HOME/omarchy/shells/            (registre + sauvegardes)
  $CONFIG_HOME/hypr/custom/{env,variables,keybinds,execs}.lua   (shims générés)

Pour revenir à une config écrite à la main, restaure la dernière sauvegarde :
  ls $CONFIG_HOME/omarchy/shells/.backups/
  cp <sauvegarde>/*.lua $CONFIG_HOME/hypr/custom/

Puis : hyprctl reload
EOF
