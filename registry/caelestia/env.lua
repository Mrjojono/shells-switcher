-- Variables d'environnement propres à Caelestia.
--
-- Chargé par Hyprland via custom/env.lua (shim généré). Doit rester
-- synchronisé avec env.sh, qui porte les mêmes variables pour le lancement
-- d'un shell hors session Hyprland (`omarchy-shells use`).

local home_dir = os.getenv("HOME")

-- Où le shell Caelestia trouve ses données runtime (version, assets).
hl.env("CAELESTIA_LIB_DIR", home_dir .. "/.local/lib/caelestia")

-- Où vit le module QML Caelestia.Config / Caelestia.Services.
-- Qt6 ne regarde pas dans ~/.local par défaut : sans ça, le shell meurt avec
-- « module "Caelestia.Config" is not installed ».
hl.env("QML2_IMPORT_PATH", home_dir .. "/.local/lib/qt6/qml")
hl.env("QML_IMPORT_PATH", home_dir .. "/.local/lib/qt6/qml")
