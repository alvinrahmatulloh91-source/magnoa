//! Per-profile SQLite storage (PRD 10.5, FR-03/05/08/09/17).
//!
//! Separate from engine-owned website storage (cookies/cache live in the
//! engine's data manager per profile). All tables are created by versioned
//! migrations; `open_or_rebuild` implements the PRD 10.6 corruption policy
//! (keep the corrupt file as `.corrupt-<ts>`, start a fresh database)
//! instead of silently discarding data.
//!
//! Technology note (decision D-13): rusqlite with the bundled SQLite is
//! used for v1 rather than SQLx — runtime queries only, no compile-time
//! database requirement, smaller dependency surface. The public API is
//! shaped so a later move to SQLx does not change callers in the host.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub const SCHEMA_VERSION: i64 = 1;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("database lock poisoned")]
    Poisoned,
    #[error("unsupported backup format version: {0}")]
    BackupVersion(i64),
}

pub type StorageResult<T> = Result<T, StorageError>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bookmark {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub folder: String,
    pub created_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub visited_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadRecord {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub path: String,
    /// queued | active | completed | failed | cancelled
    pub status: String,
    /// safe | warning | dangerous
    pub risk: String,
    pub reason: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionGrant {
    pub origin: String,
    pub kind: String,
    pub allowed: bool,
    pub updated_at: i64,
}

/// Versioned portable backup payload (FR-17).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BookmarkBackup {
    pub format: String,
    pub version: i64,
    pub bookmarks: Vec<Bookmark>,
}

pub struct Database {
    conn: Mutex<Connection>,
    path: PathBuf,
}

impl Database {
    /// Open (creating if needed) the database at `path` and migrate to the
    /// current schema version.
    pub fn open(path: impl AsRef<Path>) -> StorageResult<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(&path)?;
        let db = Self {
            conn: Mutex::new(conn),
            path,
        };
        db.migrate()?;
        Ok(db)
    }

    /// Open, but if integrity validation fails, preserve the corrupt file
    /// next to the original (`<name>.corrupt-<unix>`) and rebuild (PRD 10.6).
    pub fn open_or_rebuild(path: impl AsRef<Path>, now_unix: i64) -> StorageResult<Self> {
        let path = path.as_ref().to_path_buf();
        match Self::open(&path).and_then(|db| {
            if db.integrity_ok() {
                Ok(db)
            } else {
                Err(StorageError::Io(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "integrity check failed",
                )))
            }
        }) {
            Ok(db) => Ok(db),
            Err(_) if path.exists() => {
                let backup = path.with_extension(format!("corrupt-{now_unix}"));
                let _ = std::fs::rename(&path, &backup);
                tracing::warn!(backup = %backup.display(), "database rebuilt after corruption; original preserved");
                Self::open(&path)
            }
            Err(e) => Err(e),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn migrate(&self) -> StorageResult<()> {
        let conn = self.lock()?;
        let version: i64 = conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_version",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        if version >= SCHEMA_VERSION {
            return Ok(());
        }
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_version (version INTEGER PRIMARY KEY);
             CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             CREATE TABLE IF NOT EXISTS bookmarks (
               id INTEGER PRIMARY KEY AUTOINCREMENT, url TEXT NOT NULL, title TEXT NOT NULL DEFAULT '',
               folder TEXT NOT NULL DEFAULT '', created_at INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS history (
               id INTEGER PRIMARY KEY AUTOINCREMENT, url TEXT NOT NULL, title TEXT NOT NULL DEFAULT '',
               visited_at INTEGER NOT NULL);
             CREATE INDEX IF NOT EXISTS idx_history_visited ON history(visited_at DESC);
             CREATE TABLE IF NOT EXISTS downloads (
               id TEXT PRIMARY KEY, url TEXT NOT NULL, filename TEXT NOT NULL, path TEXT NOT NULL,
               status TEXT NOT NULL, risk TEXT NOT NULL, reason TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS permission_grants (
               origin TEXT NOT NULL, kind TEXT NOT NULL, allowed INTEGER NOT NULL, updated_at INTEGER NOT NULL,
               PRIMARY KEY (origin, kind));
             CREATE TABLE IF NOT EXISTS site_policies (
               origin TEXT PRIMARY KEY, level TEXT NOT NULL, updated_at INTEGER NOT NULL);
             CREATE TABLE IF NOT EXISTS session_snapshots (
               profile_id TEXT PRIMARY KEY, snapshot_json TEXT NOT NULL, saved_at INTEGER NOT NULL);",
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO schema_version(version) VALUES (?1)",
            params![SCHEMA_VERSION],
        )?;
        Ok(())
    }

    pub fn integrity_ok(&self) -> bool {
        let Ok(conn) = self.lock() else { return false };
        conn.query_row("PRAGMA integrity_check", [], |r| {
            let s: String = r.get(0)?;
            Ok(s == "ok")
        })
        .unwrap_or(false)
    }

    fn lock(&self) -> StorageResult<std::sync::MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|_| StorageError::Poisoned)
    }

    // -- settings ---------------------------------------------------------
    pub fn set_setting(&self, key: &str, value: &str) -> StorageResult<()> {
        self.lock()?.execute(
            "INSERT INTO settings(key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> StorageResult<Option<String>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(params![key])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get::<_, String>(0)?),
            None => None,
        })
    }

    pub fn all_settings(&self) -> StorageResult<Vec<(String, String)>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT key, value FROM settings ORDER BY key")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    // -- bookmarks --------------------------------------------------------
    pub fn add_bookmark(
        &self,
        url: &str,
        title: &str,
        folder: &str,
        now: i64,
    ) -> StorageResult<i64> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO bookmarks(url, title, folder, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![url, title, folder, now],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_bookmarks(&self) -> StorageResult<Vec<Bookmark>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, url, title, folder, created_at FROM bookmarks ORDER BY created_at DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Bookmark {
                id: r.get(0)?,
                url: r.get(1)?,
                title: r.get(2)?,
                folder: r.get(3)?,
                created_at: r.get(4)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn delete_bookmark(&self, id: i64) -> StorageResult<bool> {
        Ok(self
            .lock()?
            .execute("DELETE FROM bookmarks WHERE id = ?1", params![id])?
            > 0)
    }

    pub fn export_bookmarks_json(&self) -> StorageResult<String> {
        let backup = BookmarkBackup {
            format: "magnoa-bookmarks".to_string(),
            version: 1,
            bookmarks: self.list_bookmarks()?,
        };
        Ok(serde_json::to_string_pretty(&backup)?)
    }

    /// Import a portable backup. Restore is tested by callers, never assumed.
    pub fn import_bookmarks_json(&self, json: &str) -> StorageResult<usize> {
        let backup: BookmarkBackup = serde_json::from_str(json)?;
        if backup.version != 1 || backup.format != "magnoa-bookmarks" {
            return Err(StorageError::BackupVersion(backup.version));
        }
        let mut count = 0;
        for b in &backup.bookmarks {
            self.add_bookmark(&b.url, &b.title, &b.folder, b.created_at)?;
            count += 1;
        }
        Ok(count)
    }

    // -- history ----------------------------------------------------------
    pub fn add_history(&self, url: &str, title: &str, now: i64) -> StorageResult<i64> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO history(url, title, visited_at) VALUES (?1, ?2, ?3)",
            params![url, title, now],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn list_history(
        &self,
        limit: i64,
        query: Option<&str>,
    ) -> StorageResult<Vec<HistoryEntry>> {
        let conn = self.lock()?;
        let mut out = Vec::new();
        if let Some(q) = query.filter(|q| !q.is_empty()) {
            let mut stmt = conn.prepare(
                "SELECT id, url, title, visited_at FROM history
                 WHERE url LIKE ?1 OR title LIKE ?1 ORDER BY visited_at DESC, id DESC LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![format!("%{q}%"), limit], map_history)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = conn.prepare(
                "SELECT id, url, title, visited_at FROM history ORDER BY visited_at DESC, id DESC LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![limit], map_history)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    /// Clear history older than `before_unix` (all rows when None).
    pub fn clear_history(&self, before_unix: Option<i64>) -> StorageResult<usize> {
        let conn = self.lock()?;
        let n = match before_unix {
            Some(t) => conn.execute("DELETE FROM history WHERE visited_at < ?1", params![t])?,
            None => conn.execute("DELETE FROM history", [])?,
        };
        Ok(n)
    }

    // -- downloads --------------------------------------------------------
    pub fn new_download_id() -> String {
        Uuid::new_v4().to_string()
    }

    pub fn upsert_download(&self, rec: &DownloadRecord) -> StorageResult<()> {
        self.lock()?.execute(
            "INSERT INTO downloads(id, url, filename, path, status, risk, reason, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(id) DO UPDATE SET status = excluded.status, path = excluded.path,
               risk = excluded.risk, reason = excluded.reason, updated_at = excluded.updated_at",
            params![
                rec.id, rec.url, rec.filename, rec.path, rec.status, rec.risk, rec.reason,
                rec.created_at, rec.updated_at
            ],
        )?;
        Ok(())
    }

    pub fn update_download_status(
        &self,
        id: &str,
        status: &str,
        path: Option<&str>,
        now: i64,
    ) -> StorageResult<bool> {
        let conn = self.lock()?;
        let n = match path {
            Some(p) => conn.execute(
                "UPDATE downloads SET status = ?1, path = ?2, updated_at = ?3 WHERE id = ?4",
                params![status, p, now, id],
            )?,
            None => conn.execute(
                "UPDATE downloads SET status = ?1, updated_at = ?2 WHERE id = ?3",
                params![status, now, id],
            )?,
        };
        Ok(n > 0)
    }

    pub fn list_downloads(&self) -> StorageResult<Vec<DownloadRecord>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id, url, filename, path, status, risk, reason, created_at, updated_at
             FROM downloads ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(DownloadRecord {
                id: r.get(0)?,
                url: r.get(1)?,
                filename: r.get(2)?,
                path: r.get(3)?,
                status: r.get(4)?,
                risk: r.get(5)?,
                reason: r.get(6)?,
                created_at: r.get(7)?,
                updated_at: r.get(8)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // -- permissions & site policies ---------------------------------------
    pub fn set_permission(
        &self,
        origin: &str,
        kind: &str,
        allowed: bool,
        now: i64,
    ) -> StorageResult<()> {
        self.lock()?.execute(
            "INSERT INTO permission_grants(origin, kind, allowed, updated_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(origin, kind) DO UPDATE SET allowed = excluded.allowed, updated_at = excluded.updated_at",
            params![origin, kind, i64::from(allowed), now],
        )?;
        Ok(())
    }

    pub fn list_permissions(&self) -> StorageResult<Vec<PermissionGrant>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT origin, kind, allowed, updated_at FROM permission_grants ORDER BY origin, kind",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(PermissionGrant {
                origin: r.get(0)?,
                kind: r.get(1)?,
                allowed: r.get::<_, i64>(2)? != 0,
                updated_at: r.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn delete_permission(&self, origin: &str, kind: &str) -> StorageResult<bool> {
        Ok(self.lock()?.execute(
            "DELETE FROM permission_grants WHERE origin = ?1 AND kind = ?2",
            params![origin, kind],
        )? > 0)
    }

    pub fn set_site_policy(&self, origin: &str, level: &str, now: i64) -> StorageResult<()> {
        self.lock()?.execute(
            "INSERT INTO site_policies(origin, level, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(origin) DO UPDATE SET level = excluded.level, updated_at = excluded.updated_at",
            params![origin, level, now],
        )?;
        Ok(())
    }

    pub fn list_site_policies(&self) -> StorageResult<Vec<(String, String)>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT origin, level FROM site_policies ORDER BY origin")?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    // -- session snapshots --------------------------------------------------
    pub fn save_session_snapshot(
        &self,
        profile_id: &str,
        snapshot_json: &str,
        now: i64,
    ) -> StorageResult<()> {
        self.lock()?.execute(
            "INSERT INTO session_snapshots(profile_id, snapshot_json, saved_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(profile_id) DO UPDATE SET snapshot_json = excluded.snapshot_json, saved_at = excluded.saved_at",
            params![profile_id, snapshot_json, now],
        )?;
        Ok(())
    }

    pub fn load_session_snapshot(&self, profile_id: &str) -> StorageResult<Option<String>> {
        let conn = self.lock()?;
        let mut stmt =
            conn.prepare("SELECT snapshot_json FROM session_snapshots WHERE profile_id = ?1")?;
        let mut rows = stmt.query(params![profile_id])?;
        Ok(match rows.next()? {
            Some(row) => Some(row.get::<_, String>(0)?),
            None => None,
        })
    }
}

fn map_history(r: &rusqlite::Row<'_>) -> rusqlite::Result<HistoryEntry> {
    Ok(HistoryEntry {
        id: r.get(0)?,
        url: r.get(1)?,
        title: r.get(2)?,
        visited_at: r.get(3)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_db() -> (tempfile::TempDir, Database) {
        let dir = tempfile::tempdir().unwrap();
        let db = Database::open(dir.path().join("profile.sqlite3")).unwrap();
        (dir, db)
    }

    #[test]
    fn settings_round_trip() {
        let (_d, db) = test_db();
        db.set_setting("search_engine", "https://duckduckgo.com/?q={}")
            .unwrap();
        assert_eq!(
            db.get_setting("search_engine").unwrap().as_deref(),
            Some("https://duckduckgo.com/?q={}")
        );
        db.set_setting("search_engine", "https://search.brave.com/search?q={}")
            .unwrap();
        assert_eq!(db.all_settings().unwrap().len(), 1);
    }

    #[test]
    fn bookmarks_add_list_delete_and_backup_restore() {
        let (_d, db) = test_db();
        db.add_bookmark("https://rust-lang.org", "Rust", "", 100)
            .unwrap();
        db.add_bookmark("https://doc.rust-lang.org", "Docs", "dev", 200)
            .unwrap();
        assert_eq!(db.list_bookmarks().unwrap().len(), 2);
        let json = db.export_bookmarks_json().unwrap();
        let (_d2, db2) = test_db();
        assert_eq!(db2.import_bookmarks_json(&json).unwrap(), 2);
        assert_eq!(db2.list_bookmarks().unwrap().len(), 2);
        assert!(db
            .delete_bookmark(db.list_bookmarks().unwrap()[0].id)
            .unwrap());
    }

    #[test]
    fn backup_rejects_unknown_format() {
        let (_d, db) = test_db();
        assert!(matches!(
            db.import_bookmarks_json(r#"{"format":"other","version":9,"bookmarks":[]}"#),
            Err(StorageError::BackupVersion(9))
        ));
    }

    #[test]
    fn history_search_and_clear_range() {
        let (_d, db) = test_db();
        db.add_history("https://rust-lang.org/learn", "Learn Rust", 100)
            .unwrap();
        db.add_history("https://example.com", "Example", 200)
            .unwrap();
        assert_eq!(db.list_history(10, Some("rust")).unwrap().len(), 1);
        assert_eq!(db.clear_history(Some(150)).unwrap(), 1);
        assert_eq!(db.list_history(10, None).unwrap().len(), 1);
        assert_eq!(db.clear_history(None).unwrap(), 1);
    }

    #[test]
    fn downloads_permissions_policies_round_trip() {
        let (_d, db) = test_db();
        let rec = DownloadRecord {
            id: Database::new_download_id(),
            url: "https://example.com/a.zip".into(),
            filename: "a.zip".into(),
            path: "/tmp/a.zip".into(),
            status: "active".into(),
            risk: "warning".into(),
            reason: None,
            created_at: 100,
            updated_at: 100,
        };
        db.upsert_download(&rec).unwrap();
        assert!(db
            .update_download_status(&rec.id, "completed", Some("/tmp/a.zip"), 200)
            .unwrap());
        let listed = db.list_downloads().unwrap();
        assert_eq!(listed[0].status, "completed");

        db.set_permission("https://meet.example", "camera", false, 100)
            .unwrap();
        assert_eq!(db.list_permissions().unwrap().len(), 1);
        assert!(db
            .delete_permission("https://meet.example", "camera")
            .unwrap());

        db.set_site_policy("https://shop.example", "permissive", 100)
            .unwrap();
        assert_eq!(
            db.list_site_policies().unwrap(),
            vec![("https://shop.example".into(), "permissive".into())]
        );
    }

    #[test]
    fn session_snapshot_round_trip() {
        let (_d, db) = test_db();
        db.save_session_snapshot("default", "{\"tabs\":[]}", 100)
            .unwrap();
        assert_eq!(
            db.load_session_snapshot("default").unwrap().as_deref(),
            Some("{\"tabs\":[]}")
        );
        assert_eq!(db.load_session_snapshot("other").unwrap(), None);
    }

    #[test]
    fn integrity_ok_on_fresh_db() {
        let (_d, db) = test_db();
        assert!(db.integrity_ok());
    }
}
