#!/usr/bin/env bash
# Construit l'archive localement. Seul GitHub Actions peut la publier.
set -euo pipefail
cd "$(dirname "$0")/.."

metadata=$(cargo metadata --locked --no-deps --format-version 1 --manifest-path core/Cargo.toml)
version=$(jq -er '.packages[] | select(.name == "linux-customizer") | .version' <<<"$metadata")
tag=${1-v$version}
if [[ $tag != "v$version" || ! $tag =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]; then
  echo "Tag invalide : $tag (attendu : v$version, d'après core/Cargo.toml)" >&2
  exit 1
fi

target=x86_64-unknown-linux-gnu
name="shells-switcher-$tag-linux-x86_64"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
root="$stage/$name"
cargo build --locked --release --target "$target" --manifest-path core/Cargo.toml
target_dir=$(jq -er '.target_directory' <<<"$metadata")
install -Dm755 "$target_dir/$target/release/linux-customizer" "$root/bin/linux-customizer"

# Liste explicite : pas de cache Python, de dotfiles ni de registre utilisateur.
install -Dm755 bin/omarchy-shells "$root/bin/omarchy-shells"
install -m755 install.sh uninstall.sh "$root/"
for file in packaging/install-user.sh tools/menu-extension.py surfaces/omarchy/linux-customizer-omarchy; do
  install -Dm755 "$file" "$root/$file"
done
for file in README.md LICENSE CONTRIBUTING.md CODE_OF_CONDUCT.md SECURITY.md \
    docs/{usage,releases,desktop}.md docs/screenshots/{systems,switch,history}.png \
    plugin/joan.shell-switcher/{manifest.json,Panel.qml} \
    registry/{catalog.conf,personal.lua} registry/common/*.lua registry/{caelestia,ii}/*.{conf,lua,sh}; do
  install -Dm644 "$file" "$root/$file"
done

mkdir -p dist
tar -C "$stage" --owner=0 --group=0 -czf "dist/$name.tar.gz" "$name"
cd dist
sha256sum "$name.tar.gz" > "$name.tar.gz.sha256"
echo "Archive créée : dist/$name.tar.gz"
