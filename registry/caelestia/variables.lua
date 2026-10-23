-- Variables Hyprland propres à Caelestia.
--
-- qsConfig est ce que `hyprland/execs.lua` utilise pour lancer le shell au
-- démarrage de session (`qs -c $qsConfig`), et ce que les binds par défaut
-- interpolent dans `qs -c $qsConfig ipc call ...`.

hl.env("qsConfig", "caelestia")

-- Caelestia n'a pas de settings.qml : son panneau de réglages est Nexus.
settingsApp = "qs -c $qsConfig ipc call nexus open"
