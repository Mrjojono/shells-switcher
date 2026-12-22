use std::fs;
use std::os::unix::fs::symlink;

use linux_customizer::{AppPaths, Engine};

fn profile_with(home: &std::path::Path, strategy: &str, source: &str) {
    let profile = home.join(".config/linux-customizer/profiles/dev/configs");
    fs::create_dir_all(&profile).unwrap();
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/manifest.toml"),
        format!(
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
strategy = "{strategy}"
"#
        ),
    )
    .unwrap();
    fs::write(profile.join("starship.toml"), source).unwrap();
}

#[test]
fn apply_requires_approval_then_restores() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let target = home.join(".config/starship.toml");
    fs::write(&target, "add_newline = true\n").unwrap();
    profile_with(home, "replace", "add_newline = false\n");
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();

    let refused = engine.apply_profile("dev", false).unwrap();
    assert!(!refused.applied);
    assert_eq!(fs::read_to_string(&target).unwrap(), "add_newline = true\n");

    let applied = engine.apply_profile("dev", true).unwrap();
    assert!(applied.applied, "{}", applied.reason);
    assert_eq!(fs::read_to_string(&target).unwrap(), "add_newline = false\n");
    let transaction_id = applied.transaction_id.expect("transaction");

    let restored = engine.restore_snapshot(&transaction_id).unwrap();
    assert!(restored.applied, "{}", restored.reason);
    assert_eq!(fs::read_to_string(&target).unwrap(), "add_newline = true\n");
    assert!(engine.list_snapshots().unwrap().is_empty());
}

#[test]
fn blocked_plan_does_not_write() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let target = home.join(".config/starship.toml");
    fs::write(&target, "add_newline = true\n").unwrap();
    profile_with(home, "merge", "add_newline = false\n");
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.apply_profile("dev", true).unwrap();
    assert!(!report.applied);
    assert!(report.plan.blocked);
    assert_eq!(fs::read_to_string(&target).unwrap(), "add_newline = true\n");
}

#[test]
fn refuses_a_symlink_that_leaves_the_home() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let target = home.join(".config/starship.toml");
    symlink("/etc/hostname", &target).unwrap();
    profile_with(home, "replace", "add_newline = false\n");
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let err = engine.apply_profile("dev", true).unwrap_err();
    assert!(err.to_string().contains("sort") || err.to_string().contains("hors"));
    assert!(fs::symlink_metadata(&target).unwrap().file_type().is_symlink());
}
