use std::fs;
use std::process::Command;

use linux_customizer::{keys, AppPaths, Engine};

fn profile(home: &std::path::Path, body: &str) {
    let dir = home.join(".config/linux-customizer/profiles/dev");
    fs::create_dir_all(dir.join("configs")).unwrap();
    fs::write(dir.join("manifest.toml"), body).unwrap();
}

#[test]
fn context_choice_does_not_write_the_active_file() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "add_newline = true\n").unwrap();
    profile(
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
strategy = "replace"
"#,
    );
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/configs/starship.toml"),
        "add_newline = false\n",
    )
    .unwrap();
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    engine.create_context("work", "Work", "dev", "mocha").unwrap();
    let choice = engine.use_context("work").unwrap();
    assert!(!choice.applied);
    assert!(!choice.writes_active_files);
    assert_eq!(choice.profile, "dev");
    assert_eq!(fs::read_to_string(&active).unwrap(), "add_newline = true\n");
    let listed = engine.list_contexts().unwrap();
    assert!(listed[0].profile_exists);
    assert!(listed[0].active);

    fs::write(
        home.join(".config/linux-customizer/contexts/gone.toml"),
        "schema_version = 1\n\n[context]\nid = \"gone\"\nname = \"Gone\"\nprofile = \"absent\"\n",
    )
    .unwrap();
    let broken = engine.list_contexts().unwrap();
    let gone = broken.iter().find(|item| item.id == "gone").unwrap();
    assert!(!gone.profile_exists);
    assert!(engine.use_context("gone").is_err());
    assert!(fs::read_to_string(home.join(".local/state/linux-customizer/active-context"))
        .unwrap()
        .contains("work"));
}

#[test]
fn shortcuts_are_normalized_and_the_proposal_does_not_write() {
    let (left, known) = keys::normalize("Control+Shift+C");
    let (right, _) = keys::normalize("ctrl+shift+c");
    assert!(known);
    assert_eq!(left, right);
    let report = keys::report();
    assert!(report
        .findings
        .iter()
        .any(|item| item.class == "conflit potentiel" && item.combo == "ctrl+shift+c"));
    assert!(!report.writes_active_files);
    assert!(!report.proposal.is_empty());
}

#[test]
fn missing_required_dependency_blocks_apply() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "keep\n").unwrap();
    profile(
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
strategy = "replace"

[[components.dependencies]]
id = "tool.missing"
kind = "required"
"#,
    );
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/configs/starship.toml"),
        "changed\n",
    )
    .unwrap();
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.dependency_report("dev").unwrap();
    assert!(report.blocks_apply);
    assert!(report.entries[0].instruction.contains("missing") || report.entries[0].instruction.contains("gestionnaire"));
    assert!(!report.entries[0].instruction.contains("sudo"));
    let applied = engine.apply_profile("dev", true).unwrap();
    assert!(!applied.applied);
    assert_eq!(fs::read_to_string(&active).unwrap(), "keep\n");
}

#[test]
fn pull_updates_the_profile_copy_only() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let repo = dir.path().join("repo");
    fs::create_dir_all(repo.join("configs")).unwrap();
    fs::write(repo.join("configs/starship.toml"), "remote\n").unwrap();
    fs::write(repo.join("configs/extra.toml"), "added\n").unwrap();
    git(&repo, &["init"]);
    git(&repo, &["add", "."]);
    git(&repo, &["commit", "-m", "initial"]);

    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "active\n").unwrap();
    let manifest = format!(
        r#"
schema_version = 1

[profile]
id = "dev"
name = "Dev"
version = "1.0.0"

[profile.provenance]
kind = "git"
url = "{}"
revision = ""
imported_at = "2026-01-01T00:00:00Z"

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
        repo.display()
    );
    profile(home, &manifest);
    let local = home.join(".config/linux-customizer/profiles/dev/configs/starship.toml");
    fs::write(&local, "local\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let review = engine.pull_review("dev").unwrap();
    assert!(review.files.iter().any(|file| file.relation == "conflit"));
    assert!(!review.writes_active_files);
    assert!(review.active_note.contains("n'est pas modifié"));
    let refused = engine.pull_accept("dev", true).unwrap();
    assert!(!refused.updated);
    assert_eq!(fs::read_to_string(&local).unwrap(), "local\n");

    fs::write(&local, "remote\n").unwrap();
    let accepted = engine.pull_accept("dev", false).unwrap();
    assert!(!accepted.updated);
    assert!(!home
        .join(".config/linux-customizer/profiles/dev/configs/extra.toml")
        .exists());
    let accepted = engine.pull_accept("dev", true).unwrap();
    assert!(accepted.updated);
    assert_eq!(
        fs::read_to_string(home.join(".config/linux-customizer/profiles/dev/configs/extra.toml")).unwrap(),
        "added\n"
    );
    assert_eq!(fs::read_to_string(&active).unwrap(), "active\n");
}

#[test]
fn declared_plugin_capability_does_not_write() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let plugin = home.join("plugin");
    fs::create_dir_all(&plugin).unwrap();
    fs::write(
        plugin.join("manifest.toml"),
        r#"
schema_version = 1

[plugin]
id = "example.shells"
name = "Example"
version = "0.1.0"
api = "1"

[plugin.artifact]
path = "plugin.wasm"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[[plugin.capabilities]]
name = "write-file"
"#,
    )
    .unwrap();
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    engine.register_plugin(&plugin.join("manifest.toml")).unwrap();
    let target = home.join("proof.txt");
    let denied = engine.call_plugin("example.shells", "write-file", &target).unwrap();
    assert!(!denied.granted);
    assert!(!denied.executed);
    assert!(!target.exists());

    engine.grant_plugin("example.shells", "write-file").unwrap();
    let still = engine.call_plugin("example.shells", "write-file", &target).unwrap();
    assert!(still.granted);
    assert!(!still.executed);
    assert!(!target.exists());
}

fn git(dir: &std::path::Path, args: &[&str]) {
    let status = Command::new("git")
        .current_dir(dir)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.com")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.com")
        .status()
        .unwrap();
    assert!(status.success());
}
