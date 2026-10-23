-- Préférences personnelles, indépendantes du shell.
--
-- Chargé AVANT le fragment variables.lua de la variante active : ce qui est
-- défini ici s'applique partout, et une variante peut le surcharger si besoin.
-- C'est ici que vivent les choix d'applications (elles ne dépendent pas du
-- shell), pas dans les variantes.

-- Gestionnaire de fichiers : Nautilus plutôt que le défaut Dolphin.
fileManager = "~/.config/hypr/hyprland/scripts/launch_first_available.sh 'nautilus' 'dolphin' 'nemo' 'thunar' 'kitty -1 fish -c yazi'"
