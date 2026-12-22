# Shells Switcher

[Français](../README.md) · [Contribute](../CONTRIBUTING.md) · [Discussions](https://github.com/Mrjojono/shells-switcher/discussions)

Switch between the native Omarchy desktop and Caelestia without logging out.
The local web UI also previews, applies and restores Linux configuration profiles.
Changing a profile **does not** switch the desktop.

![Desktop and profile cards in the French local UI, using demo data](screenshots/systems.png)

This is an independent project in pre-release. The desktop integration targets
Omarchy 4.6.1 on Hyprland. Use a test session for your first switch.

## Install from source

You need Bash, Git, jq, pacman, GNU coreutils, util-linux, Quickshell (`qs` and
`quickshell`), stable Rust, Cargo and a C compiler. Python 3 enables the menu entry.
Run as your regular user. Installation does not switch desktops.

```bash
git clone https://github.com/Mrjojono/shells-switcher.git
cd shells-switcher
./install.sh --dry-run
./install.sh
sh packaging/install-user.sh
export PATH="$HOME/.local/bin:$PATH"
omarchy-shells integrate
omarchy-shells doctor
linux-customizer ui
```

`integrate` backs up `~/.config/hypr/bindings.lua`, adds a managed line and
reloads Hyprland. It enables **Super+Alt+Shift+S** to choose a desktop and
**Super+Alt+Shift+N** to switch immediately. On login the switcher waits for
the native desktop before trying to restore your last selection.

## First switch

Open the localhost URL printed by `linux-customizer ui`. In **Systèmes**,
**Actif** identifies the visible desktop. The `ii` identifier refers to the
native Omarchy shell, not a separate Illogical Impulse installation.

The registry ships adapters, not the desktops. Follow the
[Caelestia installation instructions](https://github.com/caelestia-dots/shell)
for its CLI, QML plugins and other dependencies. **Revérifier** checks the
installation. **Activer** asks for confirmation. Only run trusted QML:
it executes with your user permissions.

![Desktop activation confirmation](screenshots/switch.png)

## Recovery and removal

Run `omarchy-shells use ii` to return to Omarchy. If the bar is gone, try
**Ctrl+Alt+F2**, sign in and run `omarchy restart shell`. Automatic recovery
monitors early process exits for 30 seconds, not frozen desktops.

Use `omarchy-shells integrate --remove` to remove the managed hook or
`./uninstall.sh --dry-run` followed by `./uninstall.sh` to remove the desktop
switcher. This keeps the profile tools, registry and backups.
