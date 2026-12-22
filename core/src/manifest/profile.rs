use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::id::{check_id, check_internal_path, check_semver, check_target};
use crate::registry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Presence {
    Enabled,
    Disabled,
    Inherit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Strategy {
    Replace,
    Merge,
    Symlink,
    Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum DependencyKind {
    Required,
    Optional,
    Technical,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProfileDefinition {
    pub schema_version: u32,
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub parent: Option<String>,
    pub parents: Vec<String>,
    pub platforms: Vec<String>,
    pub architectures: Vec<String>,
    pub distros: Vec<String>,
    pub components: Vec<ProfileComponent>,
    pub machine_overrides: Vec<MachineOverride>,
    pub overrides: Vec<TokenOverride>,
    pub provenance_kind: String,
    pub provenance_url: String,
    pub content_sha256: String,
    pub manifest_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ProfileComponent {
    pub id: String,
    pub adapter: String,
    pub presence: Presence,
    pub configuration: Option<ComponentConfig>,
    pub dependencies: Vec<Dependency>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct ComponentConfig {
    pub source: String,
    pub target: String,
    pub strategy: Strategy,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Dependency {
    pub id: String,
    pub kind: DependencyKind,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct MachineOverride {
    pub match_os: String,
    pub component: String,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct TokenOverride {
    pub token: String,
    pub component: String,
    pub scope: String,
    pub value: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProfile {
    schema_version: u32,
    profile: RawProfileBody,
    compatibility: RawCompatibility,
    #[serde(default)]
    components: Vec<RawComponent>,
    #[serde(default)]
    machine_overrides: Vec<RawMachineOverride>,
    #[serde(default)]
    overrides: Vec<RawOverride>,
    #[serde(default)]
    secrets: Vec<RawSecret>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawProfileBody {
    id: String,
    name: String,
    version: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    parent: Option<RawParent>,
    #[serde(default)]
    parents: Vec<String>,
    #[serde(default)]
    metadata: Option<RawMetadata>,
    #[serde(default)]
    provenance: Option<RawProvenance>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawParent {
    id: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct RawMetadata {
    #[serde(default)]
    authors: Vec<String>,
    #[serde(default)]
    categories: Vec<String>,
    #[serde(default)]
    license: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct RawProvenance {
    kind: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    revision: String,
    #[serde(default)]
    imported_at: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawCompatibility {
    platforms: Vec<String>,
    architectures: Vec<String>,
    #[serde(default)]
    distros: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawComponent {
    id: String,
    adapter: String,
    presence: Presence,
    #[serde(default)]
    configuration: Option<RawConfiguration>,
    #[serde(default)]
    dependencies: Vec<RawDependency>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawConfiguration {
    source: String,
    target: String,
    strategy: Strategy,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawDependency {
    id: String,
    kind: DependencyKind,
    #[serde(default)]
    version: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawMachineOverride {
    match_os: String,
    component: String,
    target: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOverride {
    token: String,
    #[serde(default)]
    component: String,
    scope: String,
    value: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct RawSecret {
    path: String,
    #[serde(default)]
    reason: String,
}

impl ProfileDefinition {
    pub fn load(path: &Path, home: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            return Err(Error::Manifest("BOM UTF-8 refusé".into()));
        }
        let text = String::from_utf8(bytes.clone())
            .map_err(|_| Error::Manifest("le manifeste n'est pas de l'UTF-8".into()))?;
        let raw: RawProfile = toml::from_str(&text).map_err(|err| Error::Manifest(err.to_string()))?;
        validate_raw(&raw, home)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let content_sha256 = hex_encode(&hasher.finalize());
        let mut parents = Vec::new();
        if let Some(parent) = &raw.profile.parent {
            parents.push(parent.id.clone());
        }
        for item in &raw.profile.parents {
            if !parents.contains(item) {
                parents.push(item.clone());
            }
        }
        Ok(Self {
            schema_version: raw.schema_version,
            id: raw.profile.id,
            name: raw.profile.name,
            version: raw.profile.version,
            description: raw.profile.description,
            parent: raw.profile.parent.map(|parent| parent.id),
            parents,
            platforms: raw.compatibility.platforms,
            architectures: raw.compatibility.architectures,
            distros: raw.compatibility.distros,
            components: raw
                .components
                .into_iter()
                .map(|component| ProfileComponent {
                    id: component.id,
                    adapter: component.adapter,
                    presence: component.presence,
                    configuration: component.configuration.map(|config| ComponentConfig {
                        source: config.source,
                        target: config.target,
                        strategy: config.strategy,
                    }),
                    dependencies: component
                        .dependencies
                        .into_iter()
                        .map(|dep| Dependency {
                            id: dep.id,
                            kind: dep.kind,
                            version: dep.version,
                        })
                        .collect(),
                })
                .collect(),
            machine_overrides: raw
                .machine_overrides
                .into_iter()
                .map(|item| MachineOverride {
                    match_os: item.match_os,
                    component: item.component,
                    target: item.target,
                })
                .collect(),
            overrides: raw
                .overrides
                .into_iter()
                .map(|item| TokenOverride {
                    token: item.token,
                    component: item.component,
                    scope: item.scope,
                    value: item.value,
                })
                .collect(),
            provenance_kind: raw
                .profile
                .provenance
                .as_ref()
                .map(|item| item.kind.clone())
                .unwrap_or_default(),
            provenance_url: raw
                .profile
                .provenance
                .as_ref()
                .map(|item| item.url.clone())
                .unwrap_or_default(),
            content_sha256,
            manifest_path: path.to_path_buf(),
        })
    }
}

fn validate_raw(raw: &RawProfile, home: &Path) -> Result<()> {
    if raw.schema_version != 1 {
        return Err(Error::UnknownSchema(raw.schema_version));
    }
    check_id(&raw.profile.id, "profile.id")?;
    if raw.profile.name.trim().is_empty() {
        return Err(Error::Manifest("profile.name est vide".into()));
    }
    check_semver(&raw.profile.version)?;
    if let Some(parent) = &raw.profile.parent {
        check_id(&parent.id, "profile.parent.id")?;
        if parent.id == raw.profile.id {
            return Err(Error::Cycle(raw.profile.id.clone()));
        }
    }
    for parent in &raw.profile.parents {
        check_id(parent, "profile.parents")?;
        if parent == &raw.profile.id {
            return Err(Error::Cycle(raw.profile.id.clone()));
        }
    }
    if let Some(metadata) = &raw.profile.metadata {
        let _ = metadata;
    }
    if let Some(provenance) = &raw.profile.provenance {
        if !matches!(
            provenance.kind.as_str(),
            "local" | "git" | "archive" | "url" | "package"
        ) {
            return Err(Error::Manifest(format!(
                "provenance.kind inconnu : {}",
                provenance.kind
            )));
        }
        if !provenance.imported_at.is_empty() && !is_utc_timestamp(&provenance.imported_at) {
            return Err(Error::Manifest(
                "imported_at doit être une date UTC se terminant par Z".into(),
            ));
        }
    }
    if !raw.compatibility.platforms.iter().any(|item| item == "linux") {
        return Err(Error::Manifest(
            "compatibility.platforms doit contenir linux".into(),
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    for component in &raw.components {
        check_id(&component.id, "components.id")?;
        check_id(&component.adapter, "components.adapter")?;
        if !seen.insert(component.id.clone()) {
            return Err(Error::Manifest(format!(
                "composant en double : {}",
                component.id
            )));
        }
        match (&component.presence, &component.configuration) {
            (Presence::Enabled, None) if registry::adapter_has_files(&component.adapter) => {
                return Err(Error::Manifest(format!(
                    "{} activé sans configuration",
                    component.id
                )));
            }
            _ => {}
        }
        if let Some(config) = &component.configuration {
            check_internal_path(&config.source)?;
            check_target(&config.target, home)?;
        }
        for dep in &component.dependencies {
            check_id(&dep.id, "dependencies.id")?;
        }
    }
    for item in &raw.machine_overrides {
        check_id(&item.component, "machine_overrides.component")?;
        if item.match_os.is_empty() {
            return Err(Error::Manifest("match_os est vide".into()));
        }
        check_target(&item.target, home)?;
    }
    for item in &raw.overrides {
        if !matches!(item.scope.as_str(), "user" | "component") {
            return Err(Error::Manifest(format!("scope inconnu : {}", item.scope)));
        }
        if item.token.is_empty() || item.value.is_empty() {
            return Err(Error::Manifest("override incomplet".into()));
        }
        if !item.component.is_empty() {
            check_id(&item.component, "overrides.component")?;
        }
    }
    for secret in &raw.secrets {
        check_internal_path(&secret.path)?;
    }
    let _ = raw;
    Ok(())
}

fn is_utc_timestamp(value: &str) -> bool {
    let Some((date, time)) = value.split_once('T') else {
        return false;
    };
    let Some(time) = time.strip_suffix('Z') else {
        return false;
    };
    let mut dates = date.split('-');
    let mut times = time.split(':');
    dates.by_ref().count() == 3
        && times.clone().count() == 3
        && dates.all(|part| part.len() >= 2 && part.chars().all(|c| c.is_ascii_digit()))
        && times.all(|part| {
            let number = part.split('.').next().unwrap_or(part);
            number.len() == 2 && number.chars().all(|c| c.is_ascii_digit())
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

pub fn sha256_file(path: &Path) -> Result<String> {
    let bytes = fs::read(path)?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Ok(hex_encode(&hasher.finalize()))
}
