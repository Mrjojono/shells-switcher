//! Moteur : détection, profils, validation, diff et application transactionnelle.
//! Une écriture de fichier actif n'a lieu qu'après approbation explicite.

pub mod api;
mod adapters;
mod catalog;
mod context;
mod desktop_shells;
pub mod keys;
mod plugins;
mod pull;
mod diff;
mod discovery;
mod engine;
mod export;
mod import;
mod error;
mod id;
mod manifest;
mod paths;
mod registry;
mod resolver;
mod storage;
mod studio;
mod transaction;

pub use adapters::FileDiff;
pub use desktop_shells::{DesktopShell, DesktopShellSwitchReport};
pub use engine::{ApplyReport, ComponentReport, Engine, ProfileDiff, ProfileSummary, Status};
pub use transaction::ApplyPlan;
pub use export::ExportReport;
pub use import::{AcceptReport, ImportReport};
pub use storage::TransactionSummary;
pub use error::{Error, Result};
pub use manifest::profile::ProfileDefinition;
pub use paths::AppPaths;
pub use resolver::ResolvedProfile;
