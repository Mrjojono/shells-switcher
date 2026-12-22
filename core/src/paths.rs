use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::manifest::settings::Settings;

#[derive(Debug, Clone)]
pub struct AppPaths {
    pub home: PathBuf,
    pub config: PathBuf,
    pub data: PathBuf,
    pub state: PathBuf,
}

impl AppPaths {
    pub fn from_env() -> Result<Self> {
        let home = std::env::var_os("HOME").ok_or_else(|| Error::Message("HOME est absent".into()))?;
        Self::from_home(PathBuf::from(home))
    }

    pub fn explicit(home: PathBuf) -> Self {
        Self {
            config: home.join(".config/linux-customizer"),
            data: home.join(".local/share/linux-customizer"),
            state: home.join(".local/state/linux-customizer"),
            home,
        }
    }

    pub fn from_home(home: PathBuf) -> Result<Self> {
        let config_root = xdg("XDG_CONFIG_HOME", &home, ".config");
        let data_root = xdg("XDG_DATA_HOME", &home, ".local/share");
        let state_root = xdg("XDG_STATE_HOME", &home, ".local/state");
        let mut paths = Self {
            home,
            config: config_root.join("linux-customizer"),
            data: data_root.join("linux-customizer"),
            state: state_root.join("linux-customizer"),
        };
        let settings_path = paths.config.join("settings.toml");
        if settings_path.is_file() {
            let settings = Settings::load(&settings_path)?;
            paths.apply_settings(&settings)?;
        }
        Ok(paths)
    }

    fn apply_settings(&mut self, settings: &Settings) -> Result<()> {
        if let Some(path) = &settings.paths.config_home {
            self.config = absolute_dir(path)?;
        }
        if let Some(path) = &settings.paths.data_home {
            self.data = absolute_dir(path)?;
        }
        if let Some(path) = &settings.paths.state_home {
            self.state = absolute_dir(path)?;
        }
        Ok(())
    }

    pub fn ensure_dirs(&self) -> Result<()> {
        for dir in [
            &self.config,
            &self.data,
            &self.state,
            &self.profiles_dir(),
            &self.snapshots_dir(),
        ] {
            fs::create_dir_all(dir)?;
        }
        Ok(())
    }

    pub fn themes_dir(&self) -> PathBuf {
        self.config.join("themes")
    }

    pub fn presets_dir(&self) -> PathBuf {
        self.config.join("presets")
    }

    pub fn contexts_dir(&self) -> PathBuf {
        self.config.join("contexts")
    }

    pub fn catalog_index_path(&self) -> PathBuf {
        self.config.join("catalog/index.toml")
    }

    pub fn active_context_path(&self) -> PathBuf {
        self.state.join("active-context")
    }

    pub fn pull_dir(&self, profile_id: &str) -> PathBuf {
        self.state.join("pulls").join(profile_id)
    }

    pub fn profiles_dir(&self) -> PathBuf {
        self.config.join("profiles")
    }

    pub fn profile_dir(&self, id: &str) -> PathBuf {
        self.profiles_dir().join(id)
    }

    pub fn manifest_path(&self, id: &str) -> PathBuf {
        self.profile_dir(id).join("manifest.toml")
    }

    pub fn database_path(&self) -> PathBuf {
        self.state.join("registry.sqlite")
    }

    pub fn snapshots_dir(&self) -> PathBuf {
        self.state.join("snapshots")
    }
}

fn xdg(var: &str, home: &Path, fallback: &str) -> PathBuf {
    match std::env::var_os(var) {
        Some(value) if !value.is_empty() => PathBuf::from(value),
        _ => home.join(fallback),
    }
}

fn absolute_dir(path: &str) -> Result<PathBuf> {
    let path = PathBuf::from(path);
    if !path.is_absolute() {
        return Err(Error::Manifest(format!(
            "le chemin de settings.toml doit être absolu : {}",
            path.display()
        )));
    }
    Ok(path)
}
