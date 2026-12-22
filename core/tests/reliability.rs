use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::Path;

use linux_customizer::{api, AppPaths, Engine};
use serde_json::{json, Value};

fn profile(home: &Path, id: &str, parents: &[&str], body: &str) {
    let dir = home.join(".config/linux-customizer/profiles").join(id);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("manifest.toml"),
        format!(
            r#"schema_version = 1
[profile]
id = "{id}"
name = "{id}"
version = "1.0.0"
parents = {parents:?}
[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
{body}"#
        ),
    )
    .unwrap();
}

fn fixture(home: &Path) -> Engine {
    for (id, color) in [("first", "#111111"), ("second", "#222222")] {
        profile(
            home,
            id,
            &[],
            &format!(
                r#"[[overrides]]
token = "colors.primary"
scope = "user"
value = "{color}""#
            ),
        );
    }
    profile(
        home,
        "dev",
        &["first", "second"],
        r#"[[components]]
id = "prompt.starship"
adapter = "prompt.starship"
presence = "enabled"
[components.configuration]
source = "starship.toml"
target = "~/starship.toml"
strategy = "replace"

[[components]]
id = "terminal.kitty"
adapter = "terminal.kitty"
presence = "enabled"
[components.configuration]
source = "kitty.conf"
target = "~/kitty.conf"
strategy = "replace""#,
    );
    let paths = AppPaths::explicit(home.into());
    let profile = paths.profile_dir("dev");
    fs::write(profile.join("starship.toml"), "add_newline = false\n").unwrap();
    fs::write(profile.join("kitty.conf"), "font_size 13\n").unwrap();
    fs::write(home.join("starship.toml"), "add_newline = true\n").unwrap();
    fs::write(home.join("kitty.conf"), "font_size 11\n").unwrap();
    let theme = paths.themes_dir().join("zen");
    fs::create_dir_all(&theme).unwrap();
    fs::write(
        theme.join("manifest.toml"),
        r##"schema_version = 1
[theme]
id = "zen"
name = "Zen"
version = "1.0.0"
[tokens.colors]
primary = "#ff0000"
"##,
    )
    .unwrap();
    Engine::open(paths).unwrap()
}

fn request(engine: &Engine, method: &str, params: Value) -> Value {
    let request = json!({"api_version": 1, "method": method, "params": params});
    serde_json::from_str(&api::handle_request(engine, &request.to_string()).body).unwrap()
}

fn assert_applied(home: &Path, engine: &Engine) {
    assert_eq!(
        fs::read(home.join("starship.toml")).unwrap(),
        b"add_newline = false\n"
    );
    assert_eq!(
        fs::read(home.join("kitty.conf")).unwrap(),
        b"font_size 13\n"
    );
    assert_eq!(engine.list_snapshots().unwrap().len(), 1);
}

#[test]
fn damaged_snapshot_never_partially_restores_a_batch() {
    let dir = tempfile::tempdir().unwrap();
    let engine = fixture(dir.path());
    let tx = engine
        .apply_profile("dev", true)
        .unwrap()
        .transaction_id
        .unwrap();
    let snapshot = engine
        .paths()
        .snapshots_dir()
        .join(&tx)
        .join(format!("{tx}-0"));
    let payload = snapshot.join("payload");
    let original = fs::read(&payload).unwrap();
    fs::remove_file(&payload).unwrap();
    assert!(engine.restore_snapshot(&tx).is_err());
    assert_applied(dir.path(), &engine);
    fs::write(&payload, "corrupt").unwrap();
    assert!(engine.restore_snapshot(&tx).is_err());
    assert_applied(dir.path(), &engine);
    fs::write(&payload, original).unwrap();
    fs::write(snapshot.join("kind"), "absent").unwrap();
    assert!(engine.restore_snapshot(&tx).is_err());
    assert_applied(dir.path(), &engine);
    fs::write(snapshot.join("kind"), "file").unwrap();
    assert!(engine.restore_snapshot(&tx).unwrap().applied);
}

#[test]
fn database_error_reverts_the_restoration_and_preserves_history() {
    let dir = tempfile::tempdir().unwrap();
    let engine = fixture(dir.path());
    let tx = engine
        .apply_profile("dev", true)
        .unwrap()
        .transaction_id
        .unwrap();
    let db = rusqlite::Connection::open(engine.paths().database_path()).unwrap();
    db.execute_batch(
        "CREATE TRIGGER fail_restore BEFORE UPDATE ON operation
         BEGIN SELECT RAISE(ABORT, 'simulated commit failure'); END;",
    )
    .unwrap();
    assert!(engine.restore_snapshot(&tx).is_err());
    assert_applied(dir.path(), &engine);
    db.execute_batch("DROP TRIGGER fail_restore").unwrap();
    assert!(engine.restore_snapshot(&tx).unwrap().applied);
}

#[test]
fn restore_preserves_relative_link_with_spaces_and_private_file_mode() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let engine = fixture(home);
    let kitty = home.join("kitty.conf");
    fs::rename(&kitty, home.join("old config ")).unwrap();
    symlink("old config ", &kitty).unwrap();
    let starship = home.join("starship.toml");
    fs::set_permissions(&starship, fs::Permissions::from_mode(0o600)).unwrap();
    let tx = engine
        .apply_profile("dev", true)
        .unwrap()
        .transaction_id
        .unwrap();
    assert!(!kitty.is_symlink());
    engine.restore_snapshot(&tx).unwrap();
    assert_eq!(fs::read_link(kitty).unwrap(), Path::new("old config "));
    assert_eq!(
        fs::metadata(starship).unwrap().permissions().mode() & 0o777,
        0o600
    );
}

#[test]
fn profile_approval_is_bound_to_source_and_target_even_when_paths_are_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let engine = fixture(dir.path());
    let source = engine.paths().profile_dir("dev").join("kitty.conf");
    let active = dir.path().join("kitty.conf");
    let old_plan = engine.plan_profile("dev").unwrap();
    let preview = request(&engine, "profile.diff", json!({"id":"dev"}));
    assert_eq!(preview["result"]["plan_id"], old_plan.plan_id);
    let approval = json!({"id":"dev","approve":true,"plan_id":old_plan.plan_id});
    assert_eq!(
        request(&engine, "profile.apply", json!({"id":"dev","approve":true}))["ok"],
        false
    );
    fs::write(&source, "font_size 14\n").unwrap();
    assert_eq!(
        request(&engine, "profile.apply", approval.clone())["ok"],
        false
    );
    assert!(engine.apply_plan(&old_plan, true).is_err());
    assert_eq!(fs::read(&active).unwrap(), b"font_size 11\n");
    fs::write(&source, "font_size 13\n").unwrap();
    fs::write(&active, "font_size 12\n").unwrap();
    assert_eq!(request(&engine, "profile.apply", approval)["ok"], false);
    assert!(engine.list_snapshots().unwrap().is_empty());
    assert_eq!(fs::read(&active).unwrap(), b"font_size 12\n");
    let fresh = request(&engine, "profile.plan", json!({"id":"dev"}));
    let result = request(
        &engine,
        "profile.apply",
        json!({
            "id":"dev", "approve":true, "plan_id":fresh["result"]["plan_id"]
        }),
    );
    assert_eq!(result["ok"], true, "{result}");
    assert_applied(dir.path(), &engine);
}

#[test]
fn theme_uses_parent_order_and_history_restores_created_and_replaced_files() {
    let dir = tempfile::tempdir().unwrap();
    let engine = fixture(dir.path());
    let profile = engine.paths().profile_dir("dev");
    let kitty = profile.join("kitty.conf");
    let starship = profile.join("starship.toml");
    let params = json!({"theme":"zen", "profile":"dev"});
    let before = request(&engine, "theme.plan", params.clone());
    let refused = request(
        &engine,
        "theme.apply",
        json!({
            "theme":"zen", "profile":"dev","plan_id":before["result"]["plan_id"]
        }),
    );
    assert_eq!(refused["ok"], false);
    assert_eq!(fs::read(&kitty).unwrap(), b"font_size 13\n");
    fs::remove_file(&starship).unwrap();
    let apply = |plan: Value| {
        request(
            &engine,
            "theme.apply",
            json!({
                "theme":"zen","profile":"dev","plan_id":plan["result"]["plan_id"],"approve":true
            }),
        )
    };
    assert_eq!(apply(before)["ok"], false);
    assert!(engine.list_snapshots().unwrap().is_empty());
    let result = apply(request(&engine, "theme.plan", params));
    assert_eq!(result["ok"], true, "{result}");
    assert!(fs::read_to_string(&kitty)
        .unwrap()
        .contains("cursor #222222"));
    assert!(starship.is_file());
    assert_eq!(
        fs::read(dir.path().join("kitty.conf")).unwrap(),
        b"font_size 11\n"
    );
    assert!(engine
        .apply_theme("dev", "zen")
        .unwrap()
        .transaction_id
        .is_none());
    let snapshots = engine.list_snapshots().unwrap();
    assert_eq!(snapshots.len(), 1);
    let snapshot = &snapshots[0];
    assert_eq!(snapshot.kind, "theme");
    assert_eq!(snapshot.profile_id, "dev");
    assert_eq!(snapshot.files, 2);
    assert_eq!(result["result"]["transaction_id"], snapshot.transaction_id);
    engine.restore_snapshot(&snapshot.transaction_id).unwrap();
    assert_eq!(fs::read(kitty).unwrap(), b"font_size 13\n");
    assert!(!starship.exists());
}
