//! Hôte de plugins. La déclaration n'accorde rien. Le runtime WASM n'est pas choisi,
//! donc le module n'est pas exécuté et aucune capacité n'atteint le disque.

use std::fs;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::id::check_id;
use crate::paths::AppPaths;
use crate::storage::Store;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPluginFile {
    schema_version: u32,
    plugin: RawPlugin,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPlugin {
    id: String,
    name: String,
    #[allow(dead_code)]
    version: String,
    api: String,
    artifact: RawArtifact,
    #[serde(default)]
    #[allow(dead_code)]
    adapters: Vec<RawAdapter>,
    #[serde(default)]
    capabilities: Vec<RawCapability>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct RawAdapter {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawArtifact {
    path: String,
    sha256: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCapability {
    name: String,
}

#[derive(Debug, serde::Serialize)]
pub struct PluginCall {
    pub plugin_id: String,
    pub capability: String,
    pub granted: bool,
    pub executed: bool,
    pub writes_active_files: bool,
    pub detail: String,
}

pub fn register(paths: &AppPaths, store: &Store, manifest: &Path) -> Result<String> {
    let text = fs::read_to_string(manifest)?;
    let raw: RawPluginFile = toml::from_str(&text).map_err(|err| Error::Manifest(err.to_string()))?;
    if raw.schema_version != 1 {
        return Err(Error::UnknownSchema(raw.schema_version));
    }
    if raw.plugin.api != "1" {
        return Err(Error::Message(format!(
            "api de plugin {} refusée",
            raw.plugin.api
        )));
    }
    check_id(&raw.plugin.id, "plugin.id")?;
    if raw.plugin.name.trim().is_empty() {
        return Err(Error::Manifest("plugin.name est vide".into()));
    }
    if raw.plugin.artifact.path.contains("..") || raw.plugin.artifact.path.starts_with('/') {
        return Err(Error::Manifest("chemin d'artefact refusé".into()));
    }
    let artifact = manifest
        .parent()
        .unwrap_or(Path::new("."))
        .join(&raw.plugin.artifact.path);
    if artifact.is_file() {
        let bytes = fs::read(&artifact)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let digest = hex_encode(&hasher.finalize());
        if digest != raw.plugin.artifact.sha256 {
            return Err(Error::Message("empreinte de l'artefact refusée".into()));
        }
    }
    let declared = raw
        .plugin
        .capabilities
        .iter()
        .map(|item| item.name.as_str())
        .collect::<Vec<_>>()
        .join(",");
    store.record_plugin(&raw.plugin.id, &raw.plugin.artifact.sha256, &declared)?;
    let _ = paths;
    Ok(raw.plugin.id)
}

pub fn call(store: &Store, plugin_id: &str, capability: &str, target: &Path) -> Result<PluginCall> {
    let grants = store.granted_capabilities(plugin_id)?;
    let granted = grants.iter().any(|item| item == capability);
    if target.exists() {
        return Err(Error::Message("la cible de preuve existe déjà".into()));
    }
    if !granted {
        return Ok(PluginCall {
            plugin_id: plugin_id.to_string(),
            capability: capability.to_string(),
            granted: false,
            executed: false,
            writes_active_files: false,
            detail: "capacité non accordée. La déclaration du manifeste ne suffit pas.".into(),
        });
    }
    Ok(PluginCall {
        plugin_id: plugin_id.to_string(),
        capability: capability.to_string(),
        granted: true,
        executed: false,
        writes_active_files: false,
        detail: "capacité accordée, mais le runtime WASM n'est pas choisi : le module n'est pas exécuté.".into(),
    })
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
