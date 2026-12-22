//! Pont optionnel vers les shells de bureau Quickshell (`omarchy-shells`).
//!
//! Permet de lister les variantes installées dans `~/.config/omarchy/shells/`
//! Le CLI local vérifie les dépendances et les surfaces Hyprland sans démarrer
//! les variantes. Installation et bascule exigent une approbation distincte.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::paths::AppPaths;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DesktopShell {
    pub id: String,
    pub name: String,
    pub description: String,
    pub qs_config: String,
    pub shell_path: String,
    pub launch: String,
    pub active: bool,
    pub installed: bool,
    pub issues: Vec<String>,
    pub git: String,
}

#[derive(Deserialize)]
struct ShellStatus {
    name: String,
    active: bool,
    issues: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DesktopShellSwitchReport {
    pub id: String,
    pub applied: bool,
    pub restarted: bool,
    pub writes_active_files: bool,
    pub reason: String,
    pub output: String,
}

pub fn list_desktop_shells(paths: &AppPaths) -> Result<Vec<DesktopShell>> {
    let root = shells_root(paths);
    if !root.is_dir() {
        return Ok(Vec::new());
    }

    let statuses = shell_command(paths)
        .and_then(|mut cmd| cmd.args(["list", "--json"]).output().ok())
        .filter(|out| out.status.success())
        .and_then(|out| serde_json::from_slice::<Vec<ShellStatus>>(&out.stdout).ok())
        .unwrap_or_default();
    let qs_root = xdg_config_root(paths).join("quickshell");

    let mut entries = Vec::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let dir_name = entry.file_name().to_string_lossy().to_string();
        if validate_shell_id(&dir_name).is_err() {
            continue;
        }
        let manifest_path = path.join("manifest.conf");
        if !manifest_path.is_file() {
            continue;
        }

        let kv = parse_manifest_conf(&manifest_path)?;
        let name = kv
            .get("NAME")
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| dir_name.clone());
        let description = kv.get("DESC").cloned().unwrap_or_default();
        let qs_config = kv
            .get("QS_CONFIG")
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| dir_name.clone());
        let shell_path_str = kv.get("SHELL_PATH").cloned().unwrap_or_default();
        let launch = kv
            .get("LAUNCH")
            .cloned()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("qs -c {qs_config}"));
        let git = kv.get("GIT").cloned().unwrap_or_default();

        let shell_dir = if !shell_path_str.is_empty() {
            PathBuf::from(&shell_path_str)
        } else {
            qs_root.join(&qs_config)
        };
        let installed = shell_dir.join("shell.qml").is_file();
        let status = statuses.iter().find(|s| s.name == dir_name);
        let active = status.is_some_and(|s| s.active);
        let issues = status.map(|s| s.issues.clone()).unwrap_or_else(|| {
            vec!["Diagnostic indisponible : installe ou mets à jour omarchy-shells.".into()]
        });

        entries.push(DesktopShell {
            id: dir_name,
            name,
            description,
            qs_config,
            shell_path: shell_dir.display().to_string(),
            launch,
            active,
            installed,
            issues,
            git,
        });
    }

    entries.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(entries)
}

fn shell_command(paths: &AppPaths) -> Option<Command> {
    let mut cmd = Command::new(find_omarchy_shells_bin(paths)?);
    cmd.env("HOME", &paths.home)
        .env("XDG_CONFIG_HOME", xdg_config_root(paths))
        .env("OMARCHY_SHELLS_HOME", shells_root(paths));
    Some(cmd)
}

pub fn install_desktop_shell(
    paths: &AppPaths,
    id: &str,
    url: &str,
    approve: bool,
) -> Result<DesktopShell> {
    validate_shell_id(id)?;
    if !approve {
        return Err(Error::Message(
            "Confirme l’installation de cette variante.".into(),
        ));
    }
    let mut parts = url.strip_prefix("https://").unwrap_or_default().split('/');
    let host = parts.next().unwrap_or_default();
    let segments: Vec<_> = parts.collect();
    if !matches!(host, "github.com" | "gitlab.com" | "codeberg.org")
        || segments.len() < 2
        || url.len() > 512
        || segments.iter().any(|s| {
            s.is_empty()
                || s.starts_with('.')
                || s.contains("..")
                || !s
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        })
    {
        return Err(Error::Message(
            "Lien HTTPS de dépôt GitHub, GitLab ou Codeberg attendu.".into(),
        ));
    }
    let mut cmd = shell_command(paths)
        .ok_or_else(|| Error::Message("Installe omarchy-shells avec ./install.sh.".into()))?;
    let output = cmd
        .args(["install", "--plain", "--name", id, url])
        .output()?;
    if !output.status.success() {
        return Err(Error::Message(
            String::from_utf8_lossy(&output.stderr).trim().into(),
        ));
    }
    list_desktop_shells(paths)?
        .into_iter()
        .find(|s| s.id == id && s.installed)
        .ok_or_else(|| Error::Message("Installation non confirmée dans le registre.".into()))
}

pub fn switch_desktop_shell(
    paths: &AppPaths,
    id: &str,
    approve: bool,
    restart: bool,
) -> Result<DesktopShellSwitchReport> {
    validate_shell_id(id)?;

    let root = shells_root(paths);
    let manifest = root.join(id).join("manifest.conf");
    if !manifest.is_file() {
        return Err(Error::Message(format!(
            "shell de bureau introuvable : {id} (registre : {})",
            root.display()
        )));
    }

    if !approve {
        return Ok(DesktopShellSwitchReport {
            id: id.to_string(),
            applied: false,
            restarted: false,
            writes_active_files: false,
            reason: "approbation explicite requise (--approve ou confirmation UI)".into(),
            output: String::new(),
        });
    }

    let mut cmd = shell_command(paths).ok_or_else(|| {
        Error::Message(
            "binaire omarchy-shells introuvable (lance ./install.sh pour installer le switcher Quickshell)".into(),
        )
    })?;

    let target = list_desktop_shells(paths)?
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| Error::Message("Variante inconnue".into()))?;
    if !target.issues.is_empty() || !target.installed {
        return Err(Error::Message(format!(
            "Bascule impossible : {}",
            target.issues.join(", ")
        )));
    }
    cmd.arg("use").arg(id);
    if !restart {
        cmd.arg("--no-restart");
    }

    let out = cmd.output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let combined = format!("{stdout}{stderr}").trim().to_string();

    if !out.status.success() {
        return Err(Error::Message(if combined.is_empty() {
            format!("échec de la bascule vers {id}")
        } else {
            combined
        }));
    }

    if restart
        && !list_desktop_shells(paths)?
            .iter()
            .any(|s| s.id == id && s.active)
    {
        return Err(Error::Message(format!(
            "Bureau {id} non confirmé par Hyprland."
        )));
    }
    Ok(DesktopShellSwitchReport {
        id: id.to_string(),
        applied: true,
        restarted: restart,
        writes_active_files: true,
        reason: if restart {
            "bureau visible"
        } else {
            "raccourcis configurés, bureau inchangé"
        }
        .into(),
        output: combined,
    })
}

fn validate_shell_id(id: &str) -> Result<()> {
    if id.len() > 64
        || !id.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        || matches!(id, "active" | "common" | "backups")
        || id.contains("..")
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(Error::Message(format!(
            "identifiant de shell invalide : {id}"
        )));
    }
    Ok(())
}

fn xdg_config_root(paths: &AppPaths) -> PathBuf {
    paths
        .config
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| paths.home.join(".config"))
}

fn shells_root(paths: &AppPaths) -> PathBuf {
    if let Ok(over) = std::env::var("OMARCHY_SHELLS_HOME") {
        if !over.trim().is_empty() {
            return PathBuf::from(over);
        }
    }
    xdg_config_root(paths).join("omarchy/shells")
}

fn find_omarchy_shells_bin(paths: &AppPaths) -> Option<PathBuf> {
    let local = paths.home.join(".local/bin/omarchy-shells");
    if local.is_file() {
        return Some(local);
    }
    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join("omarchy-shells");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn parse_manifest_conf(path: &Path) -> Result<BTreeMap<String, String>> {
    let content = fs::read_to_string(path)?;
    let mut map = BTreeMap::new();
    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_string();
            let val = v.trim();
            let unquoted = if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
                || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
            {
                val[1..val.len() - 1].to_string()
            } else {
                val.to_string()
            };
            map.insert(key, unquoted);
        }
    }
    Ok(map)
}
