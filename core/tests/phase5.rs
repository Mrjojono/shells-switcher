use std::fs;

use linux_customizer::{AppPaths, Engine};

#[test]
fn theme_keeps_user_override_and_does_not_write_the_active_file() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config/kitty")).unwrap();
    let active = home.join(".config/kitty/kitty.conf");
    fs::write(&active, "background #000000\n").unwrap();

    let theme = home.join(".config/linux-customizer/themes/mocha");
    fs::create_dir_all(&theme).unwrap();
    fs::write(
        theme.join("manifest.toml"),
        r##"
schema_version = 1

[theme]
id = "mocha"
name = "Mocha"
version = "1.0.0"

[tokens.colors]
background = "#111111"
text = "#eeeeee"
primary = "#ff00aa"

[tokens.typography]
font_family = "Mono"
"##,
    )
    .unwrap();

    let profile = home.join(".config/linux-customizer/profiles/dev/configs/kitty");
    fs::create_dir_all(profile.join("../zsh")).unwrap();
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/manifest.toml"),
        r##"
schema_version = 1

[profile]
id = "dev"
name = "Dev"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "terminal.kitty"
adapter = "terminal.kitty"
presence = "enabled"

[components.configuration]
source = "configs/kitty/kitty.conf"
target = "~/.config/kitty/kitty.conf"
strategy = "replace"

[[components]]
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "configs/zsh/.zshrc"
target = "~/.zshrc"
strategy = "copy"

[[overrides]]
token = "colors.primary"
component = "terminal.kitty"
scope = "user"
value = "#00ff00"
"##,
    )
    .unwrap();
    fs::write(profile.join("../zsh/.zshrc"), "echo ok\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.apply_theme("dev", "mocha").unwrap();
    assert!(!report.writes_active_files);
    assert!(report.unsupported.iter().any(|line| line.contains("shell.zsh")));
    let generated = fs::read_to_string(
        home.join(".config/linux-customizer/profiles/dev/configs/kitty/kitty.conf"),
    )
    .unwrap();
    assert!(generated.contains("cursor #00ff00"));
    assert!(generated.contains("background #111111"));
    assert!(!generated.contains("cursor #ff00aa"));
    assert_eq!(fs::read_to_string(&active).unwrap(), "background #000000\n");
}

#[test]
fn preset_and_studio_stay_inside_the_profile() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "add_newline = true\n").unwrap();

    let profile = home.join(".config/linux-customizer/profiles/dev/configs");
    fs::create_dir_all(&profile).unwrap();
    fs::write(profile.join("starship.toml"), "add_newline = true\n").unwrap();
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/manifest.toml"),
        r#"
schema_version = 1

[profile]
id = "dev"
name = "Dev"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "prompt.starship"
adapter = "prompt.starship"
presence = "enabled"

[components.configuration]
source = "configs/starship.toml"
target = "~/.config/starship.toml"
strategy = "replace"
"#,
    )
    .unwrap();

    let preset = home.join(".config/linux-customizer/presets/compact");
    fs::create_dir_all(&preset).unwrap();
    fs::write(preset.join("starship.toml"), "add_newline = false\n").unwrap();
    fs::write(
        preset.join("manifest.toml"),
        r#"
schema_version = 1

[preset]
id = "compact"
name = "Compact"
component = "prompt.starship"
version = "1.0.0"

[preset.files]
source = "starship.toml"
target = "~/.config/starship.toml"
strategy = "replace"
"#,
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    engine.apply_preset("dev", "compact").unwrap();
    assert_eq!(
        fs::read_to_string(profile.join("starship.toml")).unwrap(),
        "add_newline = false\n"
    );
    assert_eq!(fs::read_to_string(&active).unwrap(), "add_newline = true\n");

    let view = engine.open_studio("dev", "prompt.starship").unwrap();
    assert_eq!(view.preview_level, "static");
    assert!(view.modes.contains(&"raw".to_string()));
    assert!(view.modes.contains(&"structured".to_string()));
    assert!(!view.writes_active_files);
    assert!(view.static_diff.contains("add_newline"));
}
