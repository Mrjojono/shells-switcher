use std::fs;

use linux_customizer::{AppPaths, Engine};

#[test]
fn diff_reports_changes_and_does_not_write_the_target() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let target = home.join(".config/starship.toml");
    fs::write(&target, "add_newline = true\n").unwrap();
    let before = fs::read(&target).unwrap();

    let profile = home.join(".config/linux-customizer/profiles/dev");
    fs::create_dir_all(profile.join("configs")).unwrap();
    fs::write(
        profile.join("manifest.toml"),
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
    fs::write(profile.join("configs/starship.toml"), "add_newline = false\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let diff = engine.diff_profile("dev").unwrap();
    assert_eq!(diff.files.len(), 1);
    assert_eq!(diff.files[0].relation, "differs");
    assert!(diff.files[0].review_required);
    assert!(!diff.files[0].blocks_apply);
    assert!(diff.files[0].unified_diff.contains("add_newline"));
    assert_eq!(diff.files[0].validation.status, "valid");
    assert!(!diff.writes_active_files);
    assert_eq!(fs::read(&target).unwrap(), before);
}

#[test]
fn invalid_toml_and_merge_conflict_block_apply() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    fs::write(home.join(".config/starship.toml"), "add_newline = true\n").unwrap();
    let profile = home.join(".config/linux-customizer/profiles/dev");
    fs::create_dir_all(profile.join("configs")).unwrap();
    fs::write(
        profile.join("manifest.toml"),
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
    )
    .unwrap();
    fs::write(profile.join("configs/starship.toml"), "add_newline = [\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let diff = engine.diff_profile("dev").unwrap();
    assert_eq!(diff.files[0].relation, "merge_conflict");
    assert_eq!(diff.files[0].validation.status, "invalid");
    assert!(diff.files[0].blocks_apply);
    assert!(diff.blocks_apply);
}

#[test]
fn bash_syntax_check_rejects_a_broken_file() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let bashrc = home.join(".bashrc");
    fs::write(&bashrc, "if then\n").unwrap();
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.inspect_component("shell.bash").unwrap();
    if report.executable.is_empty() {
        assert_eq!(report.validations[0].status, "unverified");
    } else {
        assert_eq!(report.validations[0].status, "invalid");
    }
    assert_eq!(fs::read_to_string(&bashrc).unwrap(), "if then\n");
}
