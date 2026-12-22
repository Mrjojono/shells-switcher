#!/bin/sh
# Installation utilisateur locale de linux-customizer.
# Aucun privilège root requis. Fonctionne avec ou sans Omarchy.
set -eu

repo_root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
prefix=${PREFIX:-"${HOME}/.local"}
bindir="${prefix}/bin"

if [ -f "${repo_root}/core/Cargo.toml" ]; then
  cargo build --release --locked --manifest-path "${repo_root}/core/Cargo.toml"
  target_dir=${CARGO_TARGET_DIR:-"${repo_root}/core/target"}
  binary="${target_dir}/release/linux-customizer"
else
  # L'archive GitHub contient le binaire testé, sans les sources Rust.
  binary="${repo_root}/bin/linux-customizer"
fi

if [ ! -x "${binary}" ]; then
  echo "binaire introuvable : ${binary}" >&2
  exit 1
fi

mkdir -p "${bindir}"

install_tool() {
  dest="${bindir}/${1##*/}"
  if [ -f "$dest" ] && ! cmp -s "$1" "$dest"; then
    backup=$(mktemp "$dest.bak.XXXXXXXX")
    cp -p "$dest" "$backup"
    printf 'sauvegarde : %s\n' "$backup"
  fi
  install -m 0755 "$1" "$dest"
}

install_tool "${binary}"

if [ -f "${repo_root}/surfaces/omarchy/linux-customizer-omarchy" ]; then
  install_tool "${repo_root}/surfaces/omarchy/linux-customizer-omarchy"
fi

printf 'installé dans %s\n' "${bindir}"
case ":${PATH}:" in
  *":${bindir}:"*) ;;
  *) printf 'ajoutez %s à votre PATH si nécessaire.\n' "${bindir}" ;;
esac
