-- Omarchy 4.6 : chargé après les raccourcis natifs, depuis hypr/bindings.lua.
-- Ne jamais exécuter ici les anciens fragments Lua ni ceux d'un dépôt importé.
local home = os.getenv("HOME")
local config = os.getenv("XDG_CONFIG_HOME") or (home .. "/.config")
local root = config .. "/omarchy/shells"
local cli = o.shell_quote(home .. "/.local/bin/omarchy-shells")

o.bind("SUPER + ALT + SHIFT + S", "Shell: Changer de shell",
    "omarchy-launch-floating-terminal-with-presentation " .. o.shell_quote(cli .. " choose"))
o.bind("SUPER + ALT + SHIFT + N", "Shell: Variante suivante", cli .. " next")

-- Un démarrage commence toujours avec les touches du bureau natif.
-- Une ancienne session (ou une restauration refusée) ne doit pas les détourner.
local state = io.open(root .. "/.bindings", "r")
if state then
    local session, variant = state:read("*l", "*l")
    state:close()
    if session and session == os.getenv("HYPRLAND_INSTANCE_SIGNATURE") and variant == "caelestia" then
        o.rebind("SUPER + SPACE", "Caelestia: Launcher", hl.dsp.global("caelestia:launcher"))
        o.rebind("SUPER + ESCAPE", "Caelestia: Session", hl.dsp.global("caelestia:session"))
    end
end

-- Le lanceur natif reste responsable de l'ouverture de session.
hl.on("hyprland.start", function()
    hl.exec_cmd(cli .. " _restore")
end)
