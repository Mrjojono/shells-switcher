#!/usr/bin/env python3
"""Ajoute/retire l'entrée « Desktop Shell » dans le menu d'Omarchy.

Le menu est un fichier JSONC unique (~/.config/omarchy/extensions/omarchy-menu.jsonc).
On insère un bloc délimité par des marqueurs juste après l'accolade ouvrante,
puis on valide le résultat en retirant commentaires et virgules finales avant
de le passer à json.loads. En cas d'échec, le fichier d'origine est restauré.
"""

from __future__ import annotations

import json
import re
import shutil
import sys
import time
from pathlib import Path

BEGIN = "  // >>> omarchy-shells (géré automatiquement — ne pas éditer)"
END = "  // <<< omarchy-shells"

BLOCK = f"""{BEGIN}
  "style.shells": {{"icon":"\\uf013","label":"Desktop Shell"}},
  "style.shells.switch": {{"icon":"\\uf061","label":"Changer de shell…","description":"Caelestia, Omarchy/II, …","action":"omarchy-launch-floating-terminal-with-presentation \\"$HOME/.local/bin/omarchy-shells choose\\""}},
  "style.shells.next": {{"icon":"\\uf021","label":"Shell suivant","action":"setsid -f \\"$HOME/.local/bin/omarchy-shells\\" next"}},
  "style.shells.doctor": {{"icon":"\\uf0ad","label":"Diagnostic des shells","action":"omarchy-launch-floating-terminal-with-presentation \\"$HOME/.local/bin/omarchy-shells doctor; read -k 1\\""}},
{END}"""


def strip_jsonc(text: str) -> str:
    """Retire commentaires // et /* */ (hors chaînes) puis les virgules finales."""
    out: list[str] = []
    i, n = 0, len(text)
    in_string = False
    escaped = False
    while i < n:
        ch = text[i]
        nxt = text[i + 1] if i + 1 < n else ""

        if in_string:
            out.append(ch)
            if escaped:
                escaped = False
            elif ch == "\\":
                escaped = True
            elif ch == '"':
                in_string = False
            i += 1
            continue

        if ch == '"':
            in_string = True
            out.append(ch)
            i += 1
            continue

        if ch == "/" and nxt == "/":
            while i < n and text[i] != "\n":
                i += 1
            continue

        if ch == "/" and nxt == "*":
            i += 2
            while i + 1 < n and not (text[i] == "*" and text[i + 1] == "/"):
                i += 1
            i += 2
            continue

        out.append(ch)
        i += 1

    return re.sub(r",(\s*[}\]])", r"\1", "".join(out))


def validate(text: str, require_shells: bool = True) -> list[str]:
    data = json.loads(strip_jsonc(text))
    if not isinstance(data, dict):
        raise ValueError("la racine du menu n'est pas un objet")
    if require_shells and "style.shells" not in data:
        raise ValueError("entrée style.shells absente")
    return list(data.keys())


def backup(path: Path) -> Path:
    base = path.with_suffix(path.suffix + f".bak.{int(time.time())}")
    dst = base
    n = 1
    while dst.exists():  # deux bascules dans la même seconde
        dst = base.with_name(base.name + f"-{n}")
        n += 1
    shutil.copy2(path, dst)
    return dst


def remove_block(text: str) -> str:
    pattern = re.compile(re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n?", re.S)
    return pattern.sub("", text)


def insert_block(text: str) -> str:
    if BEGIN in text:
        text = remove_block(text)
    brace = text.find("{")
    if brace == -1:
        raise ValueError("accolade ouvrante introuvable")
    suffix = text[brace + 1 :]
    # Le bloc est inséré sur sa propre ligne. On n'ajoute un saut final que si
    # la suite ne commence pas déjà par un, sinon on crée une ligne vide que
    # le retrait ne saurait pas distinguer d'une ligne voulue par l'utilisateur.
    trail = "" if suffix.startswith("\n") else "\n"
    return text[: brace + 1] + "\n" + BLOCK + trail + suffix


def main() -> int:
    action = sys.argv[1] if len(sys.argv) > 1 else "install"
    dry_run = "--dry-run" in sys.argv
    path = Path(
        sys.argv[2]
        if len(sys.argv) > 2 and not sys.argv[2].startswith("-")
        else Path.home() / ".config/omarchy/extensions/omarchy-menu.jsonc"
    )

    if action not in {"install", "uninstall"}:
        print("usage: menu-extension.py [install|uninstall] [fichier] [--dry-run]", file=sys.stderr)
        return 2

    if not path.exists():
        if action == "uninstall":
            print(f"{path} absent — rien à faire")
            return 0
        original = "{\n}\n"
        print(f"{path} absent — création")
    else:
        original = path.read_text(encoding="utf-8")

    if action == "uninstall":
        if BEGIN not in original:
            print("bloc omarchy-shells absent — rien à faire")
            return 0
        updated = remove_block(original)
        try:
            keys = validate(updated, require_shells=False)
        except Exception as exc:  # noqa: BLE001
            print(f"validation JSONC échouée ({exc}) — fichier laissé intact", file=sys.stderr)
            return 1
        if path.exists():
            saved = backup(path)
            print(f"sauvegarde → {saved}")
        path.write_text(updated, encoding="utf-8")
        print(f"uninstall: {path} ({len(keys)} clés, JSONC valide)")
        return 0

    updated = insert_block(original)
    if updated == original:
        print("déjà à jour — aucune écriture")
        return 0

    try:
        keys = validate(updated)
    except Exception as exc:  # noqa: BLE001
        print(f"validation JSONC échouée ({exc}) — fichier laissé intact", file=sys.stderr)
        return 1

    if dry_run:
        print(BLOCK)
        print(f"--- JSONC valide après insertion ({len(keys)} clés) — aucune écriture (--dry-run) ---")
        return 0

    if path.exists():
        saved = backup(path)
        print(f"sauvegarde → {saved}")
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(updated, encoding="utf-8")
    print(f"{action}: {path} ({len(keys)} clés, JSONC valide)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
