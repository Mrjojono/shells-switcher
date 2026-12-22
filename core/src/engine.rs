use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::adapters::{self, FileDiff, Validation};
use crate::export::{self, ExportReport};
use crate::import::{self, AcceptReport, ImportReport};
use crate::manifest::profile::ProfileDefinition;
use crate::discovery::{self, DetectedComponent};
use crate::error::{Error, Result};
use crate::id::check_id;
use crate::catalog::{self, CatalogEntry};
use crate::context;
use crate::keys;
use crate::paths::AppPaths;
use crate::plugins;
use crate::pull::{self, PullReport, PushReport};
use crate::resolver::{self, ResolvedProfile};
use crate::storage::{Store, TransactionSummary};
use crate::studio::{self, PresetView, StudioView, ThemeApplyReport, ThemeView};
use crate::transaction::{self, ApplyPlan};
pub use crate::transaction::ApplyReport;

#[derive(Debug, Serialize)]
pub struct Status {
    pub os_id: String,
    pub os_version: String,
    pub arch: String,
    pub package_managers: Vec<String>,
    pub components: usize,
    pub profiles: usize,
    pub writes_active_files: bool,
}

#[derive(Debug, Serialize)]
pub struct ProfileSummary {
    pub id: String,
    pub name: String,
    pub parent: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ComponentReport {
    pub id: String,
    pub adapter: String,
    pub install_state: String,
    pub detect_state: String,
    pub executable: String,
    pub files: Vec<crate::discovery::DetectedFile>,
    pub validations: Vec<Validation>,
}

#[derive(Debug, Serialize)]
pub struct DependencyReport {
    pub profile_id: String,
    pub compatibility: String,
    pub entries: Vec<DependencyEntry>,
    pub blocks_apply: bool,
    pub summary: String,
    pub writes_active_files: bool,
}

#[derive(Debug, Serialize)]
pub struct DependencyEntry {
    pub id: String,
    pub kind: String,
    pub resolution: String,
    pub severity: String,
    pub instruction: String,
}

#[derive(Debug, Serialize)]
pub struct ContextChoice {
    pub id: String,
    pub profile: String,
    pub theme: String,
    pub plan: ApplyPlan,
    pub applied: bool,
    pub writes_active_files: bool,
}

#[derive(Debug, Serialize)]
pub struct ProfileDiff {
    pub id: String,
    pub plan_id: String,
    pub files: Vec<FileDiff>,
    pub blocks_apply: bool,
    pub writes_active_files: bool,
}

pub struct Engine {
    paths: AppPaths,
    store: Store,
}

impl Engine {
    pub fn open_default() -> Result<Self> {
        Self::open(AppPaths::from_env()?)
    }

    pub fn open(paths: AppPaths) -> Result<Self> {
        paths.ensure_dirs()?;
        let store = Store::open(&paths.database_path())?;
        Ok(Self { paths, store })
    }

    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    pub fn status(&self) -> Result<Status> {
        let environment = discovery::detect_environment();
        let components = self.detect()?;
        let profiles = self.list_profiles()?.len();
        Ok(Status {
            os_id: environment.os_id,
            os_version: environment.os_version,
            arch: environment.arch,
            package_managers: environment.package_managers,
            components: components.len(),
            profiles,
            writes_active_files: false,
        })
    }

    pub fn detect(&self) -> Result<Vec<DetectedComponent>> {
        let environment = discovery::detect_environment();
        let components = discovery::detect_components(&self.paths.home)?;
        self.store.save_detection(&environment, &components)?;
        Ok(components)
    }

    pub fn inspect_component(&self, id: &str) -> Result<ComponentReport> {
        let detected = self
            .detect()?
            .into_iter()
            .find(|component| component.id == id)
            .ok_or_else(|| Error::Message(format!("composant inconnu du registre intégré : {id}")))?;
        let validations = detected
            .files
            .iter()
            .map(|file| adapters::validate_file(&detected.adapter, Path::new(&file.path)))
            .collect();
        Ok(ComponentReport {
            id: detected.id,
            adapter: detected.adapter,
            install_state: detected.install_state,
            detect_state: detected.detect_state,
            executable: detected.executable,
            files: detected.files,
            validations,
        })
    }

    pub fn plan_profile(&self, id: &str) -> Result<ApplyPlan> {
        transaction::plan_from_diff(id, &self.compare_profile(id)?)
    }

    pub fn apply_reviewed_profile(&self, id: &str, plan_id: &str, approve: bool) -> Result<ApplyReport> {
        let plan = self.plan_profile(id)?;
        plan.verify_id(plan_id)?;
        self.apply_plan(&plan, approve)
    }

    pub fn apply_profile(&self, id: &str, approve: bool) -> Result<ApplyReport> {
        let plan = self.plan_profile(id)?;
        self.apply_plan(&plan, approve)
    }

    pub fn apply_plan(&self, plan: &ApplyPlan, approve: bool) -> Result<ApplyReport> {
        let dependencies = self.dependency_report(&plan.profile_id)?;
        if dependencies.blocks_apply {
            return Ok(ApplyReport {
                applied: false,
                reason: dependencies.summary,
                transaction_id: None,
                plan: plan.clone(),
            });
        }
        if !approve {
            return Ok(ApplyReport {
                applied: false,
                reason: "approbation absente, aucun fichier modifié".into(),
                transaction_id: None,
                plan: plan.clone(),
            });
        }
        transaction::execute(&self.paths, &self.store, plan)
    }

    pub fn list_snapshots(&self) -> Result<Vec<TransactionSummary>> {
        self.store.list_transactions()
    }

    pub fn restore_snapshot(&self, transaction_id: &str) -> Result<ApplyReport> {
        transaction::restore(&self.paths, &self.store, transaction_id)
    }

    pub fn diff_profile(&self, id: &str) -> Result<ProfileDiff> {
        let files = self.compare_profile(id)?;
        let plan = transaction::plan_from_diff(id, &files)?;
        Ok(ProfileDiff {
            id: id.to_string(),
            plan_id: plan.plan_id,
            files,
            blocks_apply: plan.blocked,
            writes_active_files: false,
        })
    }

    fn compare_profile(&self, id: &str) -> Result<Vec<FileDiff>> {
        let resolved = self.resolve_profile(id)?;
        let mut files = Vec::new();
        for component in &resolved.desired {
            let Some(source) = &component.source else {
                continue;
            };
            let Some(target) = &component.target else {
                continue;
            };
            let Some(strategy) = &component.strategy else {
                continue;
            };
            let source_path = self
                .paths
                .profile_dir(&component.defined_in)
                .join(source);
            let target_path = adapters::expand_home(target, &self.paths.home);
            files.push(adapters::compare(
                &component.id,
                &component.adapter,
                strategy,
                &source_path,
                &target_path,
            )?);
        }
        Ok(files)
    }

    pub fn create_profile(&self, id: &str, name: &str, parent: Option<&str>) -> Result<PathBuf> {
        check_id(id, "profile.id")?;
        if name.trim().is_empty() || name.contains(['\n', '"']) {
            return Err(Error::Manifest(
                "le nom du profil est vide ou contient un caractère non écrit ici".into(),
            ));
        }
        let path = self.paths.manifest_path(id);
        if path.exists() {
            return Err(Error::ProfileExists(id.to_string()));
        }
        if let Some(parent) = parent {
            self.load_profile(parent)?;
        }
        let rendered = render_new_profile(id, name.trim(), parent);
        fs::create_dir_all(self.paths.profile_dir(id))?;
        fs::write(&path, rendered)?;
        let loaded = ProfileDefinition::load(&path, &self.paths.home)?;
        self.store.upsert_profile(&loaded)?;
        Ok(path)
    }

    pub fn list_profiles(&self) -> Result<Vec<ProfileSummary>> {
        let dir = self.paths.profiles_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut ids = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                ids.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
        ids.sort();
        ids.into_iter()
            .map(|id| match self.load_profile(&id) {
                Ok(profile) => ProfileSummary {
                    id,
                    name: profile.name,
                    parent: profile.parent,
                    error: None,
                },
                Err(err) => ProfileSummary {
                    id,
                    name: String::new(),
                    parent: None,
                    error: Some(err.to_string()),
                },
            })
            .collect::<Vec<_>>()
            .pipe(Ok)
    }

    pub fn inspect_profile(&self, id: &str) -> Result<ProfileDefinition> {
        let profile = self.load_profile(id)?;
        self.store.upsert_profile(&profile)?;
        Ok(profile)
    }

    pub fn resolve_profile(&self, id: &str) -> Result<ResolvedProfile> {
        let detected = self.detect()?;
        let environment = discovery::detect_environment();
        let home = self.paths.home.clone();
        let paths = self.paths.clone();
        let resolved = resolver::resolve(
            id,
            |profile_id| load_from(&paths, &home, profile_id),
            &environment.os_id,
            &environment.arch,
            &detected,
        )?;
        for profile_id in &resolved.chain {
            let profile = load_from(&paths, &home, profile_id)?;
            self.store.upsert_profile(&profile)?;
        }
        Ok(resolved)
    }

    pub fn import_source(&self, source: &str) -> Result<ImportReport> {
        import::run(&self.paths, source)
    }

    pub fn import_review(&self) -> Result<ImportReport> {
        import::review(&self.paths)
    }

    pub fn import_accept(&self, id: &str, name: &str, approve: bool) -> Result<AcceptReport> {
        let report = import::accept(&self.paths, id, name, approve)?;
        if report.created {
            let path = self.paths.manifest_path(id);
            match ProfileDefinition::load(&path, &self.paths.home) {
                Ok(profile) => self.store.upsert_profile(&profile)?,
                Err(err) => {
                    let _ = fs::remove_dir_all(self.paths.profile_dir(id));
                    return Err(err);
                }
            }
        }
        Ok(report)
    }

    pub fn dependency_report(&self, id: &str) -> Result<DependencyReport> {
        let resolved = self.resolve_profile(id)?;
        let managers = discovery::detect_environment().package_managers;
        let manager = managers.first().map(String::as_str).unwrap_or("");
        let mut entries = Vec::new();
        let mut blocks = resolved.compatibility == "unsupported";
        for dependency in &resolved.dependencies {
            let missing_required = dependency.kind == "required" && dependency.resolution == "missing";
            let warning = dependency.resolution == "unknown" && !dependency.version_constraint.is_empty();
            if missing_required {
                blocks = true;
            }
            let package = dependency.id.rsplit('.').next().unwrap_or(&dependency.id);
            entries.push(DependencyEntry {
                id: dependency.id.clone(),
                kind: dependency.kind.clone(),
                resolution: dependency.resolution.clone(),
                severity: if missing_required {
                    "blocage".into()
                } else if warning || dependency.resolution == "unknown" {
                    "avertissement".into()
                } else {
                    "ok".into()
                },
                instruction: if missing_required {
                    install_instruction(manager, package)
                } else {
                    String::new()
                },
            });
        }
        let summary = if blocks {
            format!(
                "application bloquée pour {id} : un élément requis manque ou la plateforme est incompatible. Aucun fichier n'est écrit."
            )
        } else {
            format!("rapport de dépendances pour {id}")
        };
        Ok(DependencyReport {
            profile_id: id.to_string(),
            compatibility: resolved.compatibility,
            entries,
            blocks_apply: blocks,
            summary,
            writes_active_files: false,
        })
    }

    pub fn list_contexts(&self) -> Result<Vec<context::ContextView>> {
        let profiles = self
            .list_profiles()?
            .into_iter()
            .filter(|profile| profile.error.is_none())
            .map(|profile| profile.id)
            .collect::<Vec<_>>();
        context::list(&self.paths, &profiles)
    }

    pub fn create_context(&self, id: &str, name: &str, profile: &str, theme: &str) -> Result<String> {
        self.load_profile(profile)?;
        let path = context::create(&self.paths, id, name, profile, theme)?;
        Ok(path.display().to_string())
    }

    pub fn use_context(&self, id: &str) -> Result<ContextChoice> {
        let contexts = self.list_contexts()?;
        let chosen = contexts
            .into_iter()
            .find(|item| item.id == id)
            .ok_or_else(|| Error::Message(format!("contexte introuvable : {id}")))?;
        if !chosen.profile_exists {
            return Err(Error::Message(chosen.note));
        }
        context::select(&self.paths, id, true)?;
        let plan = self.plan_profile(&chosen.profile)?;
        Ok(ContextChoice {
            id: id.to_string(),
            profile: chosen.profile,
            theme: chosen.theme,
            plan,
            applied: false,
            writes_active_files: false,
        })
    }

    pub fn key_report(&self) -> Result<keys::KeyReport> {
        let report = keys::report_with_home(&self.paths.home);
        self.store.replace_keybindings(&report.bindings)?;
        Ok(report)
    }

    pub fn pull_review(&self, id: &str) -> Result<PullReport> {
        let profile = self.load_profile(id)?;
        pull::review(&self.paths, &profile)
    }

    pub fn pull_accept(&self, id: &str, approve: bool) -> Result<PullReport> {
        let profile = self.load_profile(id)?;
        pull::accept(&self.paths, &profile, approve)
    }

    pub fn push_profile(&self, id: &str, remote: &str, approve: bool) -> Result<PushReport> {
        let profile = self.load_profile(id)?;
        pull::push(&self.paths, &profile, remote, approve)
    }

    pub fn catalog_list(&self, query: Option<&str>) -> Result<Vec<CatalogEntry>> {
        catalog::list(&self.paths, query)
    }

    pub fn catalog_import(&self, id: &str) -> Result<ImportReport> {
        catalog::import_entry(&self.paths, id)
    }

    pub fn list_desktop_shells(&self) -> Result<Vec<crate::desktop_shells::DesktopShell>> {
        crate::desktop_shells::list_desktop_shells(&self.paths)
    }

    pub fn install_desktop_shell(
        &self,
        id: &str,
        url: &str,
        approve: bool,
    ) -> Result<crate::desktop_shells::DesktopShell> {
        crate::desktop_shells::install_desktop_shell(&self.paths, id, url, approve)
    }

    pub fn switch_desktop_shell(
        &self,
        id: &str,
        approve: bool,
        restart: bool,
    ) -> Result<crate::desktop_shells::DesktopShellSwitchReport> {
        crate::desktop_shells::switch_desktop_shell(&self.paths, id, approve, restart)
    }

    pub fn register_plugin(&self, manifest: &Path) -> Result<String> {
        plugins::register(&self.paths, &self.store, manifest)
    }

    pub fn grant_plugin(&self, id: &str, capability: &str) -> Result<()> {
        self.store.record_grant(id, capability)
    }

    pub fn call_plugin(&self, id: &str, capability: &str, target: &Path) -> Result<plugins::PluginCall> {
        plugins::call(&self.store, id, capability, target)
    }

    pub fn list_themes(&self) -> Result<Vec<ThemeView>> {
        studio::list_themes(&self.paths)
    }

    pub fn list_presets(&self) -> Result<Vec<PresetView>> {
        studio::list_presets(&self.paths)
    }

    pub fn apply_theme(&self, profile_id: &str, theme_id: &str) -> Result<ThemeApplyReport> {
        self.apply_reviewed_theme(profile_id, theme_id, None)
    }

    pub(crate) fn plan_theme(&self, profile_id: &str, theme_id: &str) -> Result<(ApplyPlan, Vec<String>)> {
        let chain = resolver::profile_chain(profile_id, |id| self.load_profile(id))?;
        let (profile, ancestors) = chain.split_last().expect("profile chain includes the requested profile");
        studio::plan_theme(&self.paths, profile, theme_id, ancestors)
    }

    pub(crate) fn apply_reviewed_theme(
        &self, profile_id: &str, theme_id: &str, expected: Option<&str>,
    ) -> Result<ThemeApplyReport> {
        let (plan, unsupported) = self.plan_theme(profile_id, theme_id)?;
        if let Some(plan_id) = expected {
            plan.verify_id(plan_id)?;
        }
        let report = transaction::execute(&self.paths, &self.store, &plan)?;
        Ok(ThemeApplyReport {
            profile_id: profile_id.into(),
            theme_id: theme_id.into(),
            transaction_id: report.transaction_id,
            written: plan.operations.into_iter().map(|op| op.target_path).collect(),
            unsupported,
            writes_active_files: false,
        })
    }

    pub fn apply_preset(&self, profile_id: &str, preset_id: &str) -> Result<String> {
        let profile = self.load_profile(profile_id)?;
        studio::apply_preset(&self.paths, &profile, preset_id)
    }

    pub fn save_preset(
        &self,
        profile_id: &str,
        component_id: &str,
        preset_id: &str,
        name: &str,
    ) -> Result<String> {
        let profile = self.load_profile(profile_id)?;
        studio::save_preset(&self.paths, &profile, component_id, preset_id, name)
    }

    pub fn open_studio(&self, profile_id: &str, component_id: &str) -> Result<StudioView> {
        let profile = self.load_profile(profile_id)?;
        studio::open_component(&self.paths, &profile, component_id)
    }

    pub fn export_profile(&self, id: &str, destination: &Path, git: bool) -> Result<ExportReport> {
        export::export_profile(&self.paths, id, destination, git)
    }

    fn load_profile(&self, id: &str) -> Result<ProfileDefinition> {
        load_from(&self.paths, &self.paths.home, id)
    }
}

fn load_from(paths: &AppPaths, home: &Path, id: &str) -> Result<ProfileDefinition> {
    check_id(id, "profile.id")?;
    let path = paths.manifest_path(id);
    if !path.is_file() {
        return Err(Error::ProfileNotFound(id.to_string()));
    }
    let profile = ProfileDefinition::load(&path, home)?;
    if profile.id != id {
        return Err(Error::Manifest(format!(
            "le dossier {id} contient le profil {}",
            profile.id
        )));
    }
    if let Some(parent) = &profile.parent {
        if parent == id {
            return Err(Error::Cycle(id.to_string()));
        }
    }
    Ok(profile)
}

fn render_new_profile(id: &str, name: &str, parent: Option<&str>) -> String {
    let parent_block = match parent {
        Some(parent) => format!("\n[profile.parent]\nid = \"{parent}\"\n"),
        None => String::new(),
    };
    format!(
        "schema_version = 1\n\n[profile]\nid = \"{id}\"\nname = \"{name}\"\nversion = \"0.1.0\"\ndescription = \"\"\n{parent_block}\n[compatibility]\nplatforms = [\"linux\"]\narchitectures = [\"x86_64\", \"aarch64\"]\ndistros = []\n"
    )
}

fn install_instruction(manager: &str, package: &str) -> String {
    match manager {
        "pacman" => format!("pacman -S {package}"),
        "apt" => format!("apt install {package}"),
        "dnf" => format!("dnf install {package}"),
        "zypper" => format!("zypper install {package}"),
        "flatpak" => format!("flatpak install {package}"),
        "nix" => format!("nix profile install nixpkgs#{package}"),
        _ => format!("aucun gestionnaire détecté pour {package}. Le produit ne l'installe pas."),
    }
}

trait Pipe: Sized {
    fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T {
        f(self)
    }
}

impl<T> Pipe for T {}

