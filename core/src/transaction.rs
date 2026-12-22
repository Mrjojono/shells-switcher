use std::fs;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{symlink, DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::adapters::FileDiff;
use crate::error::{Error, Result};
use crate::id::check_target;
use crate::paths::AppPaths;
use crate::storage::{AppliedRecord, Store};

#[derive(Debug, Clone, Serialize)]
pub struct ApplyPlan {
    pub profile_id: String,
    pub plan_id: String,
    pub blocked: bool,
    pub operations: Vec<PlannedOperation>,
}

impl ApplyPlan {
    pub(crate) fn verify_id(&self, id: &str) -> Result<()> {
        if self.plan_id != id {
            return Err(Error::Message(
                "Les fichiers ont changé depuis l’aperçu. Aucun fichier modifié. Relance l’aperçu avant de confirmer.".into(),
            ));
        }
        Ok(())
    }

    pub(crate) fn new(profile_id: &str, operations: Vec<PlannedOperation>) -> Result<Self> {
        let bytes = serde_json::to_vec(&(profile_id, &operations))
            .map_err(|err| Error::Message(err.to_string()))?;
        Ok(Self {
            profile_id: profile_id.into(),
            plan_id: sha256_bytes(&bytes),
            blocked: operations.iter().any(|op| op.blocked),
            operations,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct PlannedOperation {
    pub component: String,
    pub kind: String,
    pub source_path: String,
    pub target_path: String,
    pub expected_source_sha256: Option<String>,
    pub expected_target_sha256: Option<String>,
    pub target_link: Option<PathBuf>,
    pub link_destination: Option<PathBuf>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merged_content: Option<String>,
    pub reversible: bool,
    pub blocked: bool,
    pub detail: String,
}

#[derive(Debug, Serialize)]
pub struct ApplyReport {
    pub applied: bool,
    pub reason: String,
    pub transaction_id: Option<String>,
    pub plan: ApplyPlan,
}

pub fn plan_from_diff(profile_id: &str, files: &[FileDiff]) -> Result<ApplyPlan> {
    let mut operations = Vec::new();
    for file in files {
        if file.relation == "identical" && !file.blocks_apply {
            continue;
        }
        let blocked = file.blocks_apply || file.validation.status == "invalid";
        let kind = if file.strategy == "symlink" {
            "create_symlink"
        } else if file.merged_content.is_some() {
            "merge_file"
        } else if file.relation == "target_missing" {
            "create_file"
        } else {
            "replace_file"
        };
        let target = Path::new(&file.target_path);
        let target_link = target
            .is_symlink()
            .then(|| fs::read_link(target))
            .transpose()?;
        let link_destination = if kind == "create_symlink" && !blocked {
            Some(fs::canonicalize(&file.source_path)?)
        } else {
            None
        };
        operations.push(PlannedOperation {
            component: file.component.clone(),
            kind: kind.into(),
            source_path: file.source_path.clone(),
            target_path: file.target_path.clone(),
            expected_source_sha256: file.source_sha256.clone(),
            expected_target_sha256: file.target_sha256.clone(),
            target_link,
            link_destination,
            merged_content: file.merged_content.clone(),
            reversible: !blocked,
            blocked,
            detail: if blocked {
                format!("{} — {}", file.relation, file.validation.detail)
            } else {
                file.relation.clone()
            },
        });
    }
    ApplyPlan::new(profile_id, operations)
}

pub fn execute(paths: &AppPaths, store: &Store, plan: &ApplyPlan) -> Result<ApplyReport> {
    if plan.blocked {
        return Ok(ApplyReport {
            applied: false,
            reason: "plan bloqué, aucun fichier modifié".into(),
            transaction_id: None,
            plan: plan.clone(),
        });
    }
    if plan.operations.is_empty() {
        return Ok(ApplyReport {
            applied: true,
            reason: "aucun écart à appliquer".into(),
            transaction_id: None,
            plan: plan.clone(),
        });
    }
    let transaction_id = transaction_id();
    let snap_dir = paths.snapshots_dir().join(&transaction_id);
    fs::DirBuilder::new().mode(0o700).create(&snap_dir)?;
    let mut done: Vec<AppliedRecord> = Vec::new();
    for (index, operation) in plan.operations.iter().enumerate() {
        let target = PathBuf::from(&operation.target_path);
        let source = PathBuf::from(&operation.source_path);
        if let Err(err) = guard_paths(&paths.home, &source, &target) {
            rollback_records(&done)?;
            let _ = fs::remove_dir_all(&snap_dir);
            return Err(err);
        }
        match apply_one(
            &snap_dir,
            &transaction_id,
            &plan.profile_id,
            index,
            operation,
            &source,
            &target,
        ) {
            Ok(record) => done.push(record),
            Err(err) => {
                rollback_records(&done)?;
                let _ = fs::remove_dir_all(&snap_dir);
                return Err(err);
            }
        }
    }
    if let Err(err) = store.record_applied(&done) {
        rollback_records(&done)?;
        return Err(err);
    }
    Ok(ApplyReport {
        applied: true,
        reason: format!("{} fichier(s) appliqué(s)", done.len()),
        transaction_id: Some(transaction_id),
        plan: plan.clone(),
    })
}

pub fn restore(paths: &AppPaths, store: &Store, transaction_id: &str) -> Result<ApplyReport> {
    let records = store.applied_records(transaction_id)?;
    if records.is_empty() {
        return Err(Error::Message(format!(
            "aucune transaction appliquée : {transaction_id}"
        )));
    }
    for record in &records {
        check_target(&record.target_path, &paths.home)?;
        let expected = paths
            .snapshots_dir()
            .join(transaction_id)
            .join(&record.snapshot_id);
        if expected != Path::new(&record.storage_path)
            || !expected
                .canonicalize()?
                .starts_with(paths.snapshots_dir().canonicalize()?)
        {
            return Err(Error::Message("emplacement de sauvegarde invalide".into()));
        }
    }
    restore_records(&records, || store.mark_rolled_back(transaction_id))?;
    Ok(ApplyReport {
        applied: true,
        reason: format!("transaction {transaction_id} restaurée"),
        transaction_id: Some(transaction_id.to_string()),
        plan: ApplyPlan::new(&records[0].profile_id, Vec::new())?,
    })
}

fn apply_one(
    snap_dir: &Path,
    transaction_id: &str,
    profile_id: &str,
    index: usize,
    operation: &PlannedOperation,
    source: &Path,
    target: &Path,
) -> Result<AppliedRecord> {
    let before = fingerprint(target)?;
    let target_link = target
        .is_symlink()
        .then(|| fs::read_link(target))
        .transpose()?;
    let target_content = if target_link.is_some() {
        Some(sha256_bytes(&fs::read(target)?))
    } else {
        before.clone()
    };
    if target_link != operation.target_link || target_content != operation.expected_target_sha256 {
        return Err(Error::Message(format!(
            "fichier modifié entre le plan et l'application : {}",
            target.display()
        )));
    }
    let snapshot_id = format!("{transaction_id}-{index}");
    let storage = snap_dir.join(&snapshot_id);
    fs::create_dir_all(&storage)?;
    let snapshot_kind = capture(target, &storage)?;
    if let Some(hash) = &before {
        if sha256_bytes(&fs::read(storage.join("payload"))?) != *hash {
            return Err(Error::Message(format!(
                "sauvegarde non conforme : {}",
                target.display()
            )));
        }
    }
    let after = fingerprint(target)?;
    if before != after {
        return Err(Error::Message(format!(
            "le fichier a changé pendant la sauvegarde : {}",
            target.display()
        )));
    }
    let input = fs::read(source)?;
    let symlink_target = source.canonicalize()?;
    if operation.expected_source_sha256.as_ref() != Some(&sha256_bytes(&input))
        || (operation.kind == "create_symlink"
            && operation.link_destination.as_ref() != Some(&symlink_target))
    {
        return Err(Error::Message(format!(
            "source modifiée depuis l’aperçu : {}. Relance l’aperçu.",
            source.display()
        )));
    }
    let source_bytes = operation
        .merged_content
        .as_deref()
        .map(str::as_bytes)
        .unwrap_or(&input);
    match operation.kind.as_str() {
        "create_symlink" => {
            replace_with_symlink(target, &symlink_target)?;
        }
        "create_file" | "replace_file" | "merge_file" | "theme_file" => {
            write_atomic(target, source_bytes)?;
        }
        other => return Err(Error::Message(format!("opération inconnue : {other}"))),
    }
    let expected = if operation.kind == "create_symlink" {
        sha256_bytes(symlink_target.as_os_str().as_bytes())
    } else {
        sha256_bytes(source_bytes)
    };
    let record = AppliedRecord {
        operation_id: snapshot_id.clone(),
        transaction_id: transaction_id.to_string(),
        profile_id: profile_id.to_string(),
        kind: operation.kind.clone(),
        target_path: target.display().to_string(),
        source_path: source.display().to_string(),
        snapshot_id,
        snapshot_kind,
        storage_path: storage.display().to_string(),
        before_sha256: before.unwrap_or_default(),
        after_sha256: expected,
        detail: operation.detail.clone(),
        created_at: now_stamp(),
    };
    if !matches!(fingerprint(target), Ok(Some(hash)) if hash == record.after_sha256) {
        StagedRestore::prepare(&record)?.install()?;
        return Err(Error::Message(format!(
            "vérification échouée, fichier restauré : {}",
            target.display()
        )));
    }
    Ok(record)
}

fn guard_paths(home: &Path, source: &Path, target: &Path) -> Result<()> {
    check_target(&target.display().to_string(), home)?;
    let home_real = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
    let source_real = source.canonicalize()?;
    if !source_real.starts_with(&home_real) {
        return Err(Error::Manifest(format!(
            "source hors du répertoire utilisateur : {}",
            source.display()
        )));
    }
    if let Some(parent) = target.parent() {
        if !parent.exists() {
            let lexical = lexical_clean(target);
            if !lexical.starts_with(home) {
                return Err(Error::Manifest(format!(
                    "cible hors du répertoire utilisateur : {}",
                    target.display()
                )));
            }
            fs::create_dir_all(parent)?;
        }
        let parent_real = parent.canonicalize()?;
        if !parent_real.starts_with(&home_real) {
            return Err(Error::Manifest(format!(
                "dossier cible hors du répertoire utilisateur : {}",
                parent.display()
            )));
        }
    }
    if target.exists() {
        let real = target.canonicalize()?;
        if !real.starts_with(&home_real) {
            return Err(Error::Manifest(format!(
                "la cible résolue sort du répertoire utilisateur : {}",
                target.display()
            )));
        }
    }
    Ok(())
}

fn capture(target: &Path, storage: &Path) -> Result<String> {
    let meta = match fs::symlink_metadata(target) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            fs::write(storage.join("kind"), "absent")?;
            return Ok("absent".into());
        }
        Err(err) => return Err(err.into()),
    };
    if meta.file_type().is_symlink() {
        let link = fs::read_link(target)?;
        fs::write(storage.join("kind"), "symlink")?;
        fs::write(storage.join("payload"), link.as_os_str().as_bytes())?;
        Ok("symlink".into())
    } else {
        fs::write(storage.join("kind"), "file")?;
        fs::copy(target, storage.join("payload"))?;
        Ok("file".into())
    }
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| Error::Message("cible sans dossier".into()))?;
    fs::create_dir_all(parent)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    tmp.write_all(bytes)?;
    if let Ok(meta) = fs::symlink_metadata(target) {
        if meta.is_file() {
            tmp.as_file().set_permissions(fs::Permissions::from_mode(
                meta.permissions().mode() & 0o777,
            ))?;
        }
    }
    tmp.as_file().sync_all()?;
    tmp.persist(target).map_err(|err| err.error)?;
    Ok(())
}

fn replace_with_symlink(target: &Path, source: &Path) -> Result<()> {
    let parent = target
        .parent()
        .ok_or_else(|| Error::Message("cible sans dossier".into()))?;
    let dir = tempfile::tempdir_in(parent)?;
    let link = dir.path().join("link");
    symlink(source, &link)?;
    fs::rename(link, target)?;
    Ok(())
}

fn rollback_records(records: &[AppliedRecord]) -> Result<()> {
    restore_records(records, || Ok(()))
}

// Prepare every replacement on the target filesystem before touching any live
// file. Keep the current inode until the whole batch, including SQLite, commits.
struct StagedRestore<'a> {
    record: &'a AppliedRecord,
    dir: tempfile::TempDir,
}

impl<'a> StagedRestore<'a> {
    fn prepare(record: &'a AppliedRecord) -> Result<Self> {
        let target = Path::new(&record.target_path);
        let storage = Path::new(&record.storage_path);
        let dir = tempfile::tempdir_in(
            target
                .parent()
                .ok_or_else(|| Error::Message("cible sans dossier".into()))?,
        )?;
        let replacement = dir.path().join("replacement");
        let invalid = || {
            Error::Message(format!(
                "sauvegarde absente ou corrompue : {}",
                target.display()
            ))
        };
        if fs::read_to_string(storage.join("kind")).map_err(|_| invalid())? != record.snapshot_kind
        {
            return Err(invalid());
        }
        match record.snapshot_kind.as_str() {
            "absent" if record.before_sha256.is_empty() => {}
            "file" | "symlink" => {
                let payload = storage.join("payload");
                let meta = fs::symlink_metadata(&payload).map_err(|_| invalid())?;
                if !meta.is_file() {
                    return Err(invalid());
                }
                let bytes = fs::read(&payload).map_err(|_| invalid())?;
                if sha256_bytes(&bytes) != record.before_sha256 {
                    return Err(invalid());
                }
                if record.snapshot_kind == "file" {
                    fs::write(&replacement, &bytes)?;
                    fs::set_permissions(
                        &replacement,
                        fs::Permissions::from_mode(meta.permissions().mode() & 0o777),
                    )?;
                } else {
                    symlink(std::ffi::OsStr::from_bytes(&bytes), &replacement)?;
                }
            }
            _ => return Err(invalid()),
        }
        fs::hard_link(target, dir.path().join("original"))?;
        Ok(Self { record, dir })
    }

    fn install(&self) -> Result<()> {
        let target = &self.record.target_path;
        if self.record.snapshot_kind == "absent" {
            fs::remove_file(target)?;
        } else {
            fs::rename(self.dir.path().join("replacement"), target)?;
        }
        Ok(())
    }
}

fn restore_records(records: &[AppliedRecord], commit: impl FnOnce() -> Result<()>) -> Result<()> {
    let check = |r: &AppliedRecord| -> Result<()> {
        let target = Path::new(&r.target_path);
        if fingerprint(target)?.as_deref() != Some(&r.after_sha256)
            || target.is_symlink() != (r.kind == "create_symlink")
        {
            return Err(Error::Message(format!(
                "restauration refusée : {} a changé depuis l'application",
                r.target_path
            )));
        }
        Ok(())
    };
    let mut staged = Vec::new();
    for record in records.iter().rev() {
        check(record)?;
        staged.push(StagedRestore::prepare(record)?);
    }
    let mut installed = 0;
    let result = staged
        .iter()
        .try_for_each(|item| -> Result<()> {
            check(item.record)?;
            item.install()?;
            installed += 1;
            Ok(())
        })
        .and_then(|()| commit());
    if let Err(err) = result {
        let mut failed = Vec::new();
        for item in staged.into_iter().take(installed).rev() {
            if fs::rename(item.dir.path().join("original"), &item.record.target_path).is_err() {
                failed.push(item.dir.keep());
            }
        }
        if !failed.is_empty() {
            return Err(Error::Message(format!(
                "{err} ; copies à récupérer : {failed:?}"
            )));
        }
        return Err(err);
    }
    Ok(())
}

fn fingerprint(path: &Path) -> Result<Option<String>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    if meta.file_type().is_symlink() {
        let link = fs::read_link(path)?;
        return Ok(Some(sha256_bytes(link.as_os_str().as_bytes())));
    }
    let bytes = fs::read(path)?;
    Ok(Some(sha256_bytes(&bytes)))
}

pub(crate) fn sha256_bytes(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn transaction_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}")
}

fn now_stamp() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    format!("{seconds}")
}

fn lexical_clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for part in path.components() {
        match part {
            std::path::Component::ParentDir => {
                out.pop();
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out
}
