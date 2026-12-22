use crate::error::{Error, Result};

pub fn check_id(value: &str, field: &str) -> Result<()> {
    let mut chars = value.chars();
    let Some(first) = chars.next() else {
        return Err(Error::Manifest(format!("{field} est vide")));
    };
    if !first.is_ascii_lowercase() && !first.is_ascii_digit() {
        return Err(Error::Manifest(format!(
            "{field} doit commencer par une lettre minuscule ou un chiffre"
        )));
    }
    if !value.is_ascii() || value.len() > 64 {
        return Err(Error::Manifest(format!("{field} dépasse le format d'identifiant")));
    }
    if !value
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '_' || c == '-')
    {
        return Err(Error::Manifest(format!(
            "{field} contient un caractère interdit"
        )));
    }
    Ok(())
}

pub fn check_semver(value: &str) -> Result<()> {
    let version = value.split_once('+').map(|(v, _)| v).unwrap_or(value);
    let (core, _pre) = version.split_once('-').unwrap_or((version, ""));
    let mut parts = core.split('.');
    let ok = parts.clone().count() == 3
        && parts.all(|part| {
            !part.is_empty()
                && part.chars().all(|c| c.is_ascii_digit())
                && (part == "0" || !part.starts_with('0'))
        });
    if !ok {
        return Err(Error::Manifest(format!(
            "version SemVer attendue, reçu {value}"
        )));
    }
    Ok(())
}

pub fn check_internal_path(value: &str) -> Result<()> {
    if value.is_empty() || value.starts_with('/') || value.contains('\\') || value.contains('\0') {
        return Err(Error::Manifest(format!("chemin interne refusé : {value}")));
    }
    if value.split('/').any(|part| part.is_empty() || part == "." || part == "..") {
        return Err(Error::Manifest(format!("chemin interne refusé : {value}")));
    }
    Ok(())
}

/// A native target must stay inside the user home after `~` expansion and lexical `..` removal.
pub fn check_target(target: &str, home: &std::path::Path) -> Result<()> {
    if target.contains('\0') || target.contains('\\') {
        return Err(Error::Manifest(format!("cible refusée : {target}")));
    }
    let expanded = if let Some(rest) = target.strip_prefix("~/") {
        home.join(rest)
    } else if target == "~" {
        home.to_path_buf()
    } else if target.starts_with('/') {
        std::path::PathBuf::from(target)
    } else {
        return Err(Error::Manifest(format!(
            "la cible doit être absolue ou commencer par ~/ : {target}"
        )));
    };
    let lexical = lexical_clean(&expanded);
    if !lexical.starts_with(home) {
        return Err(Error::Manifest(format!(
            "la cible sort du répertoire utilisateur : {target}"
        )));
    }
    if expanded.exists() {
        let real = expanded.canonicalize()?;
        let real_home = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
        if !real.starts_with(&real_home) {
            return Err(Error::Manifest(format!(
                "la cible résolue sort du répertoire utilisateur : {target}"
            )));
        }
    }
    Ok(())
}

fn lexical_clean(path: &std::path::Path) -> std::path::PathBuf {
    let mut out = std::path::PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                out.pop();
            }
            other => out.push(other),
        }
    }
    out
}
