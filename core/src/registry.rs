#[derive(Debug, Clone, Copy)]
pub struct BuiltinComponent {
    pub id: &'static str,
    pub adapter: &'static str,
    pub bins: &'static [&'static str],
    pub config_from_home: &'static [&'static str],
}

pub const BUILTINS: &[BuiltinComponent] = &[
    BuiltinComponent {
        id: "shell.bash",
        adapter: "shell.bash",
        bins: &["bash"],
        config_from_home: &[".bashrc"],
    },
    BuiltinComponent {
        id: "shell.zsh",
        adapter: "shell.zsh",
        bins: &["zsh"],
        config_from_home: &[".zshrc"],
    },
    BuiltinComponent {
        id: "shell.fish",
        adapter: "shell.fish",
        bins: &["fish"],
        config_from_home: &[".config/fish/config.fish"],
    },
    BuiltinComponent {
        id: "prompt.starship",
        adapter: "prompt.starship",
        bins: &["starship"],
        config_from_home: &[".config/starship.toml"],
    },
    BuiltinComponent {
        id: "terminal.kitty",
        adapter: "terminal.kitty",
        bins: &["kitty"],
        config_from_home: &[".config/kitty/kitty.conf"],
    },
    BuiltinComponent {
        id: "wm.hyprland",
        adapter: "wm.hyprland",
        bins: &["Hyprland", "hyprctl"],
        config_from_home: &[".config/hypr/hyprland.conf"],
    },
    BuiltinComponent {
        id: "bar.waybar",
        adapter: "bar.waybar",
        bins: &["waybar"],
        config_from_home: &[".config/waybar/config.jsonc", ".config/waybar/config"],
    },
];

pub fn adapter_has_files(adapter: &str) -> bool {
    BUILTINS.iter().any(|item| item.adapter == adapter)
}

pub fn known_adapter(adapter: &str) -> bool {
    adapter_has_files(adapter)
}

pub fn supports_merge(adapter: &str) -> bool {
    matches!(adapter, "prompt.starship" | "terminal.kitty" | "bar.waybar")
}

pub fn preview_level(_adapter: &str) -> &'static str {
    "static"
}

pub fn studio_modes(adapter: &str) -> &'static [&'static str] {
    match adapter {
        "prompt.starship" | "terminal.kitty" | "wm.hyprland" | "bar.waybar" => &["raw", "structured"],
        _ => &["raw"],
    }
}
