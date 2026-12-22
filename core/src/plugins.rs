//! Hôte de plugins WASM isolés (runtime pur Rust `wasmi`).
//! La déclaration du manifeste n'accorde rien : l'octroi est décidé par l'hôte,
//! sans accès disque/réseau/processus, avec limite de fuel et de mémoire.

use std::fs;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::id::check_id;
use crate::paths::AppPaths;
use crate::storage::Store;

const MAX_FUEL: u64 = 100_000;
const MAX_MEMORY_BYTES: usize = 1024 * 1024;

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
    pub exit_code: Option<i32>,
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
        verify_sha256(&artifact, &raw.plugin.artifact.sha256)?;
    }
    let declared = raw
        .plugin
        .capabilities
        .iter()
        .map(|item| item.name.as_str())
        .collect::<Vec<_>>()
        .join(",");
    store.record_plugin(
        &raw.plugin.id,
        &raw.plugin.artifact.sha256,
        &declared,
        &artifact.display().to_string(),
    )?;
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
            exit_code: None,
            writes_active_files: false,
            detail: "capacité non accordée. La déclaration du manifeste ne suffit pas.".into(),
        });
    }
    let Some((artifact_path, expected_sha256)) = store.plugin_artifact(plugin_id)? else {
        return Err(Error::Message(format!("plugin introuvable : {plugin_id}")));
    };
    let artifact = Path::new(&artifact_path);
    if !artifact.is_file() {
        return Ok(PluginCall {
            plugin_id: plugin_id.to_string(),
            capability: capability.to_string(),
            granted: true,
            executed: false,
            exit_code: None,
            writes_active_files: false,
            detail: "artefact plugin.wasm absent : module non exécuté.".into(),
        });
    }
    let code = execute_sandboxed(artifact, &expected_sha256)?;
    Ok(PluginCall {
        plugin_id: plugin_id.to_string(),
        capability: capability.to_string(),
        granted: true,
        executed: true,
        exit_code: Some(code),
        writes_active_files: false,
        detail: format!("module WASM exécuté en bac à sable wasmi (code={code})"),
    })
}

fn execute_sandboxed(artifact: &Path, expected_sha256: &str) -> Result<i32> {
    let bytes = verify_sha256(artifact, expected_sha256)?;
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    let engine = wasmi::Engine::new(&config);
    let module = wasmi::Module::new(&engine, &bytes[..])
        .map_err(|err| Error::Message(format!("module WASM invalide : {err}")))?;
    let limits = wasmi::StoreLimitsBuilder::new()
        .memory_size(MAX_MEMORY_BYTES)
        .build();
    let mut store = wasmi::Store::new(&engine, limits);
    store.limiter(|state| state);
    store
        .set_fuel(MAX_FUEL)
        .map_err(|err| Error::Message(format!("fuel WASM refusé : {err}")))?;
    let linker = <wasmi::Linker<wasmi::StoreLimits>>::new(&engine);
    let instance = linker
        .instantiate(&mut store, &module)
        .map_err(|err| Error::Message(format!("isolation WASM : import refusé ({err})")))?
        .start(&mut store)
        .map_err(|err| Error::Message(format!("démarrage WASM refusé : {err}")))?;
    let func = instance
        .get_typed_func::<(), i32>(&store, "validate")
        .map_err(|err| Error::Message(format!("export validate() absent : {err}")))?;
    func.call(&mut store, ())
        .map_err(|err| Error::Message(format!("exécution WASM interrompue : {err}")))
}

fn verify_sha256(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let digest = hex_encode(&hasher.finalize());
    if digest != expected {
        return Err(Error::Message("empreinte de l'artefact refusée".into()));
    }
    Ok(bytes)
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
