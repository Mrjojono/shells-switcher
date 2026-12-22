use std::fs;
use std::path::Path;

use serde::Serialize;

use crate::error::Result;
use crate::manifest::profile::sha256_file;
use crate::registry::{self, BuiltinComponent};

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DetectedComponent {
    pub id: String,
    pub adapter: String,
    pub origin: &'static str,
    pub install_state: String,
    pub detect_state: String,
    pub version: String,
    pub executable: String,
    pub files: Vec<DetectedFile>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DetectedFile {
    pub path: String,
    pub content_sha256: Option<String>,
    pub config_state: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct EnvironmentFacts {
    pub os_id: String,
    pub os_version: String,
    pub arch: String,
    pub package_managers: Vec<String>,
}

pub fn detect_environment() -> EnvironmentFacts {
    let (os_id, os_version) = read_os_release();
    EnvironmentFacts {
        os_id,
        os_version,
        arch: std::env::consts::ARCH.to_string(),
        package_managers: detect_package_managers(),
    }
}

pub fn detect_components(home: &Path) -> Result<Vec<DetectedComponent>> {
    registry::BUILTINS
        .iter()
        .map(|builtin| detect_one(builtin, home))
        .collect()
}

fn detect_one(builtin: &BuiltinComponent, home: &Path) -> Result<DetectedComponent> {
    let executable = find_bin(builtin.bins);
    let installed = executable.is_some();
    let mut files = Vec::new();
    for relative in builtin.config_from_home {
        let path = home.join(relative);
        if !path.exists() {
            continue;
        }
        let (hash, state) = match sha256_file(&path) {
            Ok(hash) => (Some(hash), "configured".to_string()),
            Err(_) => (None, "invalid".to_string()),
        };
        files.push(DetectedFile {
            path: path.display().to_string(),
            content_sha256: hash,
            config_state: state,
        });
    }
    Ok(DetectedComponent {
        id: builtin.id.to_string(),
        adapter: builtin.adapter.to_string(),
        origin: "builtin",
        install_state: if installed { "installed" } else { "missing" }.into(),
        detect_state: if installed { "detected" } else { "not_detected" }.into(),
        version: String::new(),
        executable: executable.unwrap_or_default(),
        files,
    })
}

fn find_bin(names: &[&str]) -> Option<String> {
    let path = std::env::var_os("PATH")?;
    for name in names {
        for dir in std::env::split_paths(&path) {
            let candidate = dir.join(name);
            if is_executable(&candidate) {
                return Some(candidate.display().to_string());
            }
        }
    }
    None
}

fn is_executable(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn detect_package_managers() -> Vec<String> {
    const NAMES: &[&str] = &["pacman", "apt", "dnf", "zypper", "flatpak", "nix"];
    NAMES
        .iter()
        .filter(|name| find_bin(&[*name]).is_some())
        .map(|name| (*name).to_string())
        .collect()
}

fn read_os_release() -> (String, String) {
    let Ok(text) = fs::read_to_string("/etc/os-release") else {
        return ("linux".into(), String::new());
    };
    let mut id = String::from("linux");
    let mut version = String::new();
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("ID=") {
            id = unquote(value);
        } else if let Some(value) = line.strip_prefix("VERSION_ID=") {
            version = unquote(value);
        }
    }
    (id, version)
}

fn unquote(value: &str) -> String {
    value.trim().trim_matches('"').to_string()
}

