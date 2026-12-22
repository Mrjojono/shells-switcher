use std::path::Path;

use rusqlite::{params, Connection};

use crate::discovery::{DetectedComponent, EnvironmentFacts};
use crate::error::{Error, Result};
use crate::manifest::profile::ProfileDefinition;
use crate::registry;

const APPLICATION_ID: i64 = 0x4C43_5031;

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(path).map_err(db)?;
        conn.pragma_update(None, "foreign_keys", "ON").map_err(db)?;
        conn.pragma_update(None, "busy_timeout", 5000).map_err(db)?;
        conn.pragma_update(None, "synchronous", "FULL").map_err(db)?;
        conn.pragma_update(None, "journal_mode", "WAL").map_err(db)?;

        let application_id: i64 = conn
            .query_row("PRAGMA application_id", [], |row| row.get(0))
            .map_err(db)?;
        let user_version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(db)?;
        let tables: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
                [],
                |row| row.get(0),
            )
            .map_err(db)?;

        if application_id == 0 && tables == 0 && user_version == 0 {
            init(&conn)?;
        } else if application_id != APPLICATION_ID {
            return Err(Error::Database(format!(
                "fichier SQLite refusé (application_id={application_id}). Une copie ou un dump sans ce champ n'est pas une base du produit."
            )));
        } else if user_version == 1 {
            migrate_to_2(&conn)?;
            migrate_to_3(&conn)?;
            migrate_to_4(&conn)?;
        } else if user_version == 2 {
            migrate_to_3(&conn)?;
            migrate_to_4(&conn)?;
        } else if user_version == 3 {
            migrate_to_4(&conn)?;
        } else if user_version != 4 {
            return Err(Error::Database(format!(
                "schéma de base {user_version} refusé : seules les versions 1 à 4 sont connues"
            )));
        }
        for builtin in registry::BUILTINS {
            conn.execute(
                "INSERT OR IGNORE INTO component (id, origin, plugin_id) VALUES (?1, 'builtin', NULL)",
                params![builtin.id],
            )
            .map_err(db)?;
        }
        Ok(Self { conn })
    }

    pub fn save_detection(
        &self,
        environment: &EnvironmentFacts,
        components: &[DetectedComponent],
    ) -> Result<()> {
        let now = now_rfc3339();
        let tx = self.conn.unchecked_transaction().map_err(db)?;
        tx.execute("DELETE FROM observed_file", []).map_err(db)?;
        tx.execute("DELETE FROM installation", []).map_err(db)?;
        tx.execute("DELETE FROM package_manager", []).map_err(db)?;
        tx.execute("DELETE FROM environment", []).map_err(db)?;
        tx.execute(
            "INSERT INTO environment (id, os_id, os_version, arch, detected_at) VALUES (1, ?1, ?2, ?3, ?4)",
            params![environment.os_id, environment.os_version, environment.arch, now],
        )
        .map_err(db)?;
        for name in &environment.package_managers {
            tx.execute(
                "INSERT INTO package_manager (name, available) VALUES (?1, 1)",
                params![name],
            )
            .map_err(db)?;
        }
        for component in components {
            tx.execute(
                "INSERT INTO installation (component_id, install_state, detect_state, version, executable, checked_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    component.id,
                    component.install_state,
                    component.detect_state,
                    component.version,
                    component.executable,
                    now
                ],
            )
            .map_err(db)?;
            if component.files.is_empty() {
                tx.execute(
                    "INSERT INTO observed_file (component_id, path, content_sha256, config_state) VALUES (?1, '', NULL, 'unconfigured')",
                    params![component.id],
                )
                .map_err(db)?;
            }
            for file in &component.files {
                tx.execute(
                    "INSERT INTO observed_file (component_id, path, content_sha256, config_state) VALUES (?1, ?2, ?3, ?4)",
                    params![component.id, file.path, file.content_sha256, file.config_state],
                )
                .map_err(db)?;
            }
        }
        tx.commit().map_err(db)?;
        Ok(())
    }

    pub fn upsert_profile(&self, profile: &ProfileDefinition) -> Result<()> {
        let parent = profile.parent.as_deref();
        self.conn
            .execute(
                "INSERT INTO profile_index (id, manifest_path, content_sha256, parent_id, schema_version, loaded_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                 ON CONFLICT(id) DO UPDATE SET
                   manifest_path = excluded.manifest_path,
                   content_sha256 = excluded.content_sha256,
                   parent_id = excluded.parent_id,
                   schema_version = excluded.schema_version,
                   loaded_at = excluded.loaded_at",
                params![
                    profile.id,
                    profile.manifest_path.display().to_string(),
                    profile.content_sha256,
                    parent,
                    profile.schema_version,
                    now_rfc3339()
                ],
            )
            .map_err(db)?;
        Ok(())
    }

    pub fn record_applied(&self, records: &[AppliedRecord]) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(db)?;
        for record in records {
            tx.execute(
                "INSERT INTO snapshot (id, transaction_id, target_path, kind, storage_path, content_sha256, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    record.snapshot_id,
                    record.transaction_id,
                    record.target_path,
                    record.snapshot_kind,
                    record.storage_path,
                    record.before_sha256,
                    record.created_at
                ],
            )
            .map_err(db)?;
            tx.execute(
                "INSERT INTO operation (id, transaction_id, profile_id, kind, target_path, source_path, status, reversible, snapshot_id, before_sha256, after_sha256, detail, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'applied', 1, ?7, ?8, ?9, ?10, ?11)",
                params![
                    record.operation_id,
                    record.transaction_id,
                    record.profile_id,
                    record.kind,
                    record.target_path,
                    record.source_path,
                    record.snapshot_id,
                    record.before_sha256,
                    record.after_sha256,
                    record.detail,
                    record.created_at
                ],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        Ok(())
    }

    pub fn list_transactions(&self) -> Result<Vec<TransactionSummary>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT transaction_id, MIN(created_at), COUNT(*), profile_id,
                        CASE WHEN kind = 'theme_file' THEN 'theme' ELSE 'profile' END
                 FROM operation
                 WHERE status = 'applied'
                 GROUP BY transaction_id
                 ORDER BY MIN(created_at) DESC, transaction_id DESC",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map([], |row| {
                Ok(TransactionSummary {
                    transaction_id: row.get(0)?,
                    created_at: row.get(1)?,
                    files: row.get(2)?,
                    profile_id: row.get(3)?,
                    kind: row.get(4)?,
                })
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(db)
    }

    pub fn applied_records(&self, transaction_id: &str) -> Result<Vec<AppliedRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT o.id, o.transaction_id, o.profile_id, o.kind, o.target_path, o.source_path,
                        s.id, s.kind, s.storage_path, o.before_sha256, o.after_sha256, o.detail, o.created_at
                 FROM operation o
                 LEFT JOIN snapshot s ON s.id = o.snapshot_id AND s.transaction_id = o.transaction_id
                    AND s.target_path = o.target_path AND s.content_sha256 = o.before_sha256
                 WHERE o.transaction_id = ?1 AND o.status = 'applied'
                 ORDER BY o.rowid ASC",
            )
            .map_err(db)?;
        let rows = stmt
            .query_map(params![transaction_id], |row| {
                Ok(AppliedRecord {
                    operation_id: row.get(0)?,
                    transaction_id: row.get(1)?,
                    profile_id: row.get(2)?,
                    kind: row.get(3)?,
                    target_path: row.get(4)?,
                    source_path: row.get(5)?,
                    snapshot_id: row.get(6)?,
                    snapshot_kind: row.get(7)?,
                    storage_path: row.get(8)?,
                    before_sha256: row.get(9)?,
                    after_sha256: row.get(10)?,
                    detail: row.get(11)?,
                    created_at: row.get(12)?,
                })
            })
            .map_err(db)?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(db)
    }

    pub fn mark_rolled_back(&self, transaction_id: &str) -> Result<()> {
        self.conn
            .execute(
                "UPDATE operation SET status = 'rolled_back' WHERE transaction_id = ?1 AND status = 'applied'",
                params![transaction_id],
            )
            .map_err(db)?;
        Ok(())
    }

    pub fn replace_keybindings(&self, rows: &[crate::keys::StoredBinding]) -> Result<()> {
        let tx = self.conn.unchecked_transaction().map_err(db)?;
        tx.execute("DELETE FROM keybinding", []).map_err(db)?;
        for row in rows {
            tx.execute(
                "INSERT INTO keybinding (id, component_id, combo, action, scope) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![row.id, row.component, row.combo, row.action, row.scope],
            )
            .map_err(db)?;
        }
        tx.commit().map_err(db)?;
        Ok(())
    }

    pub fn record_plugin(
        &self,
        id: &str,
        sha256: &str,
        declared: &str,
        artifact_path: &str,
    ) -> Result<()> {
        self.conn
            .execute(
                "INSERT INTO plugin (id, sha256, declared, artifact_path, recorded_at) VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET sha256 = excluded.sha256, declared = excluded.declared, artifact_path = excluded.artifact_path, recorded_at = excluded.recorded_at",
                params![id, sha256, declared, artifact_path, now_rfc3339()],
            )
            .map_err(db)?;
        Ok(())
    }

    pub fn plugin_artifact(&self, id: &str) -> Result<Option<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare("SELECT artifact_path, sha256 FROM plugin WHERE id = ?1")
            .map_err(db)?;
        let mut rows = stmt
            .query_map(params![id], |row| Ok((row.get(0)?, row.get(1)?)))
            .map_err(db)?;
        match rows.next() {
            Some(row) => Ok(Some(row.map_err(db)?)),
            None => Ok(None),
        }
    }

    pub fn record_grant(&self, plugin_id: &str, capability: &str) -> Result<()> {
        self.conn
            .execute(
                "INSERT OR IGNORE INTO plugin_grant (plugin_id, capability) VALUES (?1, ?2)",
                params![plugin_id, capability],
            )
            .map_err(db)?;
        Ok(())
    }

    pub fn granted_capabilities(&self, plugin_id: &str) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT capability FROM plugin_grant WHERE plugin_id = ?1 ORDER BY capability")
            .map_err(db)?;
        let rows = stmt
            .query_map(params![plugin_id], |row| row.get(0))
            .map_err(db)?;
        rows.collect::<std::result::Result<Vec<_>, _>>().map_err(db)
    }
}

#[derive(Debug, Clone)]
pub struct AppliedRecord {
    pub operation_id: String,
    pub transaction_id: String,
    pub profile_id: String,
    pub kind: String,
    pub target_path: String,
    pub source_path: String,
    pub snapshot_id: String,
    pub snapshot_kind: String,
    pub storage_path: String,
    pub before_sha256: String,
    pub after_sha256: String,
    pub detail: String,
    pub created_at: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TransactionSummary {
    pub transaction_id: String,
    pub created_at: String,
    pub files: i64,
    pub profile_id: String,
    pub kind: String,
}

fn init(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "
        CREATE TABLE environment (
          id INTEGER PRIMARY KEY CHECK (id = 1),
          os_id TEXT NOT NULL,
          os_version TEXT NOT NULL DEFAULT '',
          arch TEXT NOT NULL,
          detected_at TEXT NOT NULL
        );
        CREATE TABLE package_manager (
          name TEXT PRIMARY KEY,
          available INTEGER NOT NULL CHECK (available IN (0, 1))
        );
        CREATE TABLE component (
          id TEXT PRIMARY KEY,
          origin TEXT NOT NULL CHECK (origin IN ('builtin', 'plugin')),
          plugin_id TEXT
        );
        CREATE TABLE installation (
          component_id TEXT PRIMARY KEY REFERENCES component(id),
          install_state TEXT NOT NULL CHECK (install_state IN ('installed', 'missing', 'unknown')),
          detect_state TEXT NOT NULL CHECK (detect_state IN ('detected', 'not_detected', 'unverified')),
          version TEXT NOT NULL DEFAULT '',
          executable TEXT NOT NULL DEFAULT '',
          checked_at TEXT NOT NULL
        );
        CREATE TABLE observed_file (
          id INTEGER PRIMARY KEY,
          component_id TEXT NOT NULL REFERENCES component(id),
          path TEXT NOT NULL,
          content_sha256 TEXT,
          config_state TEXT NOT NULL CHECK (config_state IN ('configured', 'unconfigured', 'invalid')),
          UNIQUE (component_id, path)
        );
        CREATE TABLE profile_index (
          id TEXT PRIMARY KEY,
          manifest_path TEXT NOT NULL,
          content_sha256 TEXT NOT NULL,
          parent_id TEXT,
          schema_version INTEGER NOT NULL,
          loaded_at TEXT NOT NULL
        );
        CREATE TABLE compatibility_report (
          id INTEGER PRIMARY KEY,
          profile_id TEXT NOT NULL REFERENCES profile_index(id),
          status TEXT NOT NULL CHECK (status IN ('compatible', 'warning', 'unsupported')),
          summary TEXT NOT NULL,
          created_at TEXT NOT NULL
        );
        CREATE TABLE dependency (
          id INTEGER PRIMARY KEY,
          profile_id TEXT NOT NULL REFERENCES profile_index(id),
          name TEXT NOT NULL,
          kind TEXT NOT NULL CHECK (kind IN ('required', 'optional', 'technical')),
          version_constraint TEXT NOT NULL DEFAULT '',
          resolution TEXT NOT NULL CHECK (resolution IN ('present', 'missing', 'unknown'))
        );
        ",
    )
    .map_err(db)?;
    conn.execute_batch(PHASE3_TABLES).map_err(db)?;
    conn.execute_batch(PHASE7_TABLES).map_err(db)?;
    conn.pragma_update(None, "application_id", APPLICATION_ID)
        .map_err(db)?;
    conn.pragma_update(None, "user_version", 4).map_err(db)?;
    for builtin in registry::BUILTINS {
        conn.execute(
            "INSERT INTO component (id, origin, plugin_id) VALUES (?1, 'builtin', NULL)",
            params![builtin.id],
        )
        .map_err(db)?;
    }
    Ok(())
}

fn migrate_to_2(conn: &Connection) -> Result<()> {
    conn.execute_batch(PHASE3_TABLES).map_err(db)?;
    conn.pragma_update(None, "user_version", 2).map_err(db)?;
    Ok(())
}

fn migrate_to_3(conn: &Connection) -> Result<()> {
    conn.execute_batch(PHASE7_TABLES).map_err(db)?;
    conn.pragma_update(None, "user_version", 3).map_err(db)?;
    Ok(())
}

fn migrate_to_4(conn: &Connection) -> Result<()> {
    let has_col: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM pragma_table_info('plugin') WHERE name = 'artifact_path'",
            [],
            |row| row.get(0),
        )
        .map_err(db)?;
    if has_col == 0 {
        conn.execute(
            "ALTER TABLE plugin ADD COLUMN artifact_path TEXT NOT NULL DEFAULT ''",
            [],
        )
        .map_err(db)?;
    }
    conn.pragma_update(None, "user_version", 4).map_err(db)?;
    Ok(())
}

const PHASE7_TABLES: &str = "
CREATE TABLE IF NOT EXISTS keybinding (
  id TEXT PRIMARY KEY,
  component_id TEXT NOT NULL,
  combo TEXT NOT NULL,
  action TEXT NOT NULL,
  scope TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS plugin (
  id TEXT PRIMARY KEY,
  sha256 TEXT NOT NULL,
  declared TEXT NOT NULL,
  artifact_path TEXT NOT NULL DEFAULT '',
  recorded_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS plugin_grant (
  plugin_id TEXT NOT NULL REFERENCES plugin(id),
  capability TEXT NOT NULL,
  PRIMARY KEY (plugin_id, capability)
);
";

const PHASE3_TABLES: &str = "
CREATE TABLE IF NOT EXISTS snapshot (
  id TEXT PRIMARY KEY,
  transaction_id TEXT NOT NULL,
  target_path TEXT NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('absent', 'file', 'symlink')),
  storage_path TEXT NOT NULL,
  content_sha256 TEXT,
  created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS operation (
  id TEXT PRIMARY KEY,
  transaction_id TEXT NOT NULL,
  profile_id TEXT NOT NULL,
  kind TEXT NOT NULL,
  target_path TEXT NOT NULL,
  source_path TEXT NOT NULL,
  status TEXT NOT NULL CHECK (status IN ('applied', 'failed', 'rolled_back')),
  reversible INTEGER NOT NULL,
  snapshot_id TEXT,
  before_sha256 TEXT,
  after_sha256 TEXT,
  detail TEXT NOT NULL,
  created_at TEXT NOT NULL
);
";

fn db(err: rusqlite::Error) -> Error {
    Error::Database(err.to_string())
}

fn now_rfc3339() -> String {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .unwrap_or(0);
    let days = (seconds / 86_400) as i64;
    let tod = seconds % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02}T{hh:02}:{mm:02}:{ss:02}Z",
        hh = tod / 3600,
        mm = (tod % 3600) / 60,
        ss = tod % 60
    )
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}
