-- Daemons / filet de sécurité de Caelestia.
--
-- hyprland/execs.lua lance déjà `qs -c $qsConfig` au démarrage de session.
-- Ce handler ne fait rien si le shell est vivant ; il le relance sinon.

hl.on("hyprland.start", function()
    -- Les crochets dans le motif empêchent pgrep de matcher ce shell-ci.
    hl.exec_cmd("sleep 3; pgrep -f '[q]s -c caelestia' >/dev/null || caelestia shell -d")
end)
