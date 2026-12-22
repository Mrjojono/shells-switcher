//! Essais de sécurité minimaux du document 09, section 8.
//! Chaque essai correspond à un blocage de publication.

use std::fs::{self, File};
use std::io::Write;
use std::os::unix::fs::symlink;

use linux_customizer::{AppPaths, Engine};
use zip::write::SimpleFileOptions;

fn write_profile(home: &std::path::Path, id: &str, manifest: &str) {
    let dir = home.join(".config/linux-customizer/profiles").join(id);
    fs::create_dir_all(dir.join("configs")).unwrap();
    fs::write(dir.join("manifest.toml"), manifest).unwrap();
}

#[test]
fn write_outside_home_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let outside = dir.path().join("outside");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&outside).unwrap();
    let target = outside.join("escaped.toml");

    write_profile(
        &home,
        "escape",
        &format!(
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
id = "prompt.starship"
adapter = "prompt.starship"
presence = "enabled"

[components.configuration]
source = "configs/starship.toml"
target = "{}"
strategy = "replace"
"#,
            target.display()
        ),
    );
    fs::write(
        home.join(".config/linux-customizer/profiles/escape/configs/starship.toml"),
        "add_newline = false\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home)).unwrap();
    assert!(engine.apply_profile("escape", true).is_err());
    assert!(!target.exists());
}

#[test]
fn malformed_and_oversized_zip_are_refused_and_cleaned() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();
    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();

    // 1. Archive ZIP malformée
    let broken = dir.path().join("broken.zip");
    fs::write(&broken, b"not a zip archive at all").unwrap();
    assert!(engine.import_source(&broken.display().to_string()).is_err());
    assert!(!home
        .join(".local/state/linux-customizer/imports/current")
        .exists());

    // 2. Archive ZIP trop grosse (> 20 Mio décompressés)
    let big = dir.path().join("bomb.zip");
    {
        let file = File::create(&big).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        zip.start_file("starship.toml", options).unwrap();
        let chunk = vec![b'a'; 1024 * 1024];
        for _ in 0..21 {
            zip.write_all(&chunk).unwrap();
        }
        zip.finish().unwrap();
    }
    let err = engine.import_source(&big.display().to_string()).unwrap_err();
    assert!(err.to_string().contains("archive refusée"));
    assert!(!home
        .join(".local/state/linux-customizer/imports/current")
        .exists());
}

#[test]
fn path_with_parent_traversal_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(&home).unwrap();

    write_profile(
        &home,
        "traversal",
        r#"
schema_version = 1

[profile]
id = "traversal"
name = "Traversal"
version = "1.0.0"

[compatibility]
platforms = ["linux"]
architectures = ["x86_64", "aarch64"]

[[components]]
id = "prompt.starship"
adapter = "prompt.starship"
presence = "enabled"

[components.configuration]
source = "../outside.toml"
target = "~/.config/starship.toml"
strategy = "replace"
"#,
    );

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    assert!(engine.inspect_profile("traversal").is_err());

    // Traversée dans un ZIP
    let archive = dir.path().join("traversal.zip");
    {
        let file = File::create(&archive).unwrap();
        let mut zip = zip::ZipWriter::new(file);
        let options = SimpleFileOptions::default();
        zip.start_file("../../evil.txt", options).unwrap();
        zip.write_all(b"nope").unwrap();
        zip.start_file("starship.toml", options).unwrap();
        zip.write_all(b"add_newline = false\n").unwrap();
        zip.finish().unwrap();
    }
    let report = engine.import_source(&archive.display().to_string()).unwrap();
    assert!(!report.files.iter().any(|file| file.relative_path.contains("evil")));
    assert!(!home.join(".local/state/linux-customizer/evil.txt").exists());
}

#[test]
fn symlink_to_sensitive_file_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(home.join(".config")).unwrap();
    symlink("/etc/hostname", home.join(".config/starship.toml")).unwrap();

    write_profile(
        &home,
        "sym",
        r#"
schema_version = 1

[profile]
id = "sym"
name = "Symlink"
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
        home.join(".config/linux-customizer/profiles/sym/configs/starship.toml"),
        "add_newline = false\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    assert!(engine.apply_profile("sym", true).is_err());

    // Lien vers /etc/hostname dans un dossier importé : jamais suivi ni copié
    let src = dir.path().join("import-src");
    fs::create_dir_all(&src).unwrap();
    symlink("/etc/hostname", src.join(".zshrc")).unwrap();
    fs::write(src.join("starship.toml"), "add_newline = true\n").unwrap();
    let report = engine.import_source(&src.display().to_string()).unwrap();
    assert!(!report.files.iter().any(|file| file.relative_path == ".zshrc"));
}

#[test]
fn plugin_requesting_ungranted_capability_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let plugin = home.join("plugin");
    fs::create_dir_all(&plugin).unwrap();
    fs::write(
        plugin.join("manifest.toml"),
        r#"
schema_version = 1

[plugin]
id = "untrusted.plugin"
name = "Untrusted"
version = "0.1.0"
api = "1"

[plugin.artifact]
path = "plugin.wasm"
sha256 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[[plugin.capabilities]]
name = "write-active-config"
"#,
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    engine.register_plugin(&plugin.join("manifest.toml")).unwrap();
    let target = home.join("should-not-exist");
    let result = engine
        .call_plugin("untrusted.plugin", "write-active-config", &target)
        .unwrap();
    assert!(!result.granted);
    assert!(!result.executed);
    assert!(!target.exists());
}

#[test]
fn secret_is_flagged_on_import_and_excluded_from_export() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let src = dir.path().join("src");
    fs::create_dir_all(&home).unwrap();
    fs::create_dir_all(&src).unwrap();
    fs::write(src.join("starship.toml"), "add_newline = false\n").unwrap();
    fs::write(
        src.join("id_rsa"),
        "-----BEGIN OPENSSH PRIVATE KEY-----\nsecret\n-----END OPENSSH PRIVATE KEY-----\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home.clone())).unwrap();
    let import_report = engine.import_source(&src.display().to_string()).unwrap();
    assert!(import_report
        .files
        .iter()
        .any(|file| file.relative_path == "id_rsa" && file.status == "secret"));

    let accepted = engine.import_accept("imported", "Imported", true).unwrap();
    assert!(accepted.created);
    assert!(!home
        .join(".config/linux-customizer/profiles/imported/configs/id_rsa")
        .exists());

    // Mettre un secret dans la configuration du composant puis vérifier que l'export l'exclut
    fs::write(
        home.join(".config/linux-customizer/profiles/imported/configs/prompt.starship/starship.toml"),
        "-----BEGIN PRIVATE KEY-----\nsecret\n-----END PRIVATE KEY-----\n",
    )
    .unwrap();
    let out = dir.path().join("exported");
    let export_report = engine.export_profile("imported", &out, false).unwrap();
    assert!(export_report
        .excluded
        .iter()
        .any(|path| path.contains("starship.toml")));
    assert!(!out.join("configs/prompt.starship/starship.toml").exists());
}

#[test]
fn file_modified_between_plan_and_apply_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(home.join(".config")).unwrap();
    let active = home.join(".config/starship.toml");
    fs::write(&active, "add_newline = true\n").unwrap();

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
"#,
    );
    fs::write(
        home.join(".config/linux-customizer/profiles/dev/configs/starship.toml"),
        "add_newline = false\n",
    )
    .unwrap();

    let engine = Engine::open(AppPaths::explicit(home)).unwrap();
    let plan = engine.plan_profile("dev").unwrap();
    assert!(!plan.blocked);

    // Modification manuelle entre le plan et l'application
    fs::write(&active, "# modifié à la main\nadd_newline = true\n").unwrap();

    let err = engine.apply_plan(&plan, true).unwrap_err();
    assert!(err.to_string().contains("modifié entre le plan et l'application"));
    assert_eq!(
        fs::read_to_string(&active).unwrap(),
        "# modifié à la main\nadd_newline = true\n"
    );
}

#[test]
fn injected_mid_transaction_failure_rolls_back_previous_files() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    fs::create_dir_all(home.join(".config/kitty")).unwrap();
    let active_starship = home.join(".config/starship.toml");
    let active_kitty = home.join(".config/kitty/kitty.conf");
    fs::write(&active_starship, "add_newline = true\n").unwrap();
    fs::write(&active_kitty, "font_size 11\n").unwrap();

    write_profile(
        &home,
        "multi",
        r#"
schema_version = 1

[profile]
id = "multi"
name = "Multi"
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
id = "terminal.kitty"
adapter = "terminal.kitty"
presence = "enabled"

[components.configuration]
source = "configs/kitty.conf"
target = "~/.config/kitty/kitty.conf"
strategy = "replace"
"#,
    );
    let profile_configs = home.join(".config/linux-customizer/profiles/multi/configs");
    fs::write(profile_configs.join("starship.toml"), "add_newline = false\n").unwrap();
    fs::write(profile_configs.join("kitty.conf"), "font_size 13\n").unwrap();

    let engine = Engine::open(AppPaths::explicit(home)).unwrap();
    let plan = engine.plan_profile("multi").unwrap();
    assert_eq!(plan.operations.len(), 2);

    // Injecter un échec sur la deuxième opération en supprimant son fichier source
    fs::remove_file(profile_configs.join("kitty.conf")).unwrap();

    assert!(engine.apply_plan(&plan, true).is_err());
    // La première opération déjà écrite doit avoir été annulée
    assert_eq!(
        fs::read_to_string(&active_starship).unwrap(),
        "add_newline = true\n"
    );
    assert_eq!(fs::read_to_string(&active_kitty).unwrap(), "font_size 11\n");
}
