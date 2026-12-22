//! Contextes manuels. Un contexte référence un profil. Il n'en garde pas une copie
//! et ne change pas les fichiers actifs tant que l'application n'est pas approuvée.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};
use crate::id::check_id;
use crate::paths::AppPaths;

#[derive(Debug, Clone, Serialize)]
pub struct ContextView {
    pub id: String,
    pub name: String,
    pub profile: String,
    pub theme: String,
    pub profile_exists: bool,
    pub active: bool,
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawContextFile {
    schema_version: u32,
    context: RawContext,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawContext {
    id: String,
    name: String,
    profile: String,
    #[serde(default)]
    theme: String,
}

pub fn list(paths: &AppPaths, profiles: &[String]) -> Result<Vec<ContextView>> {
    let active = active_id(paths)?;
    let dir = paths.contexts_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let raw = load(&entry.path())?;
        let exists = profiles.iter().any(|id| id == &raw.context.profile);
        out.push(ContextView {
            id: raw.context.id.clone(),
            name: raw.context.name,
            profile: raw.context.profile.clone(),
            theme: raw.context.theme,
            profile_exists: exists,
            active: active.as_deref() == Some(raw.context.id.as_str()),
            note: if exists {
                String::new()
            } else {
                format!("profil introuvable : {}", raw.context.profile)
            },
        });
    }
    out.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(out)
}

pub fn create(paths: &AppPaths, id: &str, name: &str, profile: &str, theme: &str) -> Result<std::path::PathBuf> {
    check_id(id, "context.id")?;
    check_id(profile, "context.profile")?;
    if !theme.is_empty() {
        check_id(theme, "context.theme")?;
    }
    if name.trim().is_empty() || name.contains('"') || name.contains('\n') {
        return Err(Error::Manifest("context.name est refusé".into()));
    }
    let path = paths.contexts_dir().join(format!("{id}.toml"));
    if path.exists() {
        return Err(Error::Message(format!("le contexte {id} existe déjà")));
    }
    fs::create_dir_all(paths.contexts_dir())?;
    let theme_line = if theme.is_empty() {
        String::new()
    } else {
        format!("theme = \"{theme}\"\n")
    };
    fs::write(
        &path,
        format!(
            "schema_version = 1\n\n[context]\nid = \"{id}\"\nname = \"{name}\"\nprofile = \"{profile}\"\n{theme_line}"
        ),
    )?;
    load(&path)?;
    Ok(path)
}

pub fn select(paths: &AppPaths, id: &str, profile_exists: bool) -> Result<()> {
    if !profile_exists {
        return Err(Error::Message(
            "le contexte pointe vers un profil absent. Il n'est pas activé.".into(),
        ));
    }
    fs::write(paths.active_context_path(), format!("{id}\n"))?;
    Ok(())
}

fn load(path: &Path) -> Result<RawContextFile> {
    let text = fs::read_to_string(path)?;
    let raw: RawContextFile = toml::from_str(&text).map_err(|err| Error::Manifest(err.to_string()))?;
    if raw.schema_version != 1 {
        return Err(Error::UnknownSchema(raw.schema_version));
    }
    check_id(&raw.context.id, "context.id")?;
    check_id(&raw.context.profile, "context.profile")?;
    if !raw.context.theme.is_empty() {
        check_id(&raw.context.theme, "context.theme")?;
    }
    let expected = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("");
    if raw.context.id != expected {
        return Err(Error::Manifest(
            "l'identifiant du contexte ne correspond pas au fichier".into(),
        ));
    }
    Ok(raw)
}

pub fn active_id(paths: &AppPaths) -> Result<Option<String>> {
    let path = paths.active_context_path();
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(path)?;
    let id = text.trim();
    if id.is_empty() {
        return Ok(None);
    }
    check_id(id, "active-context")?;
    Ok(Some(id.to_string()))
}
