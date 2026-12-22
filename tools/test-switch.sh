#!/usr/bin/env bash
# Exercise the installed CLI contract without touching a compositor or the network.
set -euo pipefail
cli=$(realpath "$(dirname "$0")/../bin/omarchy-shells")
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME=$tmp XDG_CONFIG_HOME=$tmp/.config PATH="$tmp/bin:/usr/bin:/bin"
export XDG_RUNTIME_DIR=$tmp/runtime WAYLAND_DISPLAY=mock HYPRLAND_INSTANCE_SIGNATURE=mock
export OMARCHY_SHELLS_HOME=$XDG_CONFIG_HOME/omarchy/shells
unset OMARCHY_SHELLS_SKIP_HYPRCTL LOCKED DISPLAY DBUS_SESSION_BUS_ADDRESS
root=$OMARCHY_SHELLS_HOME
qs=$XDG_CONFIG_HOME/quickshell
mkdir -p "$tmp/bin" "$root" "$XDG_RUNTIME_DIR"
cat > "$tmp/bin/sleep" <<'EOF'
#!/bin/bash
case $1 in
  1) exec /bin/sleep 0.1 ;;
  0.25|0.4) exec /bin/sleep 0.025 ;;
  *) exec /bin/sleep "$@" ;;
esac
EOF
cat > "$tmp/bin/quickshell" <<'EOF'
#!/bin/bash
live=$(<"$HOME/live")
pid=123
[[ $live != ii ]] || pid=456
case $1 in
  ipc)
    [[ $live == ii && ${!#} == desktopReady ]] || exit 1
    if [[ -f $HOME/not-ready ]]; then echo false; else echo true; fi ;;
  list)
    if [[ $2 == --all && $3 == -j ]]; then
      # A desktop appears after the third miss, during the locked recheck.
      if [[ -e $HOME/race ]] && ! flock -n "$OMARCHY_SHELLS_HOME/.switch.lock" true; then
        live=ii
        pid=456
        echo ii > "$HOME/live"
      fi
      echo "$live" >> "$HOME/probes"
      [[ ! -e $HOME/list-failed ]] || exit 1
      if [[ $live == none ]]; then echo 'No running instances.'; exit 0; fi
      path=$XDG_CONFIG_HOME/quickshell/$live
    else
      [[ $2 == -p && $live == "${3##*/}" ]] || exit 1
      path=$3
    fi
    printf '[{"config_path":"%s/shell.qml","pid":%s}]\n' "$path" "$pid" ;;
  kill)
    [[ $2 == -p && $(<"$HOME/live") == "${3##*/}" ]] || exit 1
    echo "$3" >> "$HOME/stops"
    echo none > "$HOME/live" ;;
  -c)
    if [[ $2 == broken ]]; then echo 'Failed to load configuration'; exit 1; fi
    echo "$2" >> "$HOME/starts"
    echo "$2" > "$HOME/live" ;;
  *) exit 1 ;;
esac
EOF
ln -s quickshell "$tmp/bin/qs"
cat > "$tmp/bin/hyprctl" <<'EOF'
#!/bin/bash
[[ $HYPRLAND_INSTANCE_SIGNATURE == mock && ! -e $HOME/disconnected ]] || exit 1
case "$*" in
  '-j binds')
    if [[ -e $HOME/no-binds ]]; then echo '[]'; exit 0; fi
    if [[ -e $HOME/conflict ]]; then echo '[{"modmask":73,"key":"N"}]'; exit 0; fi
    lua "$HOME/compositor.lua" ;;
  '-j locked')
    [[ ! -e $HOME/locked ]] || LOCKED=true
    printf '{"locked":%s}\n' "${LOCKED:-false}" ;;
  '-j layers')
    case $(<"$HOME/live") in
      none) layer='' ;;
      ii) layer='{"pid":456}' ;;
      *) layer='{"pid":123}' ;;
    esac
    printf '{"monitor":{"levels":{"1":[%s]}}}\n' "$layer" ;;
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
log=$root/.logs/watchdog.log
wait_for() {
  local i
  for ((i=0; i<200; i++)); do
    if [[ -f $1 ]] && (( $(grep -cF "$2" "$1" || :) >= ${3:-1} )); then return 0; fi
    /bin/sleep 0.025
  done
  echo "Signal absent : $2 dans $1" >&2
  cat "$log" >&2
  exit 1
}

# Capture both pipes as the UI does. A detached watch must keep neither open.
result=$("$cli" use other 2>&1)
[[ $result == *"Bureau visible : other"* ]]
[[ $("$cli" current) == other ]]
wait_for "$log" 'Surveillance : other'
flock -n "$root/.switch.lock" true
"$cli" use ii
wait_for "$log" 'other : surveillance remplacée'
for target in broken badreload; do
  if "$cli" use "$target"; then exit 1; fi
  [[ $("$cli" current) == ii && $(readlink "$root/active") == "$root/ii" ]]
  grep -q 'Variante active : ii' "$XDG_CONFIG_HOME/hypr/custom/variables.lua"
done
wait_for "$log" 'ii : surveillance remplacée'

watch_other() {
  : > "$log"
  : > "$HOME/probes"
  echo ii > "$HOME/live"
  "$cli" use other
  wait_for "$log" 'Surveillance : other'
  : > "$HOME/starts"
  : > "$HOME/stops"
}

# A transient absence and failed IPC probes must not count as a crash.
watch_other
echo none > "$HOME/live"
wait_for "$HOME/probes" none
echo other > "$HOME/live"
wait_for "$HOME/probes" other 2
touch "$HOME/list-failed"
echo none > "$HOME/live"
wait_for "$HOME/probes" none 6
[[ ! -s $HOME/starts && ! -s $HOME/stops ]]
rm "$HOME/list-failed"
wait_for "$log" 'Bureau précédent restauré : ii'
[[ $(<"$HOME/starts") == ii && ! -s $HOME/stops && $("$cli" current) == ii ]]
[[ $(readlink "$root/active") == "$root/ii" && $(grep -c 'Surveillance :' "$log") == 1 ]]
for f in env variables keybinds execs; do
  grep -q 'Variante active : ii' "$XDG_CONFIG_HOME/hypr/custom/$f.lua"
done

# Neither operation changes the active link; only the generation distinguishes them.
for mode in same no-restart; do
  watch_other
  if [[ $mode == same ]]; then
    "$cli" use other
  else
    "$cli" use ii --no-restart
    grep -q 'Variante active : ii' "$XDG_CONFIG_HOME/hypr/custom/variables.lua"
  fi
  echo none > "$HOME/live"
  wait_for "$log" 'other : surveillance remplacée'
  [[ $(readlink "$root/active") == "$root/other" && ! -s $HOME/starts && ! -s $HOME/stops ]]
done

for reason in locked disconnected visible busy race; do
  watch_other
  case $reason in
    locked|disconnected)
      touch "$HOME/$reason"
      echo none > "$HOME/live"
      wait_for "$log" 'session verrouillée ou injoignable'
      rm "$HOME/$reason" ;;
    visible)
      echo ii > "$HOME/live"
      wait_for "$log" 'autre bureau visible' ;;
    race)
      touch "$HOME/race"
      echo none > "$HOME/live"
      wait_for "$log" 'restauration annulée'
      rm "$HOME/race"
      [[ $(<"$HOME/live") == ii ]] ;;
    busy)
      exec 8>>"$root/.switch.lock"
      flock -n 8
      echo none > "$HOME/live"
      wait_for "$log" 'une bascule est déjà en cours'
      exec 8>&- ;;
  esac
  [[ ! -s $HOME/starts && ! -s $HOME/stops && $(readlink "$root/active") == "$root/other" ]]
done
echo 'OK : import, dépendances, bascules, restaurations immédiates et surveillance post-bascule'

# Execute the real Omarchy 4.6 entry point with a minimal Hyprland API.
cat > "$HOME/compositor.lua" <<'EOF'
local binds, started = {}, nil
local function bind(keys, desc, action)
    local key = keys:match("(%w+)$")
    local mods = keys:find("ALT") and 73 or 64
    if mods == 64 then
        assert((key == "SPACE" and action == "caelestia:launcher") or
               (key == "ESCAPE" and action == "caelestia:session"))
    end
    table.insert(binds, ('{"key":"%s","modmask":%d,"description":"%s"}'):format(key, mods, desc))
end
o = { bind = bind, rebind = bind, shell_quote = function(s) return s end,
      cmd_present = function(p) return p:match("/common/omarchy.lua$") end }
hl = { dsp = {global = function(s) return s end},
       on = function(event, fn) assert(event == "hyprland.start"); started = fn end,
       exec_cmd = function(cmd) assert(cmd:match("omarchy%-shells _restore$")) end }
dofile(os.getenv("XDG_CONFIG_HOME") .. "/hypr/bindings.lua")
if #binds > 0 then started() end
print("[" .. table.concat(binds, ",") .. "]")
EOF
mkdir -p "$HOME/.local/bin" "$root/common"
ln -s "$cli" "$HOME/.local/bin/omarchy-shells"
cp "$(dirname "$cli")/../registry/common/omarchy.lua" "$root/common/"
bindings=$XDG_CONFIG_HOME/hypr/bindings.lua
echo 'require("default.hypr.omarchy")' > "$XDG_CONFIG_HOME/hypr/hyprland.lua"
echo '-- personal' > "$bindings"
cp "$bindings" "$HOME/original"
mv "$root/imported" "$HOME/imported"
ln -sfn "$root/ii" "$root/active"
echo ii > "$HOME/live"
: > "$HOME/stops"
if "$cli" doctor; then exit 1; fi
"$cli" list --json | jq -e '.[] | select(.name=="other") | .issues | any(contains("integrate"))'
if "$cli" use other; then exit 1; fi
for marker in conflict no-binds; do
  touch "$HOME/$marker"
  if "$cli" integrate; then exit 1; fi
  cmp "$bindings" "$HOME/original"
  rm "$HOME/$marker"
done
"$cli" integrate
"$cli" integrate
[[ $(grep -c omarchy-shells:managed "$bindings") == 1 && ! -s $HOME/stops ]]
"$cli" doctor
mkdir -p "$HOME/.local/lib/qt6/qml/Caelestia/Config"
touch "$HOME/.local/lib/qt6/qml/Caelestia"/{Config,Services}/qmldir
rm "$HOME/.local/lib/qt6/qml/Caelestia/Services/mockplugin.so"
ln -s /bin/true "$tmp/bin/caelestia"
cp -r "$root/other" "$root/caelestia"
echo 'LAUNCH="qs -c caelestia"' > "$root/caelestia/manifest.conf"
mkdir "$qs/caelestia"
touch "$qs/caelestia/shell.qml"
"$cli" use caelestia --no-restart
[[ ! -s $HOME/stops && $(readlink "$root/active") == "$root/ii" ]]
if "$cli" doctor; then exit 1; fi
"$cli" use ii
[[ ! -s $HOME/stops ]]
"$cli" use caelestia
"$cli" doctor
if "$cli" use badreload; then exit 1; fi
[[ $("$cli" current) == caelestia ]]
"$cli" doctor

# A new session starts natively; a locked login or a superseding action wins.
printf 'old-session\ncaelestia\n' > "$root/.bindings"
echo ii > "$HOME/live"
hyprctl -j binds | jq -e 'length == 2'
: > "$HOME/stops"
if LOCKED=true "$cli" _restore; then exit 1; fi
[[ ! -s $HOME/stops ]]
touch "$HOME/not-ready"
"$cli" _restore &
restore_pid=$!
wait_for "$root/.logs/login.log" 'Reprise : caelestia' 2
"$cli" use ii
rm "$HOME/not-ready"
if wait "$restore_pid"; then exit 1; fi
[[ ! -s $HOME/stops ]]
ln -sfn "$root/caelestia" "$root/active"
"$cli" _restore
[[ $("$cli" current) == caelestia ]]
"$cli" doctor
"$cli" use ii
"$cli" integrate --remove
cmp "$bindings" "$HOME/original"
[[ ! -e $root/.bindings ]]
echo 'OK : intégration Omarchy 4.6, raccourcis, reprise à la connexion et retrait'
