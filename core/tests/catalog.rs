use std::fs::{self, File};
use std::io::Write;

use linux_customizer::{AppPaths, Engine};
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;

#[test]
fn catalog_lists_verifies_sha256_and_stages_for_review_only() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(home.join(".config/linux-customizer/catalog")).unwrap();
    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "add_newline = true\n").unwrap();

    let pkg = dir.path().join("omarchy-pack.lcp");
    {
        let file = File::create(&pkg).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        zip.start_file("starship.toml", options).unwrap();
        zip.write_all(b"add_newline = false\n").unwrap();
        zip.finish().unwrap();
    }
    let sha = format!("{:x}", Sha256::digest(fs::read(&pkg).unwrap()));

    fs::write(
        home.join(".config/linux-customizer/catalog/index.toml"),
        format!(
            r#"
schema_version = 1

[[entries]]
id = "omarchy-pack"
name = "Omarchy Pack"
description = "Prompt Starship et barre Waybar"
source = "{}"
tags = ["omarchy", "starship"]
sha256 = "{sha}"

[[entries]]
id = "bad-hash"
name = "Tampered Pack"
description = "Empreinte invalide"
source = "{}"
tags = ["test"]
sha256 = "0000000000000000000000000000000000000000000000000000000000000000"
"#,
            pkg.display(),
            pkg.display()
        ),
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home)).unwrap();
    let filtered = engine.catalog_list(Some("starship")).unwrap();
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].id, "omarchy-pack");

    // Mauvaise empreinte -> refus avant extraction
    let err = engine.catalog_import("bad-hash").unwrap_err();
    assert!(err.to_string().contains("SHA-256"));

    // Bonne empreinte -> import en revue uniquement, fichier actif intact
    let report = engine.catalog_import("omarchy-pack").unwrap();
    assert_eq!(report.kind, "package");
    assert!(report
        .files
        .iter()
        .any(|file| file.component.as_deref() == Some("prompt.starship")));
    assert_eq!(fs::read_to_string(&active).unwrap(), "add_newline = true\n");
}
