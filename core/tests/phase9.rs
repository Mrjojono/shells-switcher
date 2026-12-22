use std::fs;
use std::process::Command;

use linux_customizer::{AppPaths, Engine};

fn write_profile(home: &std::path::Path, id: &str, manifest: &str) {
    let dir = home.join(".config/linux-customizer/profiles").join(id);
    fs::create_dir_all(dir.join("configs")).unwrap();
    fs::write(dir.join("manifest.toml"), manifest).unwrap();
}

#[test]
fn multiple_inheritance_merges_parents_in_order_and_rejects_cycles() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();

    write_profile(
        home,
        "common",
        r#"
schema_version = 1

[profile]
id = "common"
name = "Common"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "shell.bash"
adapter = "shell.bash"
presence = "enabled"

[components.configuration]
source = "configs/.bashrc"
target = "~/.bashrc"
strategy = "copy"
"#,
    );

    write_profile(
        home,
        "prompt-base",
        r#"
schema_version = 1

[profile]
id = "prompt-base"
name = "Prompt"
version = "1.0.0"
parents = ["common"]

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

    write_profile(
        home,
        "term-base",
        r#"
schema_version = 1

[profile]
id = "term-base"
name = "Term"
version = "1.0.0"
parents = ["common"]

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
strategy = "replace"
"#,
    );

    write_profile(
        home,
        "workstation",
        r#"
schema_version = 1

[profile]
id = "workstation"
name = "Workstation"
version = "1.0.0"
parents = ["prompt-base", "term-base"]

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
"#,
    );

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let resolved = engine.resolve_profile("workstation").unwrap();
    assert_eq!(
        resolved.chain,
        vec!["common", "prompt-base", "term-base", "workstation"]
    );
    let ids: Vec<&str> = resolved.desired.iter().map(|item| item.id.as_str()).collect();
    assert!(ids.contains(&"shell.bash"));
    assert!(ids.contains(&"prompt.starship"));
    assert!(ids.contains(&"terminal.kitty"));

    // Cycle via parents
    write_profile(
        home,
        "cyc-a",
        r#"
schema_version = 1
[profile]
id = "cyc-a"
name = "A"
version = "1.0.0"
parents = ["cyc-b"]
[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
"#,
    );
    write_profile(
        home,
        "cyc-b",
        r#"
schema_version = 1
[profile]
id = "cyc-b"
name = "B"
version = "1.0.0"
parents = ["cyc-a"]
[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]
"#,
    );
    assert!(engine.resolve_profile("cyc-a").is_err());
}

#[test]
fn controlled_sync_push_requires_approval_and_excludes_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let bare = dir.path().join("remote.git");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&bare).unwrap();

    // Créer un dépôt distant bare initialisé avec une branche
    let status = Command::new("git")
        .args(["init", "--bare"])
        .current_dir(&bare)
        .status()
        .unwrap();
    assert!(status.success());

    let seed = dir.path().join("seed");
    fs::create_dir_all(&seed).unwrap();
    let status = Command::new("git")
        .args(["clone", &bare.display().to_string(), &seed.display().to_string()])
        .status()
        .unwrap();
    assert!(status.success());
    fs::write(seed.join("README.md"), "seed\n").unwrap();
    for args in [
        vec!["add", "."],
        vec!["commit", "-m", "init"],
        vec!["push", "origin", "HEAD"],
    ] {
        let status = Command::new("git")
            .current_dir(&seed)
            .args(["-c", "user.name=Test", "-c", "user.email=test@example.com"])
            .args(&args)
            .status()
            .unwrap();
        assert!(status.success());
    }

    write_profile(
        &home,
        "dev",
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

[[components]]
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "configs/.zshrc"
target = "~/.zshrc"
strategy = "copy"
"#,
    );
    let configs = home.join(".config/linux-customizer/profiles/dev/configs");
    fs::write(configs.join("starship.toml"), "add_newline = false\n").unwrap();
    fs::write(
        configs.join(".zshrc"),
        "-----BEGIN PRIVATE KEY-----\nsecret\n-----END PRIVATE KEY-----\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home)).unwrap();

    // Sans approbation : rien n'est poussé
    let refused = engine
        .push_profile("dev", &bare.display().to_string(), false)
        .unwrap();
    assert!(!refused.pushed);
    assert!(!refused.writes_active_files);
    assert!(refused
        .excluded_secrets
        .iter()
        .any(|path| path.contains(".zshrc")));

    // Avec approbation : push effectué, secret exclu
    let pushed = engine
        .push_profile("dev", &bare.display().to_string(), true)
        .unwrap();
    assert!(pushed.pushed);
    assert!(!pushed.writes_active_files);

    let verify = dir.path().join("verify");
    let status = Command::new("git")
        .args(["clone", &bare.display().to_string(), &verify.display().to_string()])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(verify.join("configs/starship.toml").is_file());
    assert!(!verify.join("configs/.zshrc").exists());
}
