//! Pont optionnel vers les shells de bureau Quickshell (`omarchy-shells`).
//!
//! Permet de lister les variantes installées dans `~/.config/omarchy/shells/`
//! (ex. `ii` / Illogical Impulse, `caelestia`, etc.) sans exécuter de shell,
//! et de déclencher un switch réel uniquement sur approbation explicite.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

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
    pub git: String,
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

    let active_id = resolve_active_id(&root);
    let qs_root = xdg_config_root(paths).join("quickshell");

    let mut entries = Vec::new();
    for entry in fs::read_dir(&root)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let dir_name = entry.file_name().to_string_lossy().to_string();
        if dir_name == "active" || dir_name == "common" || dir_name == "backups" || dir_name.starts_with('.') {
            continue;
        }
        let manifest_path = path.join("manifest.conf");
        if !manifest_path.is_file() {
            continue;
        }

        let kv = parse_manifest_conf(&manifest_path)?;
        let name = kv.get("NAME").cloned().filter(|s| !s.is_empty()).unwrap_or_else(|| dir_name.clone());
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
        let active = active_id.as_deref() == Some(dir_name.as_str());

        entries.push(DesktopShell {
            id: dir_name,
            name,
            description,
            qs_config,
            shell_path: shell_dir.display().to_string(),
            launch,
            active,
            installed,
            git,
        });
    }

    entries.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(entries)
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

    let binary = find_omarchy_shells_bin(paths).ok_or_else(|| {
        Error::Message(
            "binaire omarchy-shells introuvable (lance ./install.sh pour installer le switcher Quickshell)".into(),
        )
    })?;

    let mut cmd = Command::new(&binary);
    cmd.arg("use").arg(id);
    if !restart {
        cmd.arg("--no-restart");
    }
    cmd.env("OMARCHY_SHELLS_HOME", &root);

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

    Ok(DesktopShellSwitchReport {
        id: id.to_string(),
        applied: true,
        restarted: restart,
        writes_active_files: true,
        reason: "shell de bureau basculé".into(),
        output: combined,
    })
}

fn validate_shell_id(id: &str) -> Result<()> {
    if id.is_empty()
        || id.contains("..")
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(Error::Message(format!("identifiant de shell invalide : {id}")));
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

fn resolve_active_id(root: &Path) -> Option<String> {
    let link = root.join("active");
    let target = fs::read_link(&link).ok()?;
    target.file_name().map(|n| n.to_string_lossy().to_string())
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
