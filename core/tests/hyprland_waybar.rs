use std::fs;

use linux_customizer::{AppPaths, Engine};

#[test]
fn hyprland_validation_theme_and_keybindings() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config/hypr")).unwrap();
    let hypr = home.join(".config/hypr/hyprland.conf");
    fs::write(
        &hypr,
        r#"
general {
    gaps_in = 5
}
bind = SUPER, Q, killactive
bind = SUPER, Q, exec, kitty
"#,
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.inspect_component("wm.hyprland").unwrap();
    assert_eq!(report.validations[0].status, "valid");

    // Les deux `bind = SUPER, Q` doivent produire un conflit réel dans wm.hyprland
    let keys = engine.key_report().unwrap();
    assert!(keys
        .findings
        .iter()
        .any(|finding| finding.class == "conflit réel" && finding.combo == "super+q"));

    // Accolade non fermée -> invalide
    fs::write(&hypr, "general {\n    gaps_in = 5\n").unwrap();
    let broken = engine.inspect_component("wm.hyprland").unwrap();
    assert_eq!(broken.validations[0].status, "invalid");
}

#[test]
fn waybar_jsonc_validation_and_disjoint_merge() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config/waybar")).unwrap();
    let target = home.join(".config/waybar/config.jsonc");
    fs::write(
        &target,
        r#"{
  // barre utilisateur
  "layer": "top",
  "height": 30
}
"#,
    )
    .unwrap();

    let profile = home.join(".config/linux-customizer/profiles/omarchy-bar");
    fs::create_dir_all(profile.join("configs")).unwrap();
    fs::write(
        profile.join("configs/config.jsonc"),
        r#"{
  "position": "top",
  "spacing": 4
}
"#,
    )
    .unwrap();
    fs::write(
        profile.join("manifest.toml"),
        r#"
schema_version = 1

[profile]
id = "omarchy-bar"
name = "Omarchy Bar"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "bar.waybar"
adapter = "bar.waybar"
presence = "enabled"

[components.configuration]
source = "configs/config.jsonc"
target = "~/.config/waybar/config.jsonc"
strategy = "merge"
"#,
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let diff = engine.diff_profile("omarchy-bar").unwrap();
    assert_eq!(diff.files[0].validation.status, "valid");
    assert_eq!(diff.files[0].relation, "merged");
    assert!(!diff.blocks_apply);

    let applied = engine.apply_profile("omarchy-bar", true).unwrap();
    assert!(applied.applied);
    let merged = fs::read_to_string(&target).unwrap();
    assert!(merged.contains("\"layer\": \"top\""));
    assert!(merged.contains("\"spacing\": 4"));
}
