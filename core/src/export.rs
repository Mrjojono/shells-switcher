use std::fs::{self, File};
use std::io::Write;
use std::path::Path;
use std::process::Command;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::manifest::profile::ProfileDefinition;
use crate::paths::AppPaths;

#[derive(Debug, Serialize)]
pub struct ExportReport {
    pub destination: String,
    pub files: Vec<String>,
    pub excluded: Vec<String>,
}

pub fn export_profile(paths: &AppPaths, id: &str, destination: &Path, git: bool) -> Result<ExportReport> {
    let manifest_path = paths.manifest_path(id);
    if !manifest_path.is_file() {
        return Err(Error::ProfileNotFound(id.to_string()));
    }
    let profile = ProfileDefinition::load(&manifest_path, &paths.home)?;
    if destination.exists() && !destination.is_dir() {
        return Err(Error::Message("la destination d'export doit être un dossier".into()));
    }
    fs::create_dir_all(destination)?;
    let mut files = Vec::new();
    let mut excluded = Vec::new();
    let mut checksums = String::new();
    copy_checked(
        &manifest_path,
        &destination.join("manifest.toml"),
        "manifest.toml",
        &mut files,
        &mut excluded,
        &mut checksums,
    )?;
    let profile_dir = paths.profile_dir(id);
    for component in &profile.components {
        let Some(config) = &component.configuration else {
            continue;
        };
        let source = profile_dir.join(&config.source);
        let relative = config.source.clone();
        copy_checked(
            &source,
            &destination.join(&relative),
            &relative,
            &mut files,
            &mut excluded,
            &mut checksums,
        )?;
    }
    let metadata = format!(
        "schema_version = 1\n\n[export]\nprofile = \"{id}\"\nexcluded = {}\n",
        excluded.len()
    );
    write_text(&destination.join("metadata.toml"), &metadata)?;
    files.push("metadata.toml".into());
    fs::create_dir_all(destination.join("checksums"))?;
    write_text(&destination.join("checksums/sha256sums"), &checksums)?;
    files.push("checksums/sha256sums".into());
    if git {
        let status = Command::new("git")
            .args(["-c", "core.hooksPath=/dev/null", "init"])
            .current_dir(destination)
            .status();
        if let Ok(status) = status {
            if !status.success() {
                return Err(Error::Message("git init a échoué".into()));
            }
        }
    }
    Ok(ExportReport {
        destination: destination.display().to_string(),
        files,
        excluded,
    })
}

fn copy_checked(
    source: &Path,
    destination: &Path,
    relative: &str,
    files: &mut Vec<String>,
    excluded: &mut Vec<String>,
    checksums: &mut String,
) -> Result<()> {
    if !source.is_file() {
        excluded.push(format!("{relative} absent"));
        return Ok(());
    }
    let bytes = fs::read(source)?;
    if is_secret(relative, &bytes) {
        excluded.push(relative.to_string());
        return Ok(());
    }
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    write_bytes(destination, &bytes)?;
    let digest = Sha256::digest(&bytes);
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    checksums.push_str(&format!("{hex}  {relative}\n"));
    files.push(relative.to_string());
    Ok(())
}

fn is_secret(relative: &str, bytes: &[u8]) -> bool {
    let lower = relative.to_ascii_lowercase();
    if lower.ends_with("id_rsa") || lower.ends_with(".pem") || lower.ends_with(".env") || lower.ends_with(".key")
    {
        return true;
    }
    let text = String::from_utf8_lossy(bytes);
    text.contains("BEGIN OPENSSH PRIVATE KEY")
        || text.contains("BEGIN PRIVATE KEY")
        || text.contains("BEGIN RSA PRIVATE KEY")
}

fn write_text(path: &Path, text: &str) -> Result<()> {
    write_bytes(path, text.as_bytes())
}

fn write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut file = File::create(path)?;
    file.write_all(bytes)?;
    Ok(())
}
