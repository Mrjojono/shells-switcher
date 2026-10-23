-- Raccourcis de la variante Caelestia.
--
-- Les défauts d'Omarchy (hyprland/keybinds.lua) ciblent le shell Illogical
-- Impulse : raccourcis globaux prefixés `quickshell:` et IPC via
-- `qs -c $qsConfig ipc call`. Caelestia expose les siens sous `caelestia:` et
-- une surface IPC différente (drawers, nexus, wallpaper, picker…), donc chaque
-- bind Omarchy est délié puis remplacé par son équivalent Caelestia.
--
-- NOTE : hl.unbind() supprime *tous* les binds enregistrés pour la combinaison,
-- d'où l'ordre « tous les unbind, puis tous les bind ».

local qsIpc = "qs -c $qsConfig ipc call"
local hyprScripts = "$HOME/.config/hypr/hyprland/scripts"
local qsScripts = "$HOME/.config/quickshell/$qsConfig/scripts"

--##! Unbind the Omarchy / Illogical Impulse shell binds
hl.unbind("SUPER + SUPER_L")       -- search toggle (+ fuzzel fallback)
hl.unbind("SUPER + SUPER_R")       -- search toggle (+ fuzzel fallback)
hl.unbind("SUPER_L")               -- type workspace number
hl.unbind("SUPER_R")               -- type workspace number
hl.unbind("SUPER + Tab")           -- overview
hl.unbind("SUPER + A")             -- left sidebar
hl.unbind("SUPER + ALT + A")       -- detached left sidebar
hl.unbind("SUPER + B")             -- left sidebar
hl.unbind("SUPER + O")             -- left sidebar
hl.unbind("SUPER + N")             -- right sidebar
hl.unbind("SUPER + Slash")         -- cheatsheet
hl.unbind("SUPER + K")             -- on-screen keyboard
hl.unbind("SUPER + M")             -- media controls
hl.unbind("SUPER + G")             -- widget overlay
hl.unbind("SUPER + J")             -- bar toggle
hl.unbind("CTRL + ALT + Delete")   -- session menu (+ wlogout fallback)
hl.unbind("SHIFT + SUPER + ALT + Slash") -- welcome screen
hl.unbind("XF86MonBrightnessUp")
hl.unbind("XF86MonBrightnessDown")
hl.unbind("CTRL + SUPER + T")      -- wallpaper selector (+ switchwall fallback)
hl.unbind("CTRL + SUPER + ALT + T")-- random wallpaper
hl.unbind("CTRL + SUPER + SHIFT + D") -- light/dark toggle
hl.unbind("CTRL + SUPER + R")      -- restart shell
hl.unbind("CTRL + SUPER + P")      -- cycle panel family
hl.unbind("SUPER + V")             -- clipboard overview (+ fuzzel fallback)
hl.unbind("SUPER + Period")        -- emoji overview (+ fuzzel fallback)
hl.unbind("SUPER + SHIFT + S")     -- region screenshot (+ hyprshot fallback)
hl.unbind("SUPER + SHIFT + A")     -- google lens (+ snip_to_search fallback)
hl.unbind("SUPER + SHIFT + X")     -- OCR (+ tesseract fallback)
hl.unbind("SUPER + SHIFT + T")     -- screen translate
hl.unbind("SUPER + SHIFT + R")     -- region record (+ record.sh fallback)
hl.unbind("SUPER + ALT + R")       -- region record (+ record.sh fallback)

--##! Shell: Caelestia
-- Launcher
hl.bind("SUPER + SUPER_L", hl.dsp.global("caelestia:launcher"),
    { description = "Shell: Toggle launcher" })
hl.bind("SUPER + SUPER_R", hl.dsp.global("caelestia:launcher"),
    { description = "Shell: Toggle launcher" })

-- Dashboard (Omarchy "overview")
hl.bind("SUPER + Tab", hl.dsp.global("caelestia:dashboard"),
    { description = "Shell: Toggle dashboard" })

-- Sidebar
hl.bind("SUPER + A", hl.dsp.global("caelestia:sidebar"),
    { description = "Shell: Toggle sidebar" })
hl.bind("SUPER + B", hl.dsp.global("caelestia:sidebar"),
    { description = "Shell: Toggle sidebar" })
hl.bind("SUPER + O", hl.dsp.global("caelestia:sidebar"),
    { description = "Shell: Toggle sidebar" })
hl.bind("SUPER + N", hl.dsp.global("caelestia:sidebar"),
    { description = "Shell: Toggle sidebar" })

-- Launcher + dashboard + OSD all at once
hl.bind("SUPER + G", hl.dsp.global("caelestia:showall"),
    { description = "Shell: Toggle launcher, dashboard and osd" })

-- Session menu (also replaces the wlogout fallback)
hl.bind("CTRL + ALT + Delete", hl.dsp.global("caelestia:session"),
    { description = "Shell: Toggle session menu" })

-- Settings window (Nexus)
hl.bind("SHIFT + SUPER + ALT + Slash", hl.dsp.exec_cmd(qsIpc .. " nexus open"),
    { description = "Shell: Open settings" })

--##! Shell: system
hl.bind("XF86MonBrightnessUp", hl.dsp.global("caelestia:brightnessUp"),
    { locked = true, repeating = true, description = "System: Brightness up" })
hl.bind("XF86MonBrightnessDown", hl.dsp.global("caelestia:brightnessDown"),
    { locked = true, repeating = true, description = "System: Brightness down" })

-- Wallpaper : aléatoire depuis ~/Pictures/Wallpapers
hl.bind("CTRL + SUPER + T", hl.dsp.exec_cmd("caelestia wallpaper -r"),
    { description = "Shell: Random wallpaper" })
-- Le sélecteur de wallpaper & style vit dans Nexus
hl.bind("CTRL + SUPER + ALT + T", hl.dsp.exec_cmd(qsIpc .. " nexus open"),
    { description = "Shell: Open settings (wallpaper & style)" })

-- Mode clair / sombre
hl.bind("CTRL + SUPER + SHIFT + D", hl.dsp.exec_cmd(
    "mode=$(caelestia scheme get 2>/dev/null | awk '/Mode:/ {print $2}'); " ..
    "if [ \"$mode\" = light ]; then caelestia scheme set -m dark; else caelestia scheme set -m light; fi"),
    { description = "Shell: Toggle light/dark mode" })

-- Redémarre uniquement le shell Caelestia
hl.bind("CTRL + SUPER + R", hl.dsp.exec_cmd("caelestia shell -r -d"),
    { description = "Shell: Restart Caelestia shell" })

--##! Utilities
-- Historique presse-papiers >> clipboard
hl.bind("SUPER + V", hl.dsp.exec_cmd("caelestia clipboard"),
    { description = "Utilities: Clipboard history >> clipboard" })

-- Emoji >> clipboard
hl.bind("SUPER + Period", hl.dsp.exec_cmd("caelestia emoji -p"),
    { description = "Utilities: Emoji >> clipboard" })

-- Capture d'écran gelée, sélection de zone, copie dans le presse-papiers
hl.bind("SUPER + SHIFT + S", hl.dsp.global("caelestia:screenshotFreezeClip"),
    { description = "Utilities: Screen snip" })

-- Google Lens (pas d'équivalent Caelestia, on garde le script Omarchy)
hl.bind("SUPER + SHIFT + A", hl.dsp.exec_cmd(hyprScripts .. "/snip_to_search.sh"),
    { description = "Utilities: Google Lens" })

-- OCR >> clipboard (pas d'équivalent Caelestia, fallback Omarchy)
hl.bind("SUPER + SHIFT + X", hl.dsp.exec_cmd(
    "grim -g \"$(slurp $SLURP_ARGS)\" \"/tmp/ocr_image.png\" && " ..
    "tesseract \"/tmp/ocr_image.png\" stdout -l $(tesseract --list-langs | awk 'NR>1{print $1}' | tr '\\n' '+' | sed 's/\\+$/\\n/') | wl-copy && " ..
    "rm \"/tmp/ocr_image.png\""),
    { description = "Utilities: Character recognition >> clipboard" })

-- Enregistrement d'une zone (sans son)
hl.bind("SUPER + SHIFT + R", hl.dsp.exec_cmd(qsScripts .. "/videos/record.sh"),
    { locked = true, description = "Utilities: Record region (no sound)" })
hl.bind("SUPER + ALT + R", hl.dsp.exec_cmd(qsScripts .. "/videos/record.sh"),
    { locked = true, description = "Utilities: Record region (no sound)" })
