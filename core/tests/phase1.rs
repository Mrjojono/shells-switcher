use std::fs;

use linux_customizer::{AppPaths, Engine};

fn engine() -> (tempfile::TempDir, Engine) {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::explicit(dir.path().to_path_buf());
    let engine = Engine::open(paths).unwrap();
    (dir, engine)
}

#[test]
fn phase1_does_not_write_active_config() {
    let (dir, engine) = engine();
    let zshrc = dir.path().join(".zshrc");
    fs::write(&zshrc, "# original\n").unwrap();
    let before = fs::read(&zshrc).unwrap();
    engine
        .create_profile("base", "Base", None)
        .unwrap();
    engine
        .create_profile("developer", "Developer", Some("base"))
        .unwrap();
    let resolved = engine.resolve_profile("developer").unwrap();
    assert_eq!(resolved.chain, vec!["base".to_string(), "developer".to_string()]);
    assert_eq!(fs::read(&zshrc).unwrap(), before);
    assert!(!dir
        .path()
        .join(".config/linux-customizer/profiles/developer/configs")
        .exists());
}

#[test]
fn child_keeps_unlisted_parent_component_and_can_disable_it() {
    let (dir, engine) = engine();
    write_profile(
        &dir,
        "base",
        r#"
schema_version = 1

[profile]
id = "base"
name = "Base"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "shell.bash"
adapter = "shell.bash"
presence = "enabled"

[components.configuration]
source = "configs/bash/.bashrc"
target = "~/.bashrc"
strategy = "copy"

[[components]]
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "configs/zsh/.zshrc"
target = "~/.zshrc"
strategy = "symlink"
"#,
    );
    write_profile(
        &dir,
        "developer",
        r#"
schema_version = 1

[profile]
id = "developer"
name = "Developer"
version = "1.0.0"

[profile.parent]
id = "base"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "shell.zsh"
adapter = "shell.zsh"
presence = "disabled"
"#,
    );
    let kept = engine.resolve_profile("base").unwrap();
    assert_eq!(kept.desired.len(), 2);

    let child = engine.resolve_profile("developer").unwrap();
    assert_eq!(child.desired.len(), 1);
    assert_eq!(child.desired[0].id, "shell.bash");
    let zsh = child
        .components
        .iter()
        .find(|component| component.id == "shell.zsh")
        .unwrap();
    assert_eq!(zsh.presence, "disabled");
    assert_eq!(zsh.defined_in, "developer");
}

#[test]
fn refuses_unknown_key_cycle_and_escape() {
    let (dir, engine) = engine();
    write_profile(
        &dir,
        "bad",
        r#"
schema_version = 1
surprise = true

[profile]
id = "bad"
name = "Bad"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64"]
"#,
    );
    let listed = engine.list_profiles().unwrap();
    assert!(listed[0].error.as_ref().unwrap().contains("surprise") || listed[0].error.is_some());

    write_profile(
        &dir,
        "loop",
        r#"
schema_version = 1

[profile]
id = "loop"
name = "Loop"
version = "1.0.0"

[profile.parent]
id = "loop"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
"#,
    );
    assert!(engine.resolve_profile("loop").is_err());

    write_profile(
        &dir,
        "escape",
        r#"
schema_version = 1

[profile]
id = "escape"
name = "Escape"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "../secret"
target = "~/.zshrc"
strategy = "copy"
"#,
    );
    assert!(engine.inspect_profile("escape").is_err());
}

#[test]
fn missing_parent_is_reported() {
    let (dir, _engine) = engine();
    write_profile(
        &dir,
        "child",
        r#"
schema_version = 1

[profile]
id = "child"
name = "Child"
version = "1.0.0"

[profile.parent]
id = "absent"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
"#,
    );
    let engine = Engine::open(AppPaths::explicit(dir.path().to_path_buf())).unwrap();
    let err = engine.resolve_profile("child").unwrap_err();
    assert!(err.to_string().contains("absent"));
}

fn write_profile(dir: &tempfile::TempDir, id: &str, body: &str) {
    let path = dir
        .path()
        .join(".config/linux-customizer/profiles")
        .join(id);
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("manifest.toml"), body.trim_start()).unwrap();
}
