#!/usr/bin/env bash
# Exécuter uniquement sur une archive construite depuis des sources de confiance.
set -euo pipefail
archive=$(realpath "${1:?usage: bash tools/test-release.sh dist/shells-switcher-….tar.gz}")
file=${archive##*/}
name=${file%.tar.gz}
version=${name#shells-switcher-v}
version=${version%-linux-x86_64}
(cd "$(dirname "$archive")" && sha256sum --check "$file.sha256")

tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
export HOME="$tmp/home" XDG_CONFIG_HOME="$tmp/home/.config"
export XDG_STATE_HOME="$HOME/.local/state" XDG_DATA_HOME="$HOME/.local/share"
export PATH="$HOME/.local/bin:/usr/bin:/bin"
unset PREFIX OMARCHY_SHELLS_HOME LINUX_CUSTOMIZER HYPRLAND_INSTANCE_SIGNATURE WAYLAND_DISPLAY
mkdir -p "$XDG_CONFIG_HOME" "$HOME/.local/bin"
ln -s /bin/false "$HOME/.local/bin/quickshell"
tar -xzf "$archive" -C "$tmp"
cd "$tmp/$name"

for file in LICENSE README.md CONTRIBUTING.md SECURITY.md CODE_OF_CONDUCT.md \
    docs/{desktop,usage,releases}.md docs/screenshots/{systems,switch,history}.png; do
  [[ -s $file ]] || { echo "Absent de l’archive : $file" >&2; exit 1; }
done

./install.sh --dry-run
[[ ! -e "$XDG_CONFIG_HOME/omarchy" && ! -e "$HOME/.local/bin/omarchy-shells" ]]
./install.sh
echo previous > "$HOME/.local/bin/linux-customizer"
sh packaging/install-user.sh
grep -qx previous "$HOME"/.local/bin/linux-customizer.bak.*
[[ $(linux-customizer --version) == "linux-customizer $version" ]]
[[ $(omarchy-shells --version) == "$version" ]]
linux-customizer-omarchy status | jq -e '.ok and .api_version == 1'
omarchy-shells list --json | jq -e 'map(.name) | sort == ["caelestia", "ii"]'

root="$XDG_CONFIG_HOME/omarchy/shells"
menu="$XDG_CONFIG_HOME/omarchy/extensions/omarchy-menu.jsonc"
plugin="$XDG_CONFIG_HOME/omarchy/plugins/joan.shell-switcher"
jq -e . "$plugin/manifest.json" >/dev/null
[[ -s "$plugin/Panel.qml" && -s "$root/common/omarchy.lua" ]]
for path in common/keybinds.lua catalog.conf personal.lua ii/manifest.conf; do
  echo custom > "$root/$path"
done
./install.sh
for path in common/keybinds.lua catalog.conf personal.lua ii/manifest.conf; do
  [[ $(<"$root/$path") == custom ]]
done
[[ $(grep -c '>>> omarchy-shells' "$menu") == 1 ]]
./install.sh --force
cmp registry/ii/manifest.conf "$root/ii/manifest.conf"
[[ ! -d "$root/ii/ii" && $(<"$root/personal.lua") == custom ]]
./uninstall.sh
[[ ! -e "$HOME/.local/bin/omarchy-shells" && ! -e "$plugin" && -d "$root" ]]
[[ ! -e "$XDG_CONFIG_HOME/hypr" && -f "$menu" ]]
if grep -q '>>> omarchy-shells' "$menu"; then exit 1; fi
echo "OK : $name, installation, mise à jour et désinstallation isolées"
