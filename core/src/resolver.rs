use std::collections::BTreeMap;

use serde::Serialize;

use crate::discovery::DetectedComponent;
use crate::error::{Error, Result};
use crate::manifest::profile::{Presence, ProfileDefinition, Strategy};
use crate::manifest::ProfileDefinition as Def;
use crate::registry;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResolvedProfile {
    pub id: String,
    pub chain: Vec<String>,
    pub components: Vec<ResolvedComponent>,
    pub desired: Vec<DesiredComponent>,
    pub compatibility: String,
    pub dependencies: Vec<ResolvedDependency>,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResolvedComponent {
    pub id: String,
    pub adapter: String,
    pub presence: String,
    pub defined_in: String,
    pub strategy: Option<String>,
    pub target: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct DesiredComponent {
    pub id: String,
    pub adapter: String,
    pub strategy: Option<String>,
    pub target: Option<String>,
    pub source: Option<String>,
    pub defined_in: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ResolvedDependency {
    pub id: String,
    pub kind: String,
    pub version_constraint: String,
    pub resolution: String,
}

struct Layer {
    id: String,
    adapter: String,
    presence: Presence,
    strategy: Option<Strategy>,
    target: Option<String>,
    source: Option<String>,
    defined_in: String,
    dependencies: Vec<(String, String, String)>,
}

pub(crate) fn profile_chain(
    root_id: &str,
    load: impl Fn(&str) -> Result<ProfileDefinition>,
) -> Result<Vec<ProfileDefinition>> {
    let mut chain_defs = Vec::new();
    let mut visiting = Vec::new();
    let mut visited = std::collections::BTreeSet::new();
    collect_chain(root_id, &load, &mut visiting, &mut visited, &mut chain_defs)?;
    Ok(chain_defs)
}

pub fn resolve(
    root_id: &str,
    load: impl Fn(&str) -> Result<ProfileDefinition>,
    os_id: &str,
    arch: &str,
    detected: &[DetectedComponent],
) -> Result<ResolvedProfile> {
    let chain_defs = profile_chain(root_id, load)?;
    let chain: Vec<String> = chain_defs.iter().map(|item| item.id.clone()).collect();

    let mut layers: BTreeMap<String, Layer> = BTreeMap::new();
    let mut notes = Vec::new();
    for definition in &chain_defs {
        apply_definition(definition, &mut layers, &mut notes);
        apply_machine_overrides(definition, os_id, &mut layers, &mut notes);
    }

    let leaf = chain_defs.last().expect("chain is non-empty");
    let compatibility = compatibility_of(leaf, arch);
    if compatibility == "unsupported" {
        notes.push(format!(
            "profil incompatible avec cette machine ({arch}, plateformes {:?})",
            leaf.platforms
        ));
    }
    let dependencies = dependencies_of(&layers, detected, &mut notes);
    let components = layers
        .values()
        .map(|layer| ResolvedComponent {
            id: layer.id.clone(),
            adapter: layer.adapter.clone(),
            presence: presence_name(layer.presence).into(),
            defined_in: layer.defined_in.clone(),
            strategy: layer.strategy.map(strategy_name).map(str::to_string),
            target: layer.target.clone(),
        })
        .collect();
    let desired = layers
        .values()
        .filter(|layer| layer.presence == Presence::Enabled)
        .map(|layer| DesiredComponent {
            id: layer.id.clone(),
            adapter: layer.adapter.clone(),
            strategy: layer.strategy.map(strategy_name).map(str::to_string),
            target: layer.target.clone(),
            source: layer.source.clone(),
            defined_in: layer.defined_in.clone(),
        })
        .collect();

    Ok(ResolvedProfile {
        id: root_id.to_string(),
        chain,
        components,
        desired,
        compatibility,
        dependencies,
        notes,
    })
}

fn collect_chain(
    id: &str,
    load: &impl Fn(&str) -> Result<ProfileDefinition>,
    visiting: &mut Vec<String>,
    visited: &mut std::collections::BTreeSet<String>,
    out: &mut Vec<ProfileDefinition>,
) -> Result<()> {
    if visiting.iter().any(|seen| seen == id) {
        return Err(Error::Cycle(visiting.join(" -> ") + " -> " + id));
    }
    if visited.contains(id) {
        return Ok(());
    }
    if visiting.len() > 32 {
        return Err(Error::Cycle(visiting.join(" -> ")));
    }
    visiting.push(id.to_string());
    let definition = load(id)?;
    for parent in &definition.parents {
        collect_chain(parent, load, visiting, visited, out)?;
    }
    visiting.pop();
    visited.insert(id.to_string());
    out.push(definition);
    Ok(())
}

fn apply_definition(definition: &Def, layers: &mut BTreeMap<String, Layer>, notes: &mut Vec<String>) {
    for component in &definition.components {
        match component.presence {
            Presence::Inherit => {
                if !layers.contains_key(&component.id) {
                    notes.push(format!(
                        "{} demande un héritage sans composant parent",
                        component.id
                    ));
                }
            }
            Presence::Disabled => {
                let layer = layers.entry(component.id.clone()).or_insert_with(|| Layer {
                    id: component.id.clone(),
                    adapter: component.adapter.clone(),
                    presence: Presence::Disabled,
                    strategy: None,
                    target: None,
                    source: None,
                    defined_in: definition.id.clone(),
                    dependencies: Vec::new(),
                });
                layer.presence = Presence::Disabled;
                layer.defined_in = definition.id.clone();
                layer.adapter = component.adapter.clone();
            }
            Presence::Enabled => {
                if !registry::known_adapter(&component.adapter) {
                    notes.push(format!(
                        "adaptateur absent : {}. Aucune fusion ni prévisualisation n'est inventée.",
                        component.adapter
                    ));
                }
                if component
                    .configuration
                    .as_ref()
                    .is_some_and(|config| config.strategy == Strategy::Merge)
                    && !registry::supports_merge(&component.adapter)
                {
                    notes.push(format!(
                        "{} demande une fusion que l'adaptateur ne fournit pas. L'application devra demander un choix.",
                        component.id
                    ));
                }
                layers.insert(
                    component.id.clone(),
                    Layer {
                        id: component.id.clone(),
                        adapter: component.adapter.clone(),
                        presence: Presence::Enabled,
                        strategy: component.configuration.as_ref().map(|config| config.strategy),
                        target: component.configuration.as_ref().map(|config| config.target.clone()),
                        source: component.configuration.as_ref().map(|config| config.source.clone()),
                        defined_in: definition.id.clone(),
                        dependencies: component
                            .dependencies
                            .iter()
                            .map(|dep| {
                                (
                                    dep.id.clone(),
                                    format!("{:?}", dep.kind).to_lowercase(),
                                    dep.version.clone(),
                                )
                            })
                            .collect(),
                    },
                );
            }
        }
    }
}

fn apply_machine_overrides(
    definition: &Def,
    os_id: &str,
    layers: &mut BTreeMap<String, Layer>,
    notes: &mut Vec<String>,
) {
    for item in &definition.machine_overrides {
        if item.match_os != os_id {
            continue;
        }
        match layers.get_mut(&item.component) {
            Some(layer) => {
                layer.target = Some(item.target.clone());
                notes.push(format!(
                    "cible locale {} pour {}",
                    item.target, item.component
                ));
            }
            None => notes.push(format!(
                "override machine ignoré, composant absent : {}",
                item.component
            )),
        }
    }
}

fn compatibility_of(definition: &Def, arch: &str) -> String {
    if !definition.platforms.iter().any(|item| item == "linux") {
        return "unsupported".into();
    }
    if !definition.architectures.is_empty()
        && !definition.architectures.iter().any(|item| item == arch)
    {
        return "unsupported".into();
    }
    "compatible".into()
}

fn dependencies_of(
    layers: &BTreeMap<String, Layer>,
    detected: &[DetectedComponent],
    notes: &mut Vec<String>,
) -> Vec<ResolvedDependency> {
    let mut out = Vec::new();
    for layer in layers.values() {
        if layer.presence != Presence::Enabled {
            continue;
        }
        for (id, kind, version) in &layer.dependencies {
            let present = detected.iter().any(|item| {
                item.install_state == "installed"
                    && (item.id == *id || item.id.rsplit('.').next() == Some(id.as_str()))
            });
            let resolution = if present && version.is_empty() {
                "present"
            } else if present {
                notes.push(format!(
                    "version de {id} non vérifiée pour la contrainte {version}"
                ));
                "unknown"
            } else {
                "missing"
            };
            out.push(ResolvedDependency {
                id: id.clone(),
                kind: kind.clone(),
                version_constraint: version.clone(),
                resolution: resolution.into(),
            });
        }
    }
    out
}

fn presence_name(presence: Presence) -> &'static str {
    match presence {
        Presence::Enabled => "enabled",
        Presence::Disabled => "disabled",
        Presence::Inherit => "inherit",
    }
}

fn strategy_name(strategy: Strategy) -> &'static str {
    match strategy {
        Strategy::Replace => "replace",
        Strategy::Merge => "merge",
        Strategy::Symlink => "symlink",
        Strategy::Copy => "copy",
    }
}

