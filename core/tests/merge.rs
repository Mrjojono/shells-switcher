use std::fs;

use linux_customizer::{AppPaths, Engine};

fn write_profile(home: &std::path::Path, manifest: &str) {
    let dir = home.join(".config/linux-customizer/profiles/dev");
    fs::create_dir_all(dir.join("configs")).unwrap();
    fs::write(dir.join("manifest.toml"), manifest).unwrap();
}

#[test]
fn starship_disjoint_merge_applies_and_restores() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let target = home.join(".config/starship.toml");
    fs::write(&target, "add_newline = true\n\n[git_branch]\nsymbol = \"git \"\n").unwrap();

    write_profile(
        home,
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
strategy = "merge"
"#,
    );
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/configs/starship.toml"),
        "[character]\nsuccess_symbol = \"[>](green)\"\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let diff = engine.diff_profile("dev").unwrap();
    assert_eq!(diff.files[0].relation, "merged");
    assert!(!diff.blocks_apply);

    let applied = engine.apply_profile("dev", true).unwrap();
    assert!(applied.applied, "{}", applied.reason);
    let content = fs::read_to_string(&target).unwrap();
    assert!(content.contains("add_newline = true"));
    assert!(content.contains("[git_branch]"));
    assert!(content.contains("[character]"));
    assert!(content.contains("success_symbol"));

    let tx = applied.transaction_id.unwrap();
    let restored = engine.restore_snapshot(&tx).unwrap();
    assert!(restored.applied);
    assert!(!fs::read_to_string(&target).unwrap().contains("[character]"));
}

#[test]
fn kitty_merge_appends_new_keys_and_blocks_conflicts() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config/kitty")).unwrap();
    let target = home.join(".config/kitty/kitty.conf");
    fs::write(&target, "# user config\nfont_size 11\n").unwrap();

    write_profile(
        home,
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
id = "terminal.kitty"
adapter = "terminal.kitty"
presence = "enabled"

[components.configuration]
source = "configs/kitty.conf"
target = "~/.config/kitty/kitty.conf"
strategy = "merge"
"#,
    );
    let source = home.join(".config/linux-customizer/profiles/dev/configs/kitty.conf");
    fs::write(&source, "background #111111\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let applied = engine.apply_profile("dev", true).unwrap();
    assert!(applied.applied, "{}", applied.reason);
    let merged = fs::read_to_string(&target).unwrap();
    assert!(merged.contains("# user config"));
    assert!(merged.contains("font_size 11"));
    assert!(merged.contains("background #111111"));

    // Conflit explicite sur font_size -> bloqué
    fs::write(&source, "font_size 14\n").unwrap();
    let conflict = engine.apply_profile("dev", true).unwrap();
    assert!(!conflict.applied);
    assert!(conflict.plan.blocked);
    assert!(fs::read_to_string(&target).unwrap().contains("font_size 11"));
}

#[test]
fn shell_merge_stays_blocked() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let target = home.join(".zshrc");
    fs::write(&target, "export A=1\n").unwrap();

    write_profile(
        home,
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
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "configs/.zshrc"
target = "~/.zshrc"
strategy = "merge"
"#,
    );
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/configs/.zshrc"),
        "export B=2\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let diff = engine.diff_profile("dev").unwrap();
    assert_eq!(diff.files[0].relation, "merge_conflict");
    assert!(diff.blocks_apply);
    let applied = engine.apply_profile("dev", true).unwrap();
    assert!(!applied.applied);
    assert_eq!(fs::read_to_string(&target).unwrap(), "export A=1\n");
}
