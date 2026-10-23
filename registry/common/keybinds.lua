-- Raccourcis indépendants du shell actif.
--
-- Ce fichier est chargé par le shim généré (custom/keybinds.lua), donc il
-- survit aux changements de variante. C'est le seul point d'entrée qui marche
-- aussi bien sous Caelestia que sous le shell Omarchy.

-- Changer de shell : ouvre un terminal flottant avec le sélecteur.
-- SUPER + ALT + SHIFT + S (vérifié libre au moment de l'installation)
hl.bind("SUPER + ALT + SHIFT + S",
    hl.dsp.exec_cmd("omarchy-launch-floating-terminal-with-presentation \"$HOME/.local/bin/omarchy-shells choose\""),
    { description = "Shell: Changer de shell" })

-- Variante suivante, sans menu (utile pour tester en boucle).
hl.bind("SUPER + ALT + SHIFT + N",
    hl.dsp.exec_cmd("setsid -f \"$HOME/.local/bin/omarchy-shells\" next"),
    { description = "Shell: Variante suivante" })
