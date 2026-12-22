//! Catalogue communautaire (index TOML schéma 1).
//! Aucune requête réseau périodique : l'utilisateur consulte l'index local,
//! puis importe une entrée dans l'espace de revue (jamais en application directe).

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::id::check_id;
use crate::import::{self, ImportReport};
use crate::paths::AppPaths;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub source: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCatalog {
    schema_version: u32,
    #[serde(default)]
    entries: Vec<CatalogEntry>,
}

pub fn list(paths: &AppPaths, query: Option<&str>) -> Result<Vec<CatalogEntry>> {
    let index = paths.catalog_index_path();
    if !index.is_file() {
        return Ok(Vec::new());
    }
    let raw = load(&index)?;
    let needle = query.unwrap_or("").trim().to_ascii_lowercase();
    let mut entries: Vec<CatalogEntry> = raw
        .entries
        .into_iter()
        .filter(|entry| {
            if needle.is_empty() {
                return true;
            }
            entry.id.to_ascii_lowercase().contains(&needle)
                || entry.name.to_ascii_lowercase().contains(&needle)
                || entry.description.to_ascii_lowercase().contains(&needle)
                || entry
                    .tags
                    .iter()
                    .any(|tag| tag.to_ascii_lowercase().contains(&needle))
        })
        .collect();
    entries.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(entries)
}

pub fn import_entry(paths: &AppPaths, id: &str) -> Result<ImportReport> {
    check_id(id, "catalog.id")?;
    let entry = list(paths, None)?
        .into_iter()
        .find(|item| item.id == id)
        .ok_or_else(|| Error::Message(format!("entrée de catalogue introuvable : {id}")))?;
    if !entry.sha256.is_empty() {
        let source_path = Path::new(&entry.source);
        if source_path.is_file() {
            let bytes = fs::read(source_path)?;
            let digest = format!("{:x}", Sha256::digest(&bytes));
            if digest != entry.sha256 {
                return Err(Error::Message(format!(
                    "empreinte SHA-256 du catalogue refusée pour {id}"
                )));
            }
        }
    }
    import::run(paths, &entry.source)
}

fn load(path: &Path) -> Result<RawCatalog> {
    let text = fs::read_to_string(path)?;
    let raw: RawCatalog = toml::from_str(&text).map_err(|err| Error::Manifest(err.to_string()))?;
    if raw.schema_version != 1 {
        return Err(Error::UnknownSchema(raw.schema_version));
    }
    let mut seen = std::collections::BTreeSet::new();
    for entry in &raw.entries {
        check_id(&entry.id, "catalog.entries.id")?;
        if !seen.insert(entry.id.clone()) {
            return Err(Error::Manifest(format!(
                "entrée de catalogue en double : {}",
                entry.id
            )));
        }
        if entry.name.trim().is_empty() || entry.source.trim().is_empty() {
            return Err(Error::Manifest(format!(
                "entrée de catalogue incomplète : {}",
                entry.id
            )));
        }
    }
    Ok(raw)
}
