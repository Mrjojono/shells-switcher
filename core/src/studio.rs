use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::adapters::{self, validate_file};
use crate::diff;
use crate::error::{Error, Result};
use crate::id::{check_id, check_semver};
use crate::manifest::profile::{Presence, ProfileDefinition, TokenOverride};
use crate::paths::AppPaths;
use crate::registry;
use crate::transaction::{sha256_bytes, ApplyPlan, PlannedOperation};

#[derive(Debug, Clone, Serialize)]
pub struct ThemeView {
    pub id: String,
    pub name: String,
    pub tokens: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PresetView {
    pub id: String,
    pub name: String,
    pub component: String,
}

#[derive(Debug, Serialize)]
pub struct ThemeApplyReport {
    pub profile_id: String,
    pub theme_id: String,
    pub transaction_id: Option<String>,
    pub written: Vec<String>,
    pub unsupported: Vec<String>,
    pub writes_active_files: bool,
}

#[derive(Debug, Serialize)]
pub struct StudioView {
    pub profile_id: String,
    pub component: String,
    pub modes: Vec<String>,
    pub preview_level: String,
    pub validation_status: String,
    pub validation_detail: String,
    pub raw: String,
    pub structured: Vec<String>,
    pub static_diff: String,
    pub writes_active_files: bool,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawThemeFile {
    schema_version: u32,
    theme: RawThemeBody,
    #[serde(default)]
    tokens: RawTokens,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawThemeBody {
    id: String,
    name: String,
    version: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawTokens {
    #[serde(default)]
    colors: BTreeMap<String, String>,
    #[serde(default)]
    typography: BTreeMap<String, String>,
    #[serde(default)]
    spacing: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPresetFile {
    schema_version: u32,
    preset: RawPresetBody,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPresetBody {
    id: String,
    name: String,
    component: String,
    version: String,
    files: RawPresetFiles,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
#[allow(dead_code)]
struct RawPresetFiles {
    source: String,
    target: String,
    strategy: String,
}

pub fn list_themes(paths: &AppPaths) -> Result<Vec<ThemeView>> {
    let dir = paths.themes_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let theme = load_theme(&entry.path().join("manifest.toml"))?;
        let tokens = theme_tokens(&theme);
        out.push(ThemeView {
            id: theme.theme.id,
            name: theme.theme.name,
            tokens,
        });
    }
    out.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(out)
}

pub fn list_presets(paths: &AppPaths) -> Result<Vec<PresetView>> {
    let dir = paths.presets_dir();
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let preset = load_preset(&entry.path().join("manifest.toml"))?;
        out.push(PresetView {
            id: preset.preset.id,
            name: preset.preset.name,
            component: preset.preset.component,
        });
    }
    out.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(out)
}

pub fn plan_theme(
    paths: &AppPaths,
    profile: &ProfileDefinition,
    theme_id: &str,
    ancestors: &[ProfileDefinition],
) -> Result<(ApplyPlan, Vec<String>)> {
    check_id(theme_id, "theme.id")?;
    let manifest = paths.themes_dir().join(theme_id).join("manifest.toml");
    let text = fs::read_to_string(&manifest)?;
    let theme = parse_theme(&text)?;
    if theme.theme.id != theme_id {
        return Err(Error::Manifest("l'identifiant du thème ne correspond pas au dossier".into()));
    }
    let overrides = merged_overrides(ancestors, profile);
    let tokens = theme_tokens(&theme);
    let mut operations = Vec::new();
    let mut unsupported = Vec::new();
    for component in &profile.components {
        if component.presence != Presence::Enabled {
            continue;
        }
        let represented = representable(&component.adapter);
        for token in tokens.keys() {
            if !represented.iter().any(|item| item == token) {
                unsupported.push(format!("{} ne représente pas {token}", component.id));
            }
        }
        if represented.is_empty() {
            continue;
        }
        let Some(config) = &component.configuration else {
            continue;
        };
        let mut values = BTreeMap::new();
        for token in &represented {
            if let Some(base) = tokens.get(*token) {
                values.insert(
                    (*token).to_string(),
                    effective(token, &component.id, base, &overrides),
                );
            }
        }
        if values.is_empty() {
            continue;
        }
        let body = render_component(&component.adapter, &theme.theme.id, &values);
        let mut destination = paths.profile_dir(&profile.id);
        for part in Path::new(&config.source).components() {
            destination.push(part);
            if destination.is_symlink() {
                return Err(Error::Manifest(format!("lien refusé dans le profil : {}", destination.display())));
            }
        }
        let before = match fs::read(&destination) {
            Ok(bytes) if bytes == body.as_bytes() => continue,
            Ok(bytes) => Some(sha256_bytes(&bytes)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => None,
            Err(err) => return Err(err.into()),
        };
        operations.push(PlannedOperation {
            component: component.id.clone(),
            kind: "theme_file".into(),
            source_path: manifest.display().to_string(),
            target_path: destination.display().to_string(),
            expected_source_sha256: Some(sha256_bytes(text.as_bytes())),
            expected_target_sha256: before,
            target_link: None,
            link_destination: None,
            merged_content: Some(body),
            reversible: true,
            blocked: false,
            detail: theme_id.into(),
        });
    }
    Ok((ApplyPlan::new(&profile.id, operations)?, unsupported))
}

pub fn apply_preset(paths: &AppPaths, profile: &ProfileDefinition, preset_id: &str) -> Result<String> {
    let preset_dir = paths.presets_dir().join(preset_id);
    let preset = load_preset(&preset_dir.join("manifest.toml"))?;
    let component = profile
        .components
        .iter()
        .find(|component| component.id == preset.preset.component)
        .ok_or_else(|| Error::Message(format!("composant absent du profil : {}", preset.preset.component)))?;
    let config = component.configuration.as_ref().ok_or_else(|| {
        Error::Message(format!("{} n'a pas de fichier de configuration", component.id))
    })?;
    let source = preset_dir.join(&preset.preset.files.source);
    let destination = paths.profile_dir(&profile.id).join(&config.source);
    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&source, &destination)?;
    Ok(destination.display().to_string())
}

pub fn save_preset(
    paths: &AppPaths,
    profile: &ProfileDefinition,
    component_id: &str,
    preset_id: &str,
    name: &str,
) -> Result<String> {
    check_id(preset_id, "preset.id")?;
    let component = profile
        .components
        .iter()
        .find(|component| component.id == component_id)
        .ok_or_else(|| Error::Message(format!("composant absent : {component_id}")))?;
    let config = component.configuration.as_ref().ok_or_else(|| {
        Error::Message("composant sans fichier".into())
    })?;
    let source = paths.profile_dir(&profile.id).join(&config.source);
    let preset_dir = paths.presets_dir().join(preset_id);
    if preset_dir.exists() {
        return Err(Error::Message(format!("le preset {preset_id} existe déjà")));
    }
    fs::create_dir_all(&preset_dir)?;
    let file_name = Path::new(&config.source)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config");
    fs::copy(&source, preset_dir.join(file_name))?;
    let manifest = format!(
        "schema_version = 1\n\n[preset]\nid = \"{preset_id}\"\nname = \"{}\"\ncomponent = \"{component_id}\"\nversion = \"0.1.0\"\n\n[preset.files]\nsource = \"{file_name}\"\ntarget = \"{}\"\nstrategy = \"replace\"\n",
        name.replace('"', ""),
        config.target
    );
    let path = preset_dir.join("manifest.toml");
    fs::write(&path, manifest)?;
    load_preset(&path)?;
    Ok(path.display().to_string())
}

pub fn open_component(
    paths: &AppPaths,
    profile: &ProfileDefinition,
    component_id: &str,
) -> Result<StudioView> {
    let component = profile
        .components
        .iter()
        .find(|component| component.id == component_id)
        .ok_or_else(|| Error::Message(format!("composant absent : {component_id}")))?;
    let config = component.configuration.as_ref().ok_or_else(|| {
        Error::Message("composant sans fichier".into())
    })?;
    let source = paths.profile_dir(&profile.id).join(&config.source);
    let raw = fs::read_to_string(&source).unwrap_or_default();
    let validation = validate_file(&component.adapter, &source);
    let target = expand_home(&config.target, &paths.home);
    let current = fs::read_to_string(&target).unwrap_or_default();
    let static_diff = if current == raw {
        String::new()
    } else {
        diff::unified(&current, &raw)
    };
    Ok(StudioView {
        profile_id: profile.id.clone(),
        component: component_id.to_string(),
        modes: registry::studio_modes(&component.adapter)
            .iter()
            .map(|mode| (*mode).to_string())
            .collect(),
        preview_level: registry::preview_level(&component.adapter).to_string(),
        validation_status: validation.status,
        validation_detail: validation.detail,
        structured: structured_lines(&component.adapter, &raw),
        raw,
        static_diff,
        writes_active_files: false,
    })
}

fn load_theme(path: &Path) -> Result<RawThemeFile> {
    parse_theme(&fs::read_to_string(path)?)
}

fn parse_theme(text: &str) -> Result<RawThemeFile> {
    let theme: RawThemeFile = toml::from_str(text).map_err(|err| Error::Manifest(err.to_string()))?;
    if theme.schema_version != 1 {
        return Err(Error::UnknownSchema(theme.schema_version));
    }
    check_id(&theme.theme.id, "theme.id")?;
    check_semver(&theme.theme.version)?;
    Ok(theme)
}

fn load_preset(path: &Path) -> Result<RawPresetFile> {
    let text = fs::read_to_string(path)?;
    let preset: RawPresetFile = toml::from_str(&text).map_err(|err| Error::Manifest(err.to_string()))?;
    if preset.schema_version != 1 {
        return Err(Error::UnknownSchema(preset.schema_version));
    }
    check_id(&preset.preset.id, "preset.id")?;
    check_id(&preset.preset.component, "preset.component")?;
    check_semver(&preset.preset.version)?;
    if preset.preset.files.source.contains("..") || preset.preset.files.strategy.is_empty() {
        return Err(Error::Manifest("fichier de preset refusé".into()));
    }
    Ok(preset)
}

fn theme_tokens(theme: &RawThemeFile) -> BTreeMap<String, String> {
    let mut tokens = BTreeMap::new();
    for (key, value) in &theme.tokens.colors {
        tokens.insert(format!("colors.{key}"), value.clone());
    }
    for (key, value) in &theme.tokens.typography {
        tokens.insert(format!("typography.{key}"), value.clone());
    }
    for (key, value) in &theme.tokens.spacing {
        tokens.insert(format!("spacing.{key}"), value.clone());
    }
    tokens
}

fn representable(adapter: &str) -> Vec<&'static str> {
    match adapter {
        "terminal.kitty" => vec![
            "colors.background",
            "colors.text",
            "colors.primary",
            "typography.font_family",
        ],
        "prompt.starship" => vec!["colors.background", "colors.text", "colors.primary"],
        "wm.hyprland" => vec!["colors.primary", "colors.background"],
        _ => Vec::new(),
    }
}

fn effective(token: &str, component: &str, base: &str, overrides: &[TokenOverride]) -> String {
    let mut value = base.to_string();
    for item in overrides.iter().filter(|item| item.scope == "component" && item.token == token && item.component == component) {
        value = item.value.clone();
    }
    for item in overrides.iter().filter(|item| item.scope == "user" && item.token == token && (item.component.is_empty() || item.component == component)) {
        value = item.value.clone();
    }
    value
}

fn merged_overrides(ancestors: &[ProfileDefinition], profile: &ProfileDefinition) -> Vec<TokenOverride> {
    let mut all = Vec::new();
    for ancestor in ancestors {
        all.extend(ancestor.overrides.clone());
    }
    all.extend(profile.overrides.clone());
    all
}

fn render_component(adapter: &str, theme_id: &str, values: &BTreeMap<String, String>) -> String {
    match adapter {
        "terminal.kitty" => {
            let mut body = format!("# généré depuis le thème {theme_id}\n");
            if let Some(value) = values.get("colors.background") {
                body.push_str(&format!("background {value}\n"));
            }
            if let Some(value) = values.get("colors.text") {
                body.push_str(&format!("foreground {value}\n"));
            }
            if let Some(value) = values.get("colors.primary") {
                body.push_str(&format!("cursor {value}\n"));
            }
            if let Some(value) = values.get("typography.font_family") {
                body.push_str(&format!("font_family {value}\n"));
            }
            body
        }
        "prompt.starship" => {
            let mut body = format!("# généré depuis le thème {theme_id}\n[palettes.theme]\n");
            for (token, value) in values {
                let key = token.rsplit('.').next().unwrap_or(token);
                body.push_str(&format!("{key} = \"{value}\"\n"));
            }
            body
        }
        "wm.hyprland" => {
            let mut body = format!("# généré depuis le thème {theme_id}\ngeneral {{\n");
            if let Some(value) = values.get("colors.primary") {
                let hex = value.trim_start_matches('#');
                body.push_str(&format!("    col.active_border = rgb({hex})\n"));
            }
            if let Some(value) = values.get("colors.background") {
                let hex = value.trim_start_matches('#');
                body.push_str(&format!("    col.inactive_border = rgb({hex})\n"));
            }
            body.push_str("}\n");
            body
        }
        _ => String::new(),
    }
}

fn structured_lines(adapter: &str, raw: &str) -> Vec<String> {
    match adapter {
        "prompt.starship" => raw
            .lines()
            .filter(|line| line.contains('=') && !line.trim_start().starts_with('#'))
            .map(str::to_string)
            .collect(),
        "terminal.kitty" | "wm.hyprland" | "bar.waybar" => raw
            .lines()
            .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#') && !line.trim_start().starts_with("//"))
            .map(str::to_string)
            .collect(),
        _ => Vec::new(),
    }
}

fn expand_home(target: &str, home: &Path) -> PathBuf {
    adapters::expand_home(target, home)
}
