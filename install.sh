#!/usr/bin/env bash
# Installe omarchy-shells (CLI + registre + widget + entrée de menu).
# N'ACTIVE RIEN : la variante courante et les shims Hyprland restent intacts
# tant que tu ne lances pas `omarchy-shells use <nom>`.

set -euo pipefail

SRC_DIR=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"

DEST_BIN="$HOME/.local/bin"
DEST_REG="$CONFIG_HOME/omarchy/shells"
DEST_PLUGIN="$CONFIG_HOME/omarchy/plugins/joan.shell-switcher"
DEST_MENU="$CONFIG_HOME/omarchy/extensions/omarchy-menu.jsonc"

DRY=0
FORCE=0
WITH_MENU=1
WITH_PLUGIN=1
WITH_CLI=1

B=''; G=''; Y=''; D=''; R=''
if [[ -t 1 ]]; then B=$'\e[1m'; G=$'\e[32m'; Y=$'\e[33m'; D=$'\e[2m'; R=$'\e[0m'; fi

info() { printf '%s\n' "$*"; }
step() { printf '%s\n' "${B}==>${R} $*"; }
warn() { printf '%s\n' "${Y}!${R} $*" >&2; }
ok()   { printf '%s\n' "${G}✓${R} $*"; }

run() {
  if (( DRY )); then
    printf '%s\n' "${D}[dry-run] $*${R}"
  else
    "$@"
  fi
}

while [[ $# -gt 0 ]]; do
  case $1 in
    --dry-run) DRY=1 ;;
    --force) FORCE=1 ;;
    --no-menu) WITH_MENU=0 ;;
    --no-plugin) WITH_PLUGIN=0 ;;
    --no-cli) WITH_CLI=0 ;;
    -h|--help)
      sed -n '2,6p' "$0" | sed 's/^# \{0,1\}//'
      printf '\nOptions: --dry-run --force --no-menu --no-plugin --no-cli\n'
      exit 0 ;;
    *) warn "option inconnue: $1"; exit 1 ;;
  esac
  shift
done

[[ -d "$CONFIG_HOME" ]] || { warn "pas de ~/.config — Omarchy n'est pas installé ?"; exit 1; }
if [[ ! -d /usr/share/omarchy ]]; then
  warn "/usr/share/omarchy absent : ce projet cible Omarchy"
fi

step "CLI"
if (( WITH_CLI )); then
  run mkdir -p "$DEST_BIN"
  if [[ -f "$DEST_BIN/omarchy-shells" ]] && ! (( FORCE )); then
    if ! cmp -s "$SRC_DIR/bin/omarchy-shells" "$DEST_BIN/omarchy-shells"; then
      run cp -a "$DEST_BIN/omarchy-shells" "$DEST_BIN/omarchy-shells.bak.$(date +%s)"
      warn "binaire existant sauvegardé"
    fi
  fi
  run cp -a "$SRC_DIR/bin/omarchy-shells" "$DEST_BIN/omarchy-shells"
  run chmod +x "$DEST_BIN/omarchy-shells"
  ok "$DEST_BIN/omarchy-shells"
else
  info "${D}ignoré (--no-cli)${R}"
fi

step "Registre de variantes"
run mkdir -p "$DEST_REG/common"
for src in "$SRC_DIR"/registry/common/*.lua "$SRC_DIR/registry/catalog.conf"; do
  dest="$DEST_REG/${src#"$SRC_DIR/registry/"}"
  if [[ -e $dest ]] && ! (( FORCE )); then
    if ! cmp -s "$src" "$dest"; then
      warn "$dest conservé — compare avec $src pour intégrer les nouveautés"
    fi
    continue
  fi
  run cp -a "$src" "$dest"
done

if [[ -f "$DEST_REG/personal.lua" ]]; then
  info "${D}personal.lua conservé (le tien)${R}"
else
  run cp -a "$SRC_DIR/registry/personal.lua" "$DEST_REG/personal.lua"
  ok "personal.lua"
fi

for variant in "$SRC_DIR"/registry/*/; do
  [[ -f "$variant/manifest.conf" ]] || continue
  name=$(basename "$variant")
  if [[ -d "$DEST_REG/$name" ]] && ! (( FORCE )); then
    warn "variante '$name' déjà présente — conservée (--force pour écraser)"
    continue
  fi
  run mkdir -p "$DEST_REG/$name"
  run cp -a "$variant." "$DEST_REG/$name/"
  ok "variante $name"
done

if (( WITH_PLUGIN )); then
  step "Widget de barre"
  run mkdir -p "$DEST_PLUGIN"
  for f in manifest.json Panel.qml; do
    if [[ -f "$DEST_PLUGIN/$f" ]] && ! (( FORCE )) && ! cmp -s "$SRC_DIR/plugin/joan.shell-switcher/$f" "$DEST_PLUGIN/$f"; then
      run cp -a "$DEST_PLUGIN/$f" "$DEST_PLUGIN/$f.bak.$(date +%s)"
      warn "$f modifié localement — sauvegardé"
    fi
    run cp -a "$SRC_DIR/plugin/joan.shell-switcher/$f" "$DEST_PLUGIN/$f"
  done
  ok "$DEST_PLUGIN"
else
  info "${D}widget ignoré (--no-plugin)${R}"
fi

if (( WITH_MENU )); then
  step "Entrée du menu Omarchy"
  menu_args=(install "$DEST_MENU")
  (( DRY )) && menu_args+=(--dry-run)
  if command -v python3 >/dev/null 2>&1; then
    python3 "$SRC_DIR/tools/menu-extension.py" "${menu_args[@]}"
  else
    warn "python3 absent — ajoute l'entrée à la main (voir README)"
  fi
else
  info "${D}menu ignoré (--no-menu)${R}"
fi

info ""
step "Installé, rien n'est activé"
cat <<EOF
Prochaines étapes (dans l'ordre que tu veux) :

  1. Voir l'état        ${B}omarchy-shells list${R}
  2. Diagnostic         ${B}omarchy-shells doctor${R}
  3. Tester les shims   ${B}omarchy-shells use caelestia --no-restart${R}
     (écrit les 4 shims + recharge Hyprland, sans toucher au shell vivant)
  4. Basculer pour de vrai
                        ${B}omarchy-shells use caelestia${R}
                        ${B}omarchy-shells use ii${R}
  5. Widget de barre    ${B}omarchy plugin enable joan.shell-switcher${R}
     puis l'ajouter à la barre via ${B}omarchy bar move joan.shell-switcher --section right${R}
     (ou Réglages → Barre). Disponible uniquement quand le shell Omarchy/ii tourne.

Raccourcis ajoutés par la variante (actifs après le premier 'use') :
  SUPER + ALT + SHIFT + S   sélecteur de shell
  SUPER + ALT + SHIFT + N   variante suivante

Sauvegarde automatique de tes fichiers actuels → $DEST_REG/.backups/
Désinstallation : ./uninstall.sh
EOF
