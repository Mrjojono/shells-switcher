use std::process::ExitCode;

use clap::{Parser, Subcommand};
use linux_customizer::{Engine, Result};

#[derive(Parser)]
#[command(
    name = "linux-customizer",
    version,
    about = "Moteur de personnalisation Linux. L'application des fichiers exige --approve."
)]
struct Cli {
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Status,
    Component {
        #[command(subcommand)]
        command: ComponentCommand,
    },
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    Snapshot {
        #[command(subcommand)]
        command: SnapshotCommand,
    },
    Import {
        source: String,
    },
    ImportReview,
    ImportAccept {
        #[arg(long)]
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        approve: bool,
    },
    Export {
        id: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        git: bool,
    },
    Theme {
        #[command(subcommand)]
        command: ThemeCommand,
    },
    Preset {
        #[command(subcommand)]
        command: PresetCommand,
    },
    Studio {
        #[command(subcommand)]
        command: StudioCommand,
    },
    Plan { id: String },
    Rollback { transaction_id: String },
    Key {
        #[command(subcommand)]
        command: KeyCommand,
    },
    Pull {
        #[command(subcommand)]
        command: PullCommand,
    },
    Sync {
        #[command(subcommand)]
        command: SyncCommand,
    },
    Catalog {
        #[command(subcommand)]
        command: CatalogCommand,
    },
    Dependency {
        id: String,
    },
    Context {
        #[command(subcommand)]
        command: ContextCommand,
    },
    /// Lit une requête JSON versionnée sur l'entrée standard.
    Api,
    /// Écoute un socket Unix. Une requête par connexion.
    Serve {
        #[arg(long)]
        socket: Option<String>,
    },
    /// Interface locale. Elle appelle la même API que les autres surfaces.
    Ui {
        #[arg(long, default_value_t = 0)]
        port: u16,
    },
}

#[derive(Subcommand)]
enum ComponentCommand {
    List,
    Inspect { id: String },
}

#[derive(Subcommand)]
enum ProfileCommand {
    List,
    Create {
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        parent: Option<String>,
    },
    Inspect { id: String },
    Resolve { id: String },
    Diff { id: String },
    Plan { id: String },
    Apply {
        id: String,
        #[arg(long)]
        approve: bool,
        /// Refuse l’écriture si le plan ou les fichiers ont changé.
        #[arg(long)]
        plan_id: Option<String>,
    },
}

#[derive(Subcommand)]
enum ThemeCommand {
    List,
    Apply { profile: String, theme: String },
}

#[derive(Subcommand)]
enum PresetCommand {
    List,
    Apply { profile: String, preset: String },
    Save {
        profile: String,
        component: String,
        id: String,
        #[arg(long)]
        name: String,
    },
}

#[derive(Subcommand)]
enum StudioCommand {
    Open { profile: String, component: String },
}

#[derive(Subcommand)]
enum KeyCommand {
    List,
}

#[derive(Subcommand)]
enum PullCommand {
    Review { id: String },
    Accept {
        id: String,
        #[arg(long)]
        approve: bool,
    },
}

#[derive(Subcommand)]
enum SyncCommand {
    Push {
        id: String,
        #[arg(long)]
        remote: String,
        #[arg(long)]
        approve: bool,
    },
}

#[derive(Subcommand)]
enum CatalogCommand {
    List {
        #[arg(long)]
        query: Option<String>,
    },
    Import { id: String },
}

#[derive(Subcommand)]
enum ContextCommand {
    List,
    Create {
        id: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        profile: String,
        #[arg(long, default_value = "")]
        theme: String,
    },
    Use { id: String },
    Apply {
        id: String,
        #[arg(long)]
        approve: bool,
    },
}

#[derive(Subcommand)]
enum SnapshotCommand {
    List,
    Restore { transaction_id: String },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("erreur : {err}");
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<()> {
    let engine = Engine::open_default()?;
    match cli.command {
        Command::Status => emit(cli.json, &engine.status()?),
        Command::Component { command } => match command {
            ComponentCommand::List => emit(cli.json, &engine.detect()?),
            ComponentCommand::Inspect { id } => emit(cli.json, &engine.inspect_component(&id)?),
        },
        Command::Profile { command } => match command {
            ProfileCommand::List => emit(cli.json, &engine.list_profiles()?),
            ProfileCommand::Create { id, name, parent } => {
                let path = engine.create_profile(&id, &name, parent.as_deref())?;
                if cli.json {
                    emit(
                        true,
                        &serde_json::json!({ "id": id, "manifest": path.display().to_string() }),
                    )?;
                } else {
                    println!("profil créé : {}", path.display());
                }
                Ok(())
            }
            ProfileCommand::Inspect { id } => emit(cli.json, &engine.inspect_profile(&id)?),
            ProfileCommand::Resolve { id } => emit(cli.json, &engine.resolve_profile(&id)?),
            ProfileCommand::Diff { id } => emit(cli.json, &engine.diff_profile(&id)?),
            ProfileCommand::Plan { id } => emit(cli.json, &engine.plan_profile(&id)?),
            ProfileCommand::Apply { id, approve, plan_id } => {
                let report = match plan_id {
                    Some(plan_id) => engine.apply_reviewed_profile(&id, &plan_id, approve)?,
                    None => engine.apply_profile(&id, approve)?,
                };
                emit(cli.json, &report)?;
                if report.applied {
                    Ok(())
                } else {
                    Err(linux_customizer::Error::Message(report.reason))
                }
            }
        },
        Command::Import { source } => emit(cli.json, &engine.import_source(&source)?),
        Command::ImportReview => emit(cli.json, &engine.import_review()?),
        Command::ImportAccept { id, name, approve } => {
            let report = engine.import_accept(&id, &name, approve)?;
            emit(cli.json, &report)?;
            if report.created {
                Ok(())
            } else {
                Err(linux_customizer::Error::Message(report.reason))
            }
        }
        Command::Export { id, to, git } => emit(cli.json, &engine.export_profile(&id, std::path::Path::new(&to), git)?),
        Command::Theme { command } => match command {
            ThemeCommand::List => emit(cli.json, &engine.list_themes()?),
            ThemeCommand::Apply { profile, theme } => emit(cli.json, &engine.apply_theme(&profile, &theme)?),
        },
        Command::Preset { command } => match command {
            PresetCommand::List => emit(cli.json, &engine.list_presets()?),
            PresetCommand::Apply { profile, preset } => {
                emit(cli.json, &engine.apply_preset(&profile, &preset)?)
            }
            PresetCommand::Save { profile, component, id, name } => {
                emit(cli.json, &engine.save_preset(&profile, &component, &id, &name)?)
            }
        },
        Command::Studio { command } => match command {
            StudioCommand::Open { profile, component } => {
                emit(cli.json, &engine.open_studio(&profile, &component)?)
            }
        },
        Command::Plan { id } => emit(cli.json, &engine.plan_profile(&id)?),
        Command::Rollback { transaction_id } => {
            let report = engine.restore_snapshot(&transaction_id)?;
            emit(cli.json, &report)?;
            if report.applied {
                Ok(())
            } else {
                Err(linux_customizer::Error::Message(report.reason))
            }
        }
        Command::Context { command } => match command {
            ContextCommand::List => emit(cli.json, &engine.list_contexts()?),
            ContextCommand::Create { id, name, profile, theme } => {
                emit(cli.json, &engine.create_context(&id, &name, &profile, &theme)?)
            }
            ContextCommand::Use { id } => emit(cli.json, &engine.use_context(&id)?),
            ContextCommand::Apply { id, approve } => {
                let chosen = engine.use_context(&id)?;
                let report = engine.apply_plan(&chosen.plan, approve)?;
                emit(cli.json, &report)?;
                if report.applied {
                    Ok(())
                } else {
                    Err(linux_customizer::Error::Message(report.reason))
                }
            }
        },
        Command::Key { command } => match command {
            KeyCommand::List => emit(cli.json, &engine.key_report()?),
        },
        Command::Pull { command } => match command {
            PullCommand::Review { id } => emit(cli.json, &engine.pull_review(&id)?),
            PullCommand::Accept { id, approve } => {
                let report = engine.pull_accept(&id, approve)?;
                emit(cli.json, &report)?;
                if report.updated {
                    Ok(())
                } else {
                    Err(linux_customizer::Error::Message(report.active_note))
                }
            }
        },
        Command::Sync { command } => match command {
            SyncCommand::Push { id, remote, approve } => {
                let report = engine.push_profile(&id, &remote, approve)?;
                emit(cli.json, &report)?;
                if report.pushed {
                    Ok(())
                } else {
                    Err(linux_customizer::Error::Message(report.detail))
                }
            }
        },
        Command::Catalog { command } => match command {
            CatalogCommand::List { query } => emit(cli.json, &engine.catalog_list(query.as_deref())?),
            CatalogCommand::Import { id } => emit(cli.json, &engine.catalog_import(&id)?),
        },
        Command::Dependency { id } => emit(cli.json, &engine.dependency_report(&id)?),
        Command::Api => {
            let mut raw = String::new();
            std::io::Read::read_to_string(&mut std::io::stdin(), &mut raw)?;
            let response = linux_customizer::api::handle_request(&engine, raw.trim());
            println!("{}", response.body);
            if response.ok {
                Ok(())
            } else {
                std::process::exit(1);
            }
        }
        Command::Serve { socket } => {
            let path = match socket {
                Some(path) => std::path::PathBuf::from(path),
                None => default_socket()?,
            };
            linux_customizer::api::serve_unix(&engine, &path)
        }
        Command::Ui { port } => linux_customizer::api::serve_ui(&engine, port),
        Command::Snapshot { command } => match command {
            SnapshotCommand::List => emit(cli.json, &engine.list_snapshots()?),
            SnapshotCommand::Restore { transaction_id } => {
                let report = engine.restore_snapshot(&transaction_id)?;
                emit(cli.json, &report)?;
                if report.applied {
                    Ok(())
                } else {
                    Err(linux_customizer::Error::Message(report.reason))
                }
            }
        },
    }
}

fn default_socket() -> Result<std::path::PathBuf> {
    let runtime = std::env::var_os("XDG_RUNTIME_DIR").ok_or_else(|| {
        linux_customizer::Error::Message(
            "XDG_RUNTIME_DIR est absent. Indiquez le socket avec --socket.".into(),
        )
    })?;
    Ok(std::path::PathBuf::from(runtime).join("linux-customizer/api.sock"))
}

fn emit<T: serde::Serialize>(json: bool, value: &T) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string_pretty(value).expect("json"));
    } else {
        println!("{}", serde_json::to_string_pretty(value).expect("texte"));
    }
    Ok(())
}
