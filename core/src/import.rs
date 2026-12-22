use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::id::check_id;
use crate::paths::AppPaths;

const MAX_FILES: usize = 500;
const MAX_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportReport {
    pub source: String,
    pub kind: String,
    pub files: Vec<ImportFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportFile {
    pub relative_path: String,
    pub component: Option<String>,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct AcceptReport {
    pub created: bool,
    pub reason: String,
    pub profile_id: Option<String>,
    pub manifest: Option<String>,
}

pub fn run(paths: &AppPaths, source: &str) -> Result<ImportReport> {
    let root = review_root(paths);
    if root.exists() {
        fs::remove_dir_all(&root)?;
    }
    let result = run_into(&root, source);
    if result.is_err() {
        let _ = fs::remove_dir_all(&root);
    }
    result
}

fn run_into(root: &Path, source: &str) -> Result<ImportReport> {
    let tree = root.join("tree");
    fs::create_dir_all(&tree)?;
    let kind = if is_git_source(source) {
        clone_git(source, &tree)?;
        "git"
    } else if source.ends_with(".zip") || source.ends_with(".lcp") {
        extract_zip(Path::new(source), &tree)?;
        if source.ends_with(".lcp") { "package" } else { "archive" }
    } else if Path::new(source).is_dir() {
        copy_dir(Path::new(source), &tree)?;
        "local"
    } else {
        return Err(Error::Message(format!(
            "source inconnue : {source}. Attendu : un dossier, une archive .zip/.lcp, ou une URL Git."
        )));
    };
    let mut files = classify(&tree)?;
    files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    let report = ImportReport {
        source: source.to_string(),
        kind: kind.into(),
        files,
    };
    fs::write(root.join("report.json"), serde_json::to_vec_pretty(&report).expect("json"))?;
    Ok(report)
}

pub fn review(paths: &AppPaths) -> Result<ImportReport> {
    let path = review_root(paths).join("report.json");
    if !path.is_file() {
        return Err(Error::Message("aucune importation en revue".into()));
    }
    let text = fs::read_to_string(path)?;
    serde_json::from_str(&text).map_err(|err| Error::Message(format!("revue illisible : {err}")))
}

pub fn accept(paths: &AppPaths, id: &str, name: &str, approve: bool) -> Result<AcceptReport> {
    check_id(id, "profile.id")?;
    if name.trim().is_empty() || name.contains(['\n', '"']) {
        return Err(Error::Manifest("le nom du profil est vide ou contient un caractère refusé".into()));
    }
    let report = review(paths)?;
    if !approve {
        return Ok(AcceptReport {
            created: false,
            reason: "approbation absente, aucun profil créé".into(),
            profile_id: None,
            manifest: None,
        });
    }
    let manifest_path = paths.manifest_path(id);
    if manifest_path.exists() {
        return Err(Error::ProfileExists(id.to_string()));
    }
    let chosen = choose_files(&report);
    if chosen.is_empty() {
        return Ok(AcceptReport {
            created: false,
            reason: "aucun fichier reconnu à enregistrer".into(),
            profile_id: None,
            manifest: None,
        });
    }
    let profile_dir = paths.profile_dir(id);
    fs::create_dir_all(profile_dir.join("configs"))?;
    let mut blocks = Vec::new();
    for file in &chosen {
        let component = file.component.as_deref().unwrap();
        let source_name = Path::new(&file.relative_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("config");
        let relative = format!("configs/{component}/{source_name}");
        let destination = profile_dir.join(&relative);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(review_root(paths).join("tree").join(&file.relative_path), &destination)?;
        blocks.push(format!(
            "[[components]]\nid = \"{component}\"\nadapter = \"{component}\"\npresence = \"enabled\"\n\n[components.configuration]\nsource = \"{relative}\"\ntarget = \"{}\"\nstrategy = \"copy\"\n",
            target_for(component)
        ));
    }
    let provenance_kind = match report.kind.as_str() {
        "git" => "git",
        "archive" => "archive",
        "package" => "package",
        _ => "local",
    };
    let manifest = format!(
        "schema_version = 1\n\n[profile]\nid = \"{id}\"\nname = \"{}\"\nversion = \"0.1.0\"\ndescription = \"\"\n\n[profile.provenance]\nkind = \"{provenance_kind}\"\nurl = \"{}\"\nrevision = \"\"\nimported_at = \"{}\"\n\n[compatibility]\nplatforms = [\"linux\"]\narchitectures = [\"x86_64\", \"aarch64\"]\ndistros = []\n\n{}\n",
        name.trim().replace('"', ""),
        report.source.replace('"', ""),
        now_rfc3339(),
        blocks.join("\n")
    );
    fs::write(&manifest_path, manifest)?;
    Ok(AcceptReport {
        created: true,
        reason: format!("profil {id} enregistré, fichiers actifs inchangés"),
        profile_id: Some(id.to_string()),
        manifest: Some(manifest_path.display().to_string()),
    })
}

fn choose_files(report: &ImportReport) -> Vec<ImportFile> {
    let mut seen = std::collections::BTreeSet::new();
    report
        .files
        .iter()
        .filter(|file| file.status == "recognized")
        .filter(|file| seen.insert(file.component.clone()))
        .cloned()
        .collect()
}

fn classify(tree: &Path) -> Result<Vec<ImportFile>> {
    let mut files = Vec::new();
    let mut count = 0usize;
    let mut total = 0u64;
    let mut stack = vec![tree.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            let relative = path.strip_prefix(tree).unwrap_or(&path);
            let relative_text = relative.to_string_lossy().replace('\\', "/");
            if path.file_name().and_then(|name| name.to_str()) == Some(".git") {
                continue;
            }
            let meta = fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                files.push(rejected(&relative_text, "lien symbolique ignoré"));
                continue;
            }
            if meta.is_dir() {
                stack.push(path);
                continue;
            }
            count += 1;
            total += meta.len();
            if count > MAX_FILES || total > MAX_BYTES {
                return Err(Error::Message(
                    "importation refusée : trop de fichiers ou archive trop volumineuse".into(),
                ));
            }
            let bytes = fs::read(&path)?;
            if looks_secret(&relative_text, &bytes) {
                files.push(ImportFile {
                    relative_path: relative_text,
                    component: component_for(relative),
                    status: "secret".into(),
                    detail: "secret probable, exclu du profil".into(),
                });
                continue;
            }
            match component_for(relative) {
                Some(component) => files.push(ImportFile {
                    relative_path: relative_text,
                    component: Some(component),
                    status: "recognized".into(),
                    detail: "fichier associé à un adaptateur".into(),
                }),
                None => files.push(ImportFile {
                    relative_path: relative_text,
                    component: None,
                    status: "unknown".into(),
                    detail: "aucun adaptateur ne reconnaît ce fichier".into(),
                }),
            }
        }
    }
    Ok(files)
}

fn copy_dir(source: &Path, tree: &Path) -> Result<()> {
    let source_real = source.canonicalize()?;
    let mut stack = vec![source.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.file_name().and_then(|name| name.to_str()) == Some(".git") {
                continue;
            }
            let relative = path.strip_prefix(source).unwrap_or(&path);
            let meta = fs::symlink_metadata(&path)?;
            if meta.file_type().is_symlink() {
                let Ok(real) = path.canonicalize() else {
                    continue;
                };
                if !real.starts_with(&source_real) {
                    continue;
                }
            }
            if meta.is_dir() && !meta.file_type().is_symlink() {
                stack.push(path);
                continue;
            }
            if !meta.is_file() {
                continue;
            }
            let destination = tree.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent)?;
            }
            let mut input = File::open(&path)?;
            let mut output = File::create(&destination)?;
            let mut buffer = [0u8; 8192];
            let mut copied = 0u64;
            loop {
                let read = input.read(&mut buffer)?;
                if read == 0 {
                    break;
                }
                copied += read as u64;
                if copied > MAX_BYTES {
                    return Err(Error::Message("dossier trop volumineux".into()));
                }
                output.write_all(&buffer[..read])?;
            }
        }
    }
    Ok(())
}

fn extract_zip(archive_path: &Path, tree: &Path) -> Result<()> {
    let file = File::open(archive_path)?;
    let mut archive = zip::ZipArchive::new(file).map_err(|err| Error::Message(format!("archive illisible : {err}")))?;
    if archive.len() > MAX_FILES {
        return Err(Error::Message("archive refusée : trop de fichiers".into()));
    }
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive.by_index(index).map_err(|err| Error::Message(err.to_string()))?;
        if entry.is_dir() {
            continue;
        }
        let mode = entry.unix_mode().unwrap_or(0);
        if mode & 0o170000 == 0o120000 {
            continue;
        }
        let Some(safe_name) = entry.enclosed_name().map(|path| path.to_path_buf()) else {
            continue;
        };
        total += entry.size();
        if total > MAX_BYTES {
            return Err(Error::Message("archive refusée : taille décompressée trop grande".into()));
        }
        let destination = tree.join(&safe_name);
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = File::create(&destination)?;
        let mut written = 0u64;
        let mut buffer = [0u8; 8192];
        loop {
            let read = entry.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            written += read as u64;
            if written > MAX_BYTES {
                return Err(Error::Message("archive refusée pendant l'extraction".into()));
            }
            output.write_all(&buffer[..read])?;
        }
    }
    Ok(())
}

fn clone_git(source: &str, tree: &Path) -> Result<()> {
    let parent = tree.parent().ok_or_else(|| Error::Message("revue sans dossier".into()))?;
    let scratch = parent.join("git-tmp");
    if scratch.exists() {
        fs::remove_dir_all(&scratch)?;
    }
    let status = Command::new("git")
        .args([
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "protocol.file.allow=never",
            "clone",
            "--depth",
            "1",
            source,
            &scratch.to_string_lossy(),
        ])
        .status();
    match status {
        Err(err) => return Err(Error::Message(format!("git indisponible : {err}"))),
        Ok(status) if !status.success() => {
            return Err(Error::Message(
                "clone Git refusé ou échoué. Aucun hook du dépôt n'est exécuté.".into(),
            ));
        }
        Ok(_) => {}
    }
    copy_dir(&scratch, tree)?;
    fs::remove_dir_all(&scratch)?;
    Ok(())
}

fn component_for(path: &Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    let component = match name {
        ".zshrc" | "zshrc" => "shell.zsh",
        ".bashrc" | "bashrc" => "shell.bash",
        "config.fish" => "shell.fish",
        "starship.toml" => "prompt.starship",
        "kitty.conf" => "terminal.kitty",
        "hyprland.conf" => "wm.hyprland",
        "config.jsonc" if path.to_string_lossy().contains("waybar") => "bar.waybar",
        "waybar.jsonc" => "bar.waybar",
        _ => return None,
    };
    Some(component.to_string())
}

fn target_for(component: &str) -> &'static str {
    match component {
        "shell.zsh" => "~/.zshrc",
        "shell.bash" => "~/.bashrc",
        "shell.fish" => "~/.config/fish/config.fish",
        "prompt.starship" => "~/.config/starship.toml",
        "terminal.kitty" => "~/.config/kitty/kitty.conf",
        "wm.hyprland" => "~/.config/hypr/hyprland.conf",
        "bar.waybar" => "~/.config/waybar/config.jsonc",
        _ => "~/.config/linux-customizer-unknown",
    }
}

fn looks_secret(relative: &str, bytes: &[u8]) -> bool {
    let lower = relative.to_ascii_lowercase();
    if lower.ends_with("id_rsa")
        || lower.ends_with(".pem")
        || lower.ends_with(".env")
        || lower.ends_with("/credentials")
        || lower.ends_with(".key")
    {
        return true;
    }
    let text = String::from_utf8_lossy(bytes);
    text.contains("BEGIN OPENSSH PRIVATE KEY")
        || text.contains("BEGIN PRIVATE KEY")
        || text.contains("BEGIN RSA PRIVATE KEY")
}

fn rejected(path: &str, detail: &str) -> ImportFile {
    ImportFile {
        relative_path: path.to_string(),
        component: None,
        status: "rejected".into(),
        detail: detail.into(),
    }
}

fn is_git_source(source: &str) -> bool {
    source.starts_with("https://") || source.starts_with("http://") || source.starts_with("git@")
}

fn review_root(paths: &AppPaths) -> PathBuf {
    paths.state.join("imports").join("current")
}

fn now_rfc3339() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (seconds / 86_400) as i64;
    let tod = seconds % 86_400;
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let mut year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    if month <= 2 {
        year += 1;
    }
    format!(
        "{year:04}-{month:02}-{day:02}T{hh:02}:{mm:02}:{ss:02}Z",
        hh = tod / 3600,
        mm = (tod % 3600) / 60,
        ss = tod % 60
    )
}
