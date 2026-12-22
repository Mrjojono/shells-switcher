use std::fs::File;
use std::io::Write;
use std::path::Path;

use linux_customizer::{AppPaths, Engine};

#[test]
fn import_review_then_accept_does_not_touch_active_files() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let source = home.join("incoming");
    fs_create(&source);
    std::fs::write(source.join(".zshrc"), "export OK=1\n").unwrap();
    std::fs::write(source.join("notes.txt"), "inconnu\n").unwrap();
    std::fs::write(source.join("id_rsa"), "BEGIN OPENSSH PRIVATE KEY\n").unwrap();
    let active = home.join(".zshrc");
    std::fs::write(&active, "# actif\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.import_source(source.to_str().unwrap()).unwrap();
    assert!(report.files.iter().any(|file| file.status == "recognized"));
    assert!(report.files.iter().any(|file| file.status == "unknown"));
    assert!(report.files.iter().any(|file| file.status == "secret"));

    let refused = engine.import_accept("dev", "Dev", false).unwrap();
    assert!(!refused.created);

    let accepted = engine.import_accept("dev", "Dev", true).unwrap();
    assert!(accepted.created, "{}", accepted.reason);
    assert_eq!(std::fs::read_to_string(&active).unwrap(), "# actif\n");
    let manifest = std::fs::read_to_string(home.join(".config/linux-customizer/profiles/dev/manifest.toml")).unwrap();
    assert!(manifest.contains("shell.zsh"));
    assert!(!manifest.contains("id_rsa"));
}

#[test]
fn zip_with_parent_path_is_not_extracted() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let archive = home.join("dots.zip");
    write_zip(&archive);
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let report = engine.import_source(archive.to_str().unwrap()).unwrap();
    assert!(report.files.iter().any(|file| file.relative_path.ends_with(".zshrc")));
    assert!(!report.files.iter().any(|file| file.relative_path.contains("..")));
    assert!(!home.join("evil").exists());
}

#[test]
fn export_omits_a_private_key() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path();
    let profile = home.join(".config/linux-customizer/profiles/dev/configs/shell.zsh");
    fs_create(&profile);
    std::fs::write(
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
id = "shell.zsh"
adapter = "shell.zsh"
presence = "enabled"

[components.configuration]
source = "configs/shell.zsh/.zshrc"
target = "~/.zshrc"
strategy = "copy"
"#,
    )
    .unwrap();
    std::fs::write(
        profile.join(".zshrc"),
        "export OK=1\nBEGIN OPENSSH PRIVATE KEY\n",
    )
    .unwrap();
    let engine = Engine::open(AppPaths::explicit(home.to_path_buf())).unwrap();
    let destination = home.join("out");
    let report = engine.export_profile("dev", &destination, false).unwrap();
    assert!(report.excluded.iter().any(|item| item.contains(".zshrc")));
    let dumped = std::fs::read_to_string(destination.join("checksums/sha256sums")).unwrap_or_default();
    assert!(!dumped.contains("PRIVATE KEY"));
    assert!(!destination.join("configs/shell.zsh/.zshrc").exists());
}

fn fs_create(path: &Path) {
    std::fs::create_dir_all(path).unwrap();
}

fn write_zip(path: &Path) {
    let file = File::create(path).unwrap();
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file(".zshrc", options).unwrap();
    zip.write_all(b"export OK=1\n").unwrap();
    zip.start_file("../evil", options).unwrap();
    zip.write_all(b"nope\n").unwrap();
    zip.finish().unwrap();
}
