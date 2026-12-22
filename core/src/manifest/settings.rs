use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::error::{Error, Result};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub schema_version: u32,
    #[serde(default)]
    pub paths: SettingsPaths,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SettingsPaths {
    #[serde(default)]
    pub config_home: Option<String>,
    #[serde(default)]
    pub data_home: Option<String>,
    #[serde(default)]
    pub state_home: Option<String>,
}

impl Settings {
    pub fn load(path: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            return Err(Error::Manifest("BOM UTF-8 refusé".into()));
        }
        let text = String::from_utf8(bytes)
            .map_err(|_| Error::Manifest("settings.toml n'est pas de l'UTF-8".into()))?;
        let settings: Self = toml::from_str(&text)
            .map_err(|err| Error::Manifest(format!("settings.toml : {err}")))?;
        if settings.schema_version != 1 {
            return Err(Error::UnknownSchema(settings.schema_version));
        }
        let mut settings = settings;
        for value in [
            &mut settings.paths.config_home,
            &mut settings.paths.data_home,
            &mut settings.paths.state_home,
        ] {
            if value.as_deref().is_some_and(str::is_empty) {
                *value = None;
            }
        }
        for value in [
            settings.paths.config_home.as_deref(),
            settings.paths.data_home.as_deref(),
            settings.paths.state_home.as_deref(),
        ]
        .into_iter()
        .flatten()
        {
            if value.is_empty() {
                continue;
            }
            if !value.starts_with('/') {
                return Err(Error::Manifest(format!(
                    "chemin de settings.toml non absolu : {value}"
                )));
            }
        }
        Ok(settings)
    }
}
