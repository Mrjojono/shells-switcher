//! Pull d'un profil Git. La mise à jour touche la copie du profil, jamais l'environnement actif.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::adapters;
use crate::error::{Error, Result};
use crate::manifest::profile::ProfileDefinition;
use crate::paths::AppPaths;

#[derive(Debug, Serialize)]
pub struct PullFile {
    pub path: String,
    pub relation: String,
}

#[derive(Debug, Serialize)]
pub struct PullReport {
    pub profile_id: String,
    pub remote: String,
    pub local_profile: String,
    pub active_note: String,
    pub files: Vec<PullFile>,
    pub conflicts: usize,
    pub updated: bool,
    pub writes_active_files: bool,
}

pub fn review(paths: &AppPaths, profile: &ProfileDefinition) -> Result<PullReport> {
    if profile.provenance_kind != "git" || profile.provenance_url.is_empty() {
        return Err(Error::Message(
            "ce profil n'a pas de provenance Git à récupérer".into(),
        ));
    }
    if profile.provenance_url.contains('\n') || profile.provenance_url.contains('\0') {
        return Err(Error::Message("url de provenance refusée".into()));
    }
    let remote_dir = fetch(paths, &profile.id, &profile.provenance_url)?;
    compare(paths, profile, &remote_dir, false)
}

pub fn accept(paths: &AppPaths, profile: &ProfileDefinition, approve: bool) -> Result<PullReport> {
    let remote_dir = paths.pull_dir(&profile.id).join("remote");
    if !remote_dir.is_dir() {
        return Err(Error::Message("aucune revue de pull en cours".into()));
    }
    let mut report = compare(paths, profile, &remote_dir, false)?;
    if !approve {
        report.updated = false;
        report.active_note = format!(
            "{}. approbation absente, le profil local n'est pas modifié",
            report.active_note
        );
        return Ok(report);
    }
    if report.conflicts > 0 {
        report.updated = false;
        report.active_note = format!(
            "{}. conflits non résolus, le profil local n'est pas modifié",
            report.active_note
        );
        return Ok(report);
    }
    let profile_dir = paths.profile_dir(&profile.id);
    for file in &report.files {
        if file.relation != "ajout distant" {
            continue;
        }
        let from = remote_dir.join(&file.path);
        let to = profile_dir.join(&file.path);
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(&from, &to)?;
    }
    report.updated = true;
    Ok(report)
}

fn compare(paths: &AppPaths, profile: &ProfileDefinition, remote_dir: &Path, updated: bool) -> Result<PullReport> {
    let profile_dir = paths.profile_dir(&profile.id);
    let mut relative = Vec::new();
    collect(&profile_dir, &profile_dir, &mut relative)?;
    collect(remote_dir, remote_dir, &mut relative)?;
    relative.sort();
    relative.dedup();
    let mut files = Vec::new();
    let mut conflicts = 0;
    for path in relative {
        if path.starts_with(".git/") || path == ".git" {
            continue;
        }
        let local = profile_dir.join(&path);
        let remote = remote_dir.join(&path);
        let relation = match (local.is_file(), remote.is_file()) {
            (true, true) if fs::read(&local)? == fs::read(&remote)? => "identique",
            (true, true) => {
                conflicts += 1;
                "conflit"
            }
            (false, true) => "ajout distant",
            (true, false) => "local seul",
            _ => continue,
        };
        files.push(PullFile {
            path,
            relation: relation.into(),
        });
    }
    let active_note = active_note(paths, profile);
    Ok(PullReport {
        profile_id: profile.id.clone(),
        remote: profile.provenance_url.clone(),
        local_profile: profile_dir.display().to_string(),
        active_note,
        files,
        conflicts,
        updated,
        writes_active_files: false,
    })
}

fn active_note(paths: &AppPaths, profile: &ProfileDefinition) -> String {
    let mut notes = Vec::new();
    for component in &profile.components {
        let Some(config) = &component.configuration else {
            continue;
        };
        let target = adapters::expand_home(&config.target, &paths.home);
        if target.is_file() {
            notes.push(format!("{} existe et n'est pas modifié par le pull", target.display()));
        }
    }
    if notes.is_empty() {
        "aucun fichier actif lu pour ce profil".into()
    } else {
        notes.join("; ")
    }
}

fn fetch(paths: &AppPaths, profile_id: &str, url: &str) -> Result<PathBuf> {
    let remote = paths.pull_dir(profile_id).join("remote");
    if remote.exists() {
        fs::remove_dir_all(&remote)?;
    }
    if let Some(parent) = remote.parent() {
        fs::create_dir_all(parent)?;
    }
    let local_directory = Path::new(url).is_dir();
    let mut command = Command::new("git");
    command.arg("-c").arg("core.hooksPath=/dev/null");
    if !local_directory {
        command.arg("-c").arg("protocol.file.allow=never");
    }
    command.arg("clone");
    if !local_directory {
        command.args(["--depth", "1"]);
    }
    let status = command.arg(url).arg(&remote).status();
    match status {
        Err(err) => Err(Error::Message(format!("git indisponible : {err}"))),
        Ok(status) if status.success() => Ok(remote),
        Ok(_) => Err(Error::Message(
            "récupération Git refusée ou échouée. Aucun hook n'est exécuté.".into(),
        )),
    }
}

fn collect(root: &Path, dir: &Path, out: &mut Vec<String>) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.file_name().and_then(|name| name.to_str()) == Some(".git") {
            continue;
        }
        if path.is_dir() {
            collect(root, &path, out)?;
            continue;
        }
        if path.is_file() {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            out.push(relative.to_string_lossy().replace('\\', "/"));
        }
    }
    Ok(())
}
