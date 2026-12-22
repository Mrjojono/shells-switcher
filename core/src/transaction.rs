use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::symlink;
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
    pub blocked: bool,
    pub operations: Vec<PlannedOperation>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlannedOperation {
    pub component: String,
    pub kind: String,
    pub source_path: String,
    pub target_path: String,
    pub expected_target_sha256: Option<String>,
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

pub fn plan_from_diff(profile_id: &str, files: &[FileDiff]) -> ApplyPlan {
    let mut operations = Vec::new();
    for file in files {
        if file.relation == "identical" {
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
        operations.push(PlannedOperation {
            component: file.component.clone(),
            kind: kind.into(),
            source_path: file.source_path.clone(),
            target_path: file.target_path.clone(),
            expected_target_sha256: fingerprint(Path::new(&file.target_path)).unwrap_or(None),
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
    let blocked = operations.iter().any(|operation| operation.blocked);
    ApplyPlan {
        profile_id: profile_id.to_string(),
        blocked,
        operations,
    }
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
    fs::create_dir_all(&snap_dir)?;
    let mut done: Vec<AppliedRecord> = Vec::new();
    for (index, operation) in plan.operations.iter().enumerate() {
        let target = PathBuf::from(&operation.target_path);
        let source = PathBuf::from(&operation.source_path);
        if let Err(err) = guard_paths(&paths.home, &source, &target) {
            rollback_records(&done)?;
            let _ = fs::remove_dir_all(&snap_dir);
            return Err(err);
        }
        match apply_one(&snap_dir, &transaction_id, &plan.profile_id, index, operation, &source, &target) {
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

pub fn restore(store: &Store, transaction_id: &str) -> Result<ApplyReport> {
    let records = store.applied_records(transaction_id)?;
    if records.is_empty() {
        return Err(Error::Message(format!(
            "aucune transaction appliquée : {transaction_id}"
        )));
    }
    for record in &records {
        let current = fingerprint(Path::new(&record.target_path))?;
        if current.as_deref() != Some(record.after_sha256.as_str()) {
            return Err(Error::Message(format!(
                "restauration refusée : {} a changé depuis l'application",
                record.target_path
            )));
        }
    }
    rollback_records(&records)?;
    store.mark_rolled_back(transaction_id)?;
    Ok(ApplyReport {
        applied: true,
        reason: format!("transaction {transaction_id} restaurée"),
        transaction_id: Some(transaction_id.to_string()),
        plan: ApplyPlan {
            profile_id: records[0].profile_id.clone(),
            blocked: false,
            operations: Vec::new(),
        },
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
    if before != operation.expected_target_sha256 {
        return Err(Error::Message(format!(
            "fichier modifié entre le plan et l'application : {}",
            target.display()
        )));
    }
    let snapshot_id = format!("{transaction_id}-{index}");
    let storage = snap_dir.join(&snapshot_id);
    fs::create_dir_all(&storage)?;
    let snapshot_kind = capture(target, &storage)?;
    let after = fingerprint(target)?;
    if before != after {
        return Err(Error::Message(format!(
            "le fichier a changé pendant la sauvegarde : {}",
            target.display()
        )));
    }
    let source_bytes = match &operation.merged_content {
        Some(content) => content.as_bytes().to_vec(),
        None => fs::read(source)?,
    };
    let symlink_target = source.canonicalize()?;
    match operation.kind.as_str() {
        "create_symlink" => {
            replace_with_symlink(target, &symlink_target)?;
        }
        "create_file" | "replace_file" | "merge_file" => {
            write_atomic(target, &source_bytes)?;
        }
        other => return Err(Error::Message(format!("opération inconnue : {other}"))),
    }
    let after_written = fingerprint(target)?;
    let expected = if operation.kind == "create_symlink" {
        Some(sha256_bytes(symlink_target.to_string_lossy().as_bytes()))
    } else {
        Some(sha256_bytes(&source_bytes))
    };
    if after_written != expected {
        restore_one(&AppliedRecord {
            operation_id: String::new(),
            transaction_id: transaction_id.to_string(),
            profile_id: profile_id.to_string(),
            kind: operation.kind.clone(),
            target_path: target.display().to_string(),
            source_path: source.display().to_string(),
            snapshot_id: snapshot_id.clone(),
            snapshot_kind: snapshot_kind.clone(),
            storage_path: storage.display().to_string(),
            before_sha256: before.clone().unwrap_or_default(),
            after_sha256: String::new(),
            detail: String::new(),
            created_at: String::new(),
        })?;
        return Err(Error::Message(format!(
            "vérification échouée, fichier restauré : {}",
            target.display()
        )));
    }
    Ok(AppliedRecord {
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
        after_sha256: expected.unwrap_or_default(),
        detail: operation.detail.clone(),
        created_at: now_stamp(),
    })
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
        Err(_) => {
            fs::write(storage.join("kind"), "absent")?;
            return Ok("absent".into());
        }
    };
    if meta.file_type().is_symlink() {
        let link = fs::read_link(target)?;
        fs::write(storage.join("kind"), "symlink")?;
        fs::write(storage.join("payload"), link.to_string_lossy().as_bytes())?;
        Ok("symlink".into())
    } else {
        fs::write(storage.join("kind"), "file")?;
        fs::copy(target, storage.join("payload"))?;
        Ok("file".into())
    }
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    let parent = target.parent().ok_or_else(|| Error::Message("cible sans dossier".into()))?;
    fs::create_dir_all(parent)?;
    let tmp = parent.join(format!(
        ".{}.linux-customizer.tmp",
        target.file_name().and_then(|name| name.to_str()).unwrap_or("file")
    ));
    {
        let mut file = OpenOptions::new().write(true).create(true).truncate(true).open(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, target)?;
    Ok(())
}

fn replace_with_symlink(target: &Path, source: &Path) -> Result<()> {
    if fs::symlink_metadata(target).is_ok() {
        fs::remove_file(target)?;
    }
    symlink(source, target)?;
    Ok(())
}

fn rollback_records(records: &[AppliedRecord]) -> Result<()> {
    for record in records.iter().rev() {
        restore_one(record)?;
    }
    Ok(())
}

fn restore_one(record: &AppliedRecord) -> Result<()> {
    let target = Path::new(&record.target_path);
    let storage = Path::new(&record.storage_path);
    if fs::symlink_metadata(target).is_ok() {
        fs::remove_file(target)?;
    }
    match record.snapshot_kind.as_str() {
        "absent" => Ok(()),
        "file" => {
            let bytes = fs::read(storage.join("payload"))?;
            write_atomic(target, &bytes)?;
            Ok(())
        }
        "symlink" => {
            let link = fs::read_to_string(storage.join("payload"))?;
            symlink(link.trim_end(), target)?;
            Ok(())
        }
        other => Err(Error::Message(format!("snapshot illisible : {other}"))),
    }
}

fn fingerprint(path: &Path) -> Result<Option<String>> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(_) => return Ok(None),
    };
    if meta.file_type().is_symlink() {
        let link = fs::read_link(path)?;
        return Ok(Some(sha256_bytes(link.to_string_lossy().as_bytes())));
    }
    let bytes = fs::read(path)?;
    Ok(Some(sha256_bytes(&bytes)))
}

fn sha256_bytes(bytes: &[u8]) -> String {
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
