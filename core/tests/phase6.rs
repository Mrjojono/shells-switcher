use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use linux_customizer::{api, AppPaths, Engine};

#[test]
fn unknown_api_version_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let engine = Engine::open(AppPaths::explicit(dir.path().to_path_buf())).unwrap();
    let response = api::handle_request(&engine, r#"{"api_version":2,"method":"status"}"#);
    assert!(!response.ok);
    assert!(response.body.contains("inconnue"));
    assert!(response.body.contains("\"ok\":false"));
}

#[test]
fn api_apply_without_approval_leaves_the_active_file() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "add_newline = true\n").unwrap();
    let profile = home.join(".config/linux-customizer/profiles/dev/configs");
    fs::create_dir_all(&profile).unwrap();
    fs::write(profile.join("starship.toml"), "add_newline = false\n").unwrap();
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

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let response = api::handle_request(
        &engine,
        r#"{"api_version":1,"method":"profile.apply","params":{"id":"dev","approve":false}}"#,
    );
    assert!(!response.ok);
    assert_eq!(fs::read_to_string(&active).unwrap(), "add_newline = true\n");

    let preview = api::handle_request(
        &engine,
        r#"{"api_version":1,"method":"profile.diff","params":{"id":"dev"}}"#,
    );
    assert!(preview.ok);
    assert!(preview.body.contains("add_newline"));
}

#[test]
fn omarchy_client_only_forwards_a_versioned_request() {
    let dir = tempfile::tempdir().unwrap();
    let stub_dir = dir.path().join("bin");
    fs::create_dir_all(&stub_dir).unwrap();
    let stub = stub_dir.join("linux-customizer");
    fs::write(
        &stub,
        "#!/bin/sh\ncat > \"$STUB_OUT\"\nprintf '%s\\n' \"$1\" >> \"$STUB_OUT\"\n",
    )
    .unwrap();
    fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();
    let client = concat!(env!("CARGO_MANIFEST_DIR"), "/../surfaces/omarchy/linux-customizer-omarchy");
    let output = Command::new("/bin/sh")
        .arg(client)
        .arg("preview")
        .arg("dev")
        .env("PATH", format!("/usr/bin:{}", stub_dir.display()))
        .env("STUB_OUT", dir.path().join("captured"))
        .env("LINUX_CUSTOMIZER", &stub)
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let captured = fs::read_to_string(dir.path().join("captured")).unwrap();
    assert!(captured.contains("\"api_version\":1"));
    assert!(captured.contains("\"method\":\"profile.diff\""));
    assert!(captured.contains("api"));
    assert!(!captured.contains("merge"));
}
