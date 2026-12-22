use std::fs;

use linux_customizer::{AppPaths, Engine};
use sha2::{Digest, Sha256};

fn write_plugin(dir: &std::path::Path, id: &str, wat_source: &str) -> std::path::PathBuf {
    let plugin_dir = dir.join(id);
    fs::create_dir_all(&plugin_dir).unwrap();
    let wasm = wat::parse_str(wat_source).unwrap();
    let sha = format!("{:x}", Sha256::digest(&wasm));
    fs::write(plugin_dir.join("plugin.wasm"), &wasm).unwrap();
    let manifest = plugin_dir.join("manifest.toml");
    fs::write(
        &manifest,
        format!(
            r#"
schema_version = 1

[plugin]
id = "{id}"
name = "Plugin {id}"
version = "0.1.0"
api = "1"

[plugin.artifact]
path = "plugin.wasm"
sha256 = "{sha}"

[[plugin.capabilities]]
name = "validate-config"
"#
        ),
    )
    .unwrap();
    manifest
}

#[test]
fn sandboxed_wasm_plugin_runs_when_granted_and_returns_exit_code() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let manifest = write_plugin(
        dir.path(),
        "pure.validator",
        r#"(module (func (export "validate") (result i32) (i32.const 0)))"#,
    );

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    engine.register_plugin(&manifest).unwrap();
    let target = home.join("untouched.txt");

    // Sans octroi : refusé avant instanciation
    let denied = engine
        .call_plugin("pure.validator", "validate-config", &target)
        .unwrap();
    assert!(!denied.granted);
    assert!(!denied.executed);

    // Après octroi explicite : exécuté en bac à sable pur Rust
    engine
        .grant_plugin("pure.validator", "validate-config")
        .unwrap();
    let ok = engine
        .call_plugin("pure.validator", "validate-config", &target)
        .unwrap();
    assert!(ok.granted);
    assert!(ok.executed);
    assert_eq!(ok.exit_code, Some(0));
    assert!(!ok.writes_active_files);
    assert!(!target.exists());
}

#[test]
fn wasm_plugin_importing_wasi_filesystem_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let manifest = write_plugin(
        dir.path(),
        "fs.escape",
        r#"
        (module
          (import "wasi_snapshot_preview1" "fd_write" (func $fd_write (param i32 i32 i32 i32) (result i32)))
          (func (export "validate") (result i32) (i32.const 0)))
        "#,
    );

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    engine.register_plugin(&manifest).unwrap();
    engine.grant_plugin("fs.escape", "validate-config").unwrap();
    let err = engine
        .call_plugin("fs.escape", "validate-config", &home.join("nope.txt"))
        .unwrap_err();
    assert!(err.to_string().contains("isolation WASM"));
}

#[test]
fn wasm_plugin_infinite_loop_is_stopped_by_fuel_limit() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let manifest = write_plugin(
        dir.path(),
        "cpu.bomb",
        r#"
        (module
          (func (export "validate") (result i32)
            (loop $spin (br $spin))
            (i32.const 0)))
        "#,
    );

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    engine.register_plugin(&manifest).unwrap();
    engine.grant_plugin("cpu.bomb", "validate-config").unwrap();
    let err = engine
        .call_plugin("cpu.bomb", "validate-config", &home.join("nope.txt"))
        .unwrap_err();
    assert!(err.to_string().contains("exécution WASM interrompue"));
}
