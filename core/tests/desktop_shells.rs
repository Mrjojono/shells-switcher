use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};

use linux_customizer::api::handle_request;
use linux_customizer::{AppPaths, Engine};
use tempfile::tempdir;

#[test]
fn desktop_shells_empty_when_registry_absent() {
    let dir = tempdir().unwrap();
    let paths = AppPaths::explicit(dir.path().to_path_buf());
    let engine = Engine::open(paths).unwrap();
    let list = engine.list_desktop_shells().unwrap();
    assert!(list.is_empty());
}

#[test]
fn desktop_shells_lists_variants_active_and_installed_status() {
    let dir = tempdir().unwrap();
    let shells_dir = dir.path().join(".config/omarchy/shells");
    let ii_dir = shells_dir.join("ii");
    let cae_dir = shells_dir.join("caelestia");
    fs::create_dir_all(&ii_dir).unwrap();
    fs::create_dir_all(&cae_dir).unwrap();

    fs::write(
        ii_dir.join("manifest.conf"),
        "NAME=\"ii\"\nDESC=\"Shell Omarchy — Illogical Impulse\"\nQS_CONFIG=\"ii\"\nLAUNCH=\"qs -c ii\"\n",
    )
    .unwrap();
    fs::write(
        cae_dir.join("manifest.conf"),
        "NAME=\"caelestia\"\nDESC=\"Caelestia Shell\"\nQS_CONFIG=\"caelestia\"\nLAUNCH=\"qs -c caelestia\"\n",
    )
    .unwrap();

    // A stale symlink must never produce a live badge.
    symlink(&ii_dir, shells_dir.join("active")).unwrap();
    let qs_ii = dir.path().join(".config/quickshell/ii");
    fs::create_dir_all(&qs_ii).unwrap();
    fs::write(qs_ii.join("shell.qml"), "// mock shell").unwrap();

    let paths = AppPaths::explicit(dir.path().to_path_buf());
    let engine = Engine::open(paths).unwrap();
    let list = engine.list_desktop_shells().unwrap();

    assert_eq!(list.len(), 2);
    let cae = list.iter().find(|s| s.id == "caelestia").unwrap();
    let ii = list.iter().find(|s| s.id == "ii").unwrap();

    assert!(!ii.active);
    assert!(ii.installed);
    assert_eq!(ii.launch, "qs -c ii");

    assert!(!cae.active);
    assert!(!cae.installed);
    assert_eq!(cae.description, "Caelestia Shell");
}

#[test]
fn desktop_shell_switch_requires_explicit_approval_and_valid_id() {
    let dir = tempdir().unwrap();
    let shells_dir = dir.path().join(".config/omarchy/shells");
    let ii_dir = shells_dir.join("ii");
    fs::create_dir_all(&ii_dir).unwrap();
    fs::write(
        ii_dir.join("manifest.conf"),
        "NAME=\"ii\"\nQS_CONFIG=\"ii\"\n",
    )
    .unwrap();

    let paths = AppPaths::explicit(dir.path().to_path_buf());
    let engine = Engine::open(paths).unwrap();

    // Without approve: refuses cleanly with no writes
    let report = engine.switch_desktop_shell("ii", false, true).unwrap();
    assert!(!report.applied);
    assert!(!report.writes_active_files);

    // Via API v1 without approve: returns ok: false
    let resp = handle_request(
        &engine,
        r#"{"api_version":1,"method":"desktop_shell.use","params":{"id":"ii","approve":false}}"#,
    );
    assert!(!resp.ok);

    // Rejects path traversal / shell injection IDs
    assert!(engine.switch_desktop_shell("../evil", true, true).is_err());
    assert!(engine.switch_desktop_shell("ii;rm", true, true).is_err());
}

#[test]
fn desktop_shells_supports_explicit_shell_path_for_system_shell() {
    let dir = tempdir().unwrap();
    let shells_dir = dir.path().join(".config/omarchy/shells");
    let ii_dir = shells_dir.join("ii");
    let sys_shell = dir.path().join("system-shell");
    fs::create_dir_all(&ii_dir).unwrap();
    fs::create_dir_all(&sys_shell).unwrap();
    fs::write(sys_shell.join("shell.qml"), "// omarchy default shell").unwrap();
    fs::write(
        ii_dir.join("manifest.conf"),
        format!(
            "NAME=\"Omarchy\"\nSHELL_PATH=\"{}\"\nLAUNCH=\"/usr/share/omarchy/bin/omarchy-launch-shell\"\n",
            sys_shell.display()
        ),
    )
    .unwrap();

    let paths = AppPaths::explicit(dir.path().to_path_buf());
    let engine = Engine::open(paths).unwrap();
    let list = engine.list_desktop_shells().unwrap();
    assert_eq!(list.len(), 1);
    assert!(list[0].installed);
    assert_eq!(list[0].shell_path, sys_shell.display().to_string());
}

#[test]
fn link_import_requires_approval_and_normalized_repository_and_id() {
    let dir = tempdir().unwrap();
    let engine = Engine::open(AppPaths::explicit(dir.path().into())).unwrap();
    let url = "https://github.com/example/demo";
    assert!(engine.install_desktop_shell("demo", url, false).is_err());
    for id in ["active", "common", ".", "../demo", "--force", "x;y"] {
        assert!(engine.install_desktop_shell(id, url, true).is_err());
    }
    for bad in [
        "file:///tmp/demo",
        "https://user@github.com/x/y",
        "https://github.com/a/../b",
        "https://github.com/x/y?x=1",
        "https://localhost/x/y",
    ] {
        assert!(engine.install_desktop_shell("demo", bad, true).is_err());
    }
    assert!(!dir.path().join(".config/quickshell").exists());
}

#[test]
fn imported_variant_is_not_activated_and_missing_dependencies_block_use() {
    let dir = tempdir().unwrap();
    let cli = dir.path().join(".local/bin/omarchy-shells");
    fs::create_dir_all(cli.parent().unwrap()).unwrap();
    fs::write(
        &cli,
        r#"#!/bin/sh
set -eu
case "$1" in
  install)
    test "$*" = "install --plain --name demo https://codeberg.org/team/demo"
    mkdir -p "$OMARCHY_SHELLS_HOME/demo" "$XDG_CONFIG_HOME/quickshell/demo"
    echo NAME=demo > "$OMARCHY_SHELLS_HOME/demo/manifest.conf"
    touch "$XDG_CONFIG_HOME/quickshell/demo/shell.qml" ;;
  list) echo '[{"name":"demo","active":false,"issues":["libmissing.so"]}]' ;;
  use) touch "$HOME/unexpected" ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&cli, fs::Permissions::from_mode(0o755)).unwrap();
    let engine = Engine::open(AppPaths::explicit(dir.path().into())).unwrap();
    let response = handle_request(
        &engine,
        r#"{"api_version":1,"method":"desktop_shell.install","params":{"id":"demo","url":"https://codeberg.org/team/demo","approve":true}}"#,
    );
    assert!(response.ok, "{}", response.body);
    let shell = engine.list_desktop_shells().unwrap().pop().unwrap();
    assert!(shell.installed && !shell.active);
    assert_eq!(shell.issues, ["libmissing.so"]);
    assert!(engine.switch_desktop_shell("demo", true, true).is_err());
    assert!(!dir.path().join("unexpected").exists());
}
