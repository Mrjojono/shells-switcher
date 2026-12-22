use std::fs;
use std::path::Path;
use std::process::Command;

use serde::Serialize;

use crate::diff;
use crate::error::Result;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Validation {
    pub path: String,
    pub status: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct FileDiff {
    pub component: String,
    pub strategy: String,
    pub source_path: String,
    pub target_path: String,
    pub relation: String,
    pub review_required: bool,
    pub blocks_apply: bool,
    pub validation: Validation,
    pub unified_diff: String,
}

pub fn validate_file(adapter: &str, path: &Path) -> Validation {
    if !path.is_file() {
        return Validation {
            path: path.display().to_string(),
            status: "missing".into(),
            detail: "fichier absent".into(),
        };
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            return Validation {
                path: path.display().to_string(),
                status: "invalid".into(),
                detail: format!("lecture impossible : {err}"),
            };
        }
    };
    if bytes.contains(&0) {
        return Validation {
            path: path.display().to_string(),
            status: "invalid".into(),
            detail: "le fichier contient un octet nul".into(),
        };
    }
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            return Validation {
                path: path.display().to_string(),
                status: "invalid".into(),
                detail: "le fichier n'est pas de l'UTF-8".into(),
            };
        }
    };
    match adapter {
        "prompt.starship" => validate_starship(path, &text),
        "terminal.kitty" => validate_kitty(path, &text),
        "shell.bash" => syntax_check(path, "bash", "-n"),
        "shell.zsh" => syntax_check(path, "zsh", "-n"),
        "shell.fish" => syntax_check(path, "fish", "-n"),
        _ => Validation {
            path: path.display().to_string(),
            status: "unverified".into(),
            detail: "aucun adaptateur ne sait valider ce fichier".into(),
        },
    }
}

pub fn compare(
    component: &str,
    adapter: &str,
    strategy: &str,
    source: &Path,
    target: &Path,
) -> Result<FileDiff> {
    let source_text = read_text(source)?;
    let target_text = read_text(target)?;
    let validation = if source.is_file() {
        validate_file(adapter, source)
    } else {
        Validation {
            path: source.display().to_string(),
            status: "missing".into(),
            detail: "la source du profil est absente".into(),
        }
    };
    let (relation, review_required, mut blocks_apply, unified_diff) =
        match (&source_text, &target_text) {
            (None, _) => ("source_missing".into(), true, true, String::new()),
            (_, Some(None)) | (Some(None), _) => {
                ("unreadable".into(), true, true, String::new())
            }
            (Some(_), None) => ("target_missing".into(), true, false, String::new()),
            (Some(Some(source_text)), Some(Some(target_text))) if source_text == target_text => {
                ("identical".into(), false, false, String::new())
            }
            (Some(Some(source_text)), Some(Some(target_text))) if strategy == "merge" => (
                "merge_conflict".into(),
                true,
                true,
                diff::unified(target_text, source_text),
            ),
            (Some(Some(source_text)), Some(Some(target_text))) => (
                "differs".into(),
                true,
                false,
                diff::unified(target_text, source_text),
            ),
        };
    if validation.status == "invalid" {
        blocks_apply = true;
    }
    Ok(FileDiff {
        component: component.to_string(),
        strategy: strategy.to_string(),
        source_path: source.display().to_string(),
        target_path: target.display().to_string(),
        relation,
        review_required,
        blocks_apply,
        validation,
        unified_diff,
    })
}

fn validate_starship(path: &Path, text: &str) -> Validation {
    match toml::from_str::<toml::Value>(text) {
        Ok(_) => Validation {
            path: path.display().to_string(),
            status: "valid".into(),
            detail: "TOML lu".into(),
        },
        Err(err) => Validation {
            path: path.display().to_string(),
            status: "invalid".into(),
            detail: err.to_string(),
        },
    }
}

fn validate_kitty(path: &Path, text: &str) -> Validation {
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.split_whitespace().count() < 2 {
            return Validation {
                path: path.display().to_string(),
                status: "invalid".into(),
                detail: format!("ligne {} : clé sans valeur", index + 1),
            };
        }
    }
    Validation {
        path: path.display().to_string(),
        status: "valid".into(),
        detail: "syntaxe Kitty lue".into(),
    }
}

fn syntax_check(path: &Path, program: &str, flag: &str) -> Validation {
    if which(program).is_none() {
        return Validation {
            path: path.display().to_string(),
            status: "unverified".into(),
            detail: format!("{program} est absent, la syntaxe n'est pas vérifiée"),
        };
    }
    match Command::new(program).arg(flag).arg(path).output() {
        Ok(output) if output.status.success() => Validation {
            path: path.display().to_string(),
            status: "valid".into(),
            detail: format!("{program} {flag} a accepté le fichier"),
        },
        Ok(output) => {
            let detail = String::from_utf8_lossy(&output.stderr);
            let detail = detail.trim();
            Validation {
                path: path.display().to_string(),
                status: "invalid".into(),
                detail: if detail.is_empty() {
                    format!("{program} {flag} a rejeté le fichier")
                } else {
                    detail.to_string()
                },
            }
        }
        Err(err) => Validation {
            path: path.display().to_string(),
            status: "unverified".into(),
            detail: err.to_string(),
        },
    }
}

fn which(program: &str) -> Option<std::path::PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path).find_map(|dir| {
        let candidate = dir.join(program);
        candidate.is_file().then_some(candidate)
    })
}

fn read_text(path: &Path) -> Result<Option<Option<String>>> {
    if !path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(path)?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok(Some(Some(text))),
        Err(_) => Ok(Some(None)),
    }
}

pub fn expand_home(target: &str, home: &Path) -> std::path::PathBuf {
    if let Some(rest) = target.strip_prefix("~/") {
        home.join(rest)
    } else if target == "~" {
        home.to_path_buf()
    } else {
        std::path::PathBuf::from(target)
    }
}
