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
    pub source_sha256: Option<String>,
    pub target_sha256: Option<String>,
    pub relation: String,
    pub review_required: bool,
    pub blocks_apply: bool,
    pub validation: Validation,
    pub unified_diff: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_content: Option<String>,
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
        "wm.hyprland" => validate_hyprland(path, &text),
        "bar.waybar" => validate_waybar(path, &text),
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
    let (relation, review_required, mut blocks_apply, unified_diff, merged_content) =
        match (&source_text, &target_text) {
            (None, _) => ("source_missing".into(), true, true, String::new(), None),
            (_, Some(None)) | (Some(None), _) => {
                ("unreadable".into(), true, true, String::new(), None)
            }
            (Some(Some(text)), None) => ("target_missing".into(), true, false, diff::unified("", text), None),
            (Some(Some(source_text)), Some(Some(target_text))) if source_text == target_text => {
                ("identical".into(), false, false, String::new(), None)
            }
            (Some(Some(source_text)), Some(Some(target_text))) if strategy == "merge" => {
                match try_merge(adapter, target_text, source_text) {
                    Some(Ok(merged)) if merged == *target_text => {
                        ("identical".into(), false, false, String::new(), None)
                    }
                    Some(Ok(merged)) => (
                        "merged".into(),
                        true,
                        false,
                        diff::unified(target_text, &merged),
                        Some(merged),
                    ),
                    Some(Err(_)) | None => (
                        "merge_conflict".into(),
                        true,
                        true,
                        diff::unified(target_text, source_text),
                        None,
                    ),
                }
            }
            (Some(Some(source_text)), Some(Some(target_text))) => (
                "differs".into(),
                true,
                false,
                diff::unified(target_text, source_text),
                None,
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
        // Hash the bytes actually compared, including changes outside a truncated diff.
        source_sha256: source_text.flatten().map(|s| crate::transaction::sha256_bytes(s.as_bytes())),
        target_sha256: target_text.flatten().map(|s| crate::transaction::sha256_bytes(s.as_bytes())),
        relation,
        review_required,
        blocks_apply,
        validation,
        unified_diff,
        merged_content,
    })
}

fn try_merge(adapter: &str, target: &str, source: &str) -> Option<std::result::Result<String, Vec<String>>> {
    match adapter {
        "prompt.starship" => Some(merge_starship(target, source)),
        "terminal.kitty" => Some(merge_kitty(target, source)),
        "bar.waybar" => Some(merge_waybar(target, source)),
        _ => None,
    }
}

fn validate_hyprland(path: &Path, text: &str) -> Validation {
    let mut depth: i32 = 0;
    for (index, line) in text.lines().enumerate() {
        let code = line.split('#').next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }
        if code.ends_with('{') {
            depth += 1;
            continue;
        }
        if code == "}" {
            depth -= 1;
            if depth < 0 {
                return Validation {
                    path: path.display().to_string(),
                    status: "invalid".into(),
                    detail: format!("ligne {} : accolade fermante inattendue", index + 1),
                };
            }
            continue;
        }
        if !code.contains('=') {
            return Validation {
                path: path.display().to_string(),
                status: "invalid".into(),
                detail: format!("ligne {} : affectation '=' attendue", index + 1),
            };
        }
    }
    if depth != 0 {
        return Validation {
            path: path.display().to_string(),
            status: "invalid".into(),
            detail: "accolade non fermée dans hyprland.conf".into(),
        };
    }
    Validation {
        path: path.display().to_string(),
        status: "valid".into(),
        detail: "syntaxe Hyprland lue".into(),
    }
}

fn strip_jsonc_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let mut in_string = false;
        let mut escaped = false;
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let ch = chars[i];
            if escaped {
                out.push(ch);
                escaped = false;
                i += 1;
                continue;
            }
            if ch == '\\' && in_string {
                out.push(ch);
                escaped = true;
                i += 1;
                continue;
            }
            if ch == '"' {
                in_string = !in_string;
                out.push(ch);
                i += 1;
                continue;
            }
            if !in_string && ch == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
                break;
            }
            out.push(ch);
            i += 1;
        }
        out.push('\n');
    }
    out
}

fn validate_waybar(path: &Path, text: &str) -> Validation {
    let cleaned = strip_jsonc_comments(text);
    match serde_json::from_str::<serde_json::Value>(&cleaned) {
        Ok(serde_json::Value::Object(_)) => Validation {
            path: path.display().to_string(),
            status: "valid".into(),
            detail: "JSON/JSONC Waybar lu".into(),
        },
        Ok(_) => Validation {
            path: path.display().to_string(),
            status: "invalid".into(),
            detail: "la racine Waybar doit être un objet JSON".into(),
        },
        Err(err) => Validation {
            path: path.display().to_string(),
            status: "invalid".into(),
            detail: err.to_string(),
        },
    }
}

fn merge_waybar(target: &str, source: &str) -> std::result::Result<String, Vec<String>> {
    let mut base: serde_json::Value =
        serde_json::from_str(&strip_jsonc_comments(target)).map_err(|err| vec![err.to_string()])?;
    let incoming: serde_json::Value =
        serde_json::from_str(&strip_jsonc_comments(source)).map_err(|err| vec![err.to_string()])?;
    let mut conflicts = Vec::new();
    merge_json_value("", &mut base, incoming, &mut conflicts);
    if !conflicts.is_empty() {
        return Err(conflicts);
    }
    serde_json::to_string_pretty(&base)
        .map(|text| format!("{text}\n"))
        .map_err(|err| vec![err.to_string()])
}

fn merge_json_value(
    prefix: &str,
    base: &mut serde_json::Value,
    incoming: serde_json::Value,
    conflicts: &mut Vec<String>,
) {
    match (base, incoming) {
        (serde_json::Value::Object(base_map), serde_json::Value::Object(incoming_map)) => {
            for (key, value) in incoming_map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                match base_map.get_mut(&key) {
                    None => {
                        base_map.insert(key, value);
                    }
                    Some(existing) if existing == &value => {}
                    Some(existing @ serde_json::Value::Object(_)) if value.is_object() => {
                        merge_json_value(&path, existing, value, conflicts);
                    }
                    Some(_) => conflicts.push(path),
                }
            }
        }
        (existing, incoming) if *existing == incoming => {}
        _ => conflicts.push(prefix.to_string()),
    }
}

fn merge_starship(target: &str, source: &str) -> std::result::Result<String, Vec<String>> {
    let mut base: toml::Value = toml::from_str(target).map_err(|err| vec![err.to_string()])?;
    let incoming: toml::Value = toml::from_str(source).map_err(|err| vec![err.to_string()])?;
    let mut conflicts = Vec::new();
    merge_toml_value("", &mut base, incoming, &mut conflicts);
    if !conflicts.is_empty() {
        return Err(conflicts);
    }
    toml::to_string_pretty(&base).map_err(|err| vec![err.to_string()])
}

fn merge_toml_value(
    prefix: &str,
    base: &mut toml::Value,
    incoming: toml::Value,
    conflicts: &mut Vec<String>,
) {
    match (base, incoming) {
        (toml::Value::Table(base_map), toml::Value::Table(incoming_map)) => {
            for (key, value) in incoming_map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                match base_map.get_mut(&key) {
                    None => {
                        base_map.insert(key, value);
                    }
                    Some(existing) if existing == &value => {}
                    Some(existing @ toml::Value::Table(_)) if value.is_table() => {
                        merge_toml_value(&path, existing, value, conflicts);
                    }
                    Some(_) => conflicts.push(path),
                }
            }
        }
        (existing, incoming) if *existing == incoming => {}
        _ => conflicts.push(prefix.to_string()),
    }
}

fn merge_kitty(target: &str, source: &str) -> std::result::Result<String, Vec<String>> {
    let mut existing = std::collections::BTreeMap::new();
    for line in target.lines() {
        if let Some((key, value)) = parse_kitty_line(line) {
            existing.insert(key.to_string(), value.to_string());
        }
    }
    let mut additions = Vec::new();
    let mut conflicts = Vec::new();
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = parse_kitty_line(trimmed) else {
            return Err(vec![format!("ligne Kitty invalide : {trimmed}")]);
        };
        match existing.get(key) {
            None => {
                existing.insert(key.to_string(), value.to_string());
                additions.push(format!("{key} {value}"));
            }
            Some(current) if current == value => {}
            Some(_) => conflicts.push(key.to_string()),
        }
    }
    if !conflicts.is_empty() {
        return Err(conflicts);
    }
    let mut out = target.to_string();
    if !additions.is_empty() {
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        for line in additions {
            out.push_str(&line);
            out.push('\n');
        }
    }
    Ok(out)
}

fn parse_kitty_line(line: &str) -> Option<(&str, &str)> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let mut parts = trimmed.splitn(2, char::is_whitespace);
    let key = parts.next()?.trim();
    let value = parts.next()?.trim();
    if key.is_empty() || value.is_empty() {
        return None;
    }
    Some((key, value))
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
