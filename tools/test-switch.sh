#!/usr/bin/env bash
# Exercise the installed CLI contract without touching a compositor or the network.
set -euo pipefail
cli=$(realpath "$(dirname "$0")/../bin/omarchy-shells")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/.config PATH="$tmp/bin:$PATH"
export OMARCHY_SHELLS_HOME=$XDG_CONFIG_HOME/omarchy/shells
unset OMARCHY_SHELLS_SKIP_HYPRCTL
root=$OMARCHY_SHELLS_HOME
qs=$XDG_CONFIG_HOME/quickshell
mkdir -p "$tmp/bin" "$root"
cat > "$tmp/bin/quickshell" <<'EOF'
#!/bin/bash
case $1 in
  list)
    [[ $2 == -p && $(<"$HOME/live") == "${3##*/}" ]] || exit 1
    printf '[{"config_path":"%s/shell.qml","pid":123}]\n' "$3" ;;
  kill)
    [[ $2 == -p && $(<"$HOME/live") == "${3##*/}" ]] || exit 1
    echo "$3" >> "$HOME/stops"
    echo none > "$HOME/live" ;;
  -c)
    if [[ $2 == broken ]]; then echo 'Failed to load configuration'; exit 1; fi
    echo "$2" > "$HOME/live" ;;
  *) exit 1 ;;
esac
EOF
ln -s quickshell "$tmp/bin/qs"
cat > "$tmp/bin/hyprctl" <<'EOF'
#!/bin/bash
case "$*" in
  '-j locked') printf '{"locked":%s}\n' "${LOCKED:-false}" ;;
  '-j layers') echo '{"monitor":{"levels":{"1":[{"pid":123}]}}}' ;;
  configerrors) [[ $(<"$HOME/live") != badreload ]] || echo "invalid Lua" ;;
  version|reload) exit 0 ;;
  *) exit 1 ;;
esac
EOF
cat > "$tmp/bin/git" <<'EOF'
#!/bin/bash
dst=${!#}
mkdir -p "$dst/omarchy"
[[ ${NO_QML:-} ]] || touch "$dst/shell.qml"
printf '%s\n' 'touch "$HOME/executed"' 'PACKAGES="missing-package"' 'LAUNCH="bad"' > "$dst/omarchy/manifest.conf"
EOF
printf '#!/bin/bash\nexit 1\n' > "$tmp/bin/pacman"
chmod +x "$tmp"/bin/*
for name in ii other broken badreload; do
  mkdir -p "$root/$name" "$qs/$name"
  touch "$root/$name"/{env,variables,execs,keybinds}.lua "$qs/$name/shell.qml"
  echo "LAUNCH=\"qs -c $name\"" > "$root/$name/manifest.conf"
done
ln -s "$root/other" "$root/active"
echo ii > "$HOME/live"
[[ $("$cli" current) == ii ]]
url=https://github.com/example/test
if NO_QML=1 "$cli" install --plain "$url" --name empty; then exit 1; fi
[[ ! -e $qs/empty ]]
"$cli" install --plain "$url" --name imported
"$cli" list --json | jq -e '.[] | select(.name=="imported") | .issues | any(contains("missing-package"))'
[[ ! -e $HOME/executed ]]
grep -qx 'LAUNCH="qs -c imported"' "$root/imported/manifest.conf"
if "$cli" use imported; then exit 1; fi
mkdir -p "$qs/imported/services" "$HOME/.local/lib/qt6/qml/Caelestia/Services"
printf 'import Caelestia.Config\nimport qs.absent\n' > "$qs/imported/shell.qml"
echo 'NotifStore {}' > "$qs/imported/services/Notifs.qml"
touch "$HOME/.local/lib/qt6/qml/Caelestia/Services/mockplugin.so"
printf '#!/bin/bash\necho "libsndio.so.7 => not found"\n' > "$tmp/bin/ldd"
chmod +x "$tmp/bin/ldd"
"$cli" list --json | jq -e '.[] | select(.name=="imported") | .issues |
  any(contains("NotifStore")) and any(contains("libsndio.so.7")) and any(contains("qs.absent"))'
if LOCKED=true "$cli" use other; then exit 1; fi
"$cli" use other --no-restart
[[ ! -e $HOME/stops && $("$cli" current) == ii ]]
"$cli" use other
[[ $("$cli" current) == other ]]
"$cli" use ii
for target in broken badreload; do
  if "$cli" use "$target"; then exit 1; fi
  [[ $("$cli" current) == ii && $(readlink "$root/active") == "$root/ii" ]]
  grep -q 'Variante active : ii' "$XDG_CONFIG_HOME/hypr/custom/variables.lua"
done
echo 'OK : import, dépendances, verrouillage, aller-retour et deux restaurations'
