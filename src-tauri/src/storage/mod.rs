//! Storage layer: SQLite for metadata, Tantivy for search.

pub mod tantivy;

use crate::models::log_line::LogSource;
use crate::models::filter::FilterPreset;
use crate::models::search::SearchQuery;
use std::path::Path;
use std::sync::{Arc, Mutex};
use rusqlite::{Connection, params, OptionalExtension};

/// Database connection pool for SQLite.
pub struct Database {
    conn: Arc<Mutex<Connection>>,
}

impl Database {
    /// Open or create the database at the given path.
    pub fn open<P: AsRef<Path>>(path: P) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            r#"
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA cache_size = -32768; -- 32MB cache
            PRAGMA temp_store = MEMORY;
            PRAGMA mmap_size = 268435456; -- 256MB mmap

            CREATE TABLE IF NOT EXISTS sessions (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now')),
                name TEXT,
                data TEXT -- JSON
            );

            CREATE TABLE IF NOT EXISTS sources (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                session_id INTEGER NOT NULL,
                path TEXT NOT NULL,
                name TEXT NOT NULL,
                format TEXT NOT NULL,
                line_count INTEGER NOT NULL DEFAULT 0,
                position INTEGER NOT NULL DEFAULT 0,
                bookmarks TEXT, -- JSON array
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (session_id) REFERENCES sessions (id) ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS filter_presets (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT NOT NULL UNIQUE,
                description TEXT,
                expr TEXT NOT NULL, -- JSON
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                updated_at TEXT NOT NULL DEFAULT (datetime('now'))
            );

            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                source_id INTEGER NOT NULL,
                line_number INTEGER NOT NULL,
                annotation TEXT,
                created_at TEXT NOT NULL DEFAULT (datetime('now')),
                FOREIGN KEY (source_id) REFERENCES sources (id) ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_sources_session ON sources(session_id);
            CREATE INDEX IF NOT EXISTS idx_bookmarks_source ON bookmarks(source_id);
            "#,
        )?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    /// Get a connection for transactions.
    pub fn conn(&self) -> Arc<Mutex<Connection>> {
        self.conn.clone()
    }

    // Session operations
    pub fn create_session(&self, name: Option<String>) -> rusqlite::Result<i64> {
        let conn = self.conn.lock().unwrap();
        let name_json = name.as_deref()
            .map(|s| serde_json::to_string(s).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e))))
            .transpose()?;
        conn.execute(
            "INSERT INTO sessions (name, data) VALUES (?, '{}')",
            params![name_json],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_session(&self, id: i64) -> rusqlite::Result<Option<Session>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, created_at, updated_at, name, data FROM sessions WHERE id = ?",
            params![id],
            |row| {
                Ok(Session {
                    id: row.get(0)?,
                    created_at: row.get(1)?,
                    updated_at: row.get(2)?,
                    name: row.get(3)?,
                    data: row.get(4)?,
                })
            },
        ).optional()
    }

    pub fn list_sessions(&self) -> rusqlite::Result<Vec<Session>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, created_at, updated_at, name, data FROM sessions ORDER BY updated_at DESC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Session {
                id: row.get(0)?,
                created_at: row.get(1)?,
                updated_at: row.get(2)?,
                name: row.get(3)?,
                data: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    pub fn update_session(&self, id: i64, name: Option<String>, data: Option<String>) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE sessions SET name = COALESCE(?, name), data = COALESCE(?, data), updated_at = datetime('now') WHERE id = ?",
            params![name, data, id],
        )?;
        Ok(())
    }

    // Source operations
    pub fn add_source(&self, session_id: i64, source: &LogSource) -> rusqlite::Result<i64> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO sources (session_id, path, name, format, line_count, position) VALUES (?, ?, ?, ?, ?, ?)",
            params![
                session_id,
                source.path,
                source.name,
                serde_json::to_string(&source.format).unwrap(),
                source.line_count,
                0i64,
            ],
        )?;
        Ok(conn.last_insert_rowid())
    }

    pub fn get_source(&self, id: i64) -> rusqlite::Result<Option<StoredSource>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT id, session_id, path, name, format, line_count, position, bookmarks FROM sources WHERE id = ?",
            params![id],
            |row| {
                Ok(StoredSource {
                    id: row.get(0)?,
                    session_id: row.get(1)?,
                    path: row.get(2)?,
                    name: row.get(3)?,
                    format: serde_json::from_str(&row.get::<_, String>(4)?).unwrap(),
                    line_count: row.get(5)?,
                    position: row.get(6)?,
                    bookmarks: row.get(7)?,
                })
            },
        ).optional()
    }

    pub fn list_sources(&self, session_id: i64) -> rusqlite::Result<Vec<StoredSource>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, session_id, path, name, format, line_count, position, bookmarks FROM sources WHERE session_id = ?"
        )?;
        let rows = stmt.query_map(params![session_id], |row| {
            Ok(StoredSource {
                id: row.get(0)?,
                session_id: row.get(1)?,
                path: row.get(2)?,
                name: row.get(3)?,
                format: serde_json::from_str(&row.get::<_, String>(4)?).unwrap(),
                line_count: row.get(5)?,
                position: row.get(6)?,
                bookmarks: row.get(7)?,
            })
        })?;
        rows.collect()
    }

    pub fn update_source_position(&self, id: i64, position: i64, line_count: i64) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "UPDATE sources SET position = ?, line_count = ?, updated_at = datetime('now') WHERE id = ?",
            params![position, line_count, id],
        )?;
        Ok(())
    }

    // Filter presets
    pub fn save_filter_preset(&self, preset: &FilterPreset) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT OR REPLACE INTO filter_presets (name, description, expr, updated_at) VALUES (?, ?, ?, datetime('now'))",
            params![
                preset.name,
                preset.description,
                serde_json::to_string(&preset.expr).unwrap(),
            ],
        )?;
        Ok(())
    }

    pub fn load_filter_preset(&self, name: &str) -> rusqlite::Result<Option<FilterPreset>> {
        let conn = self.conn.lock().unwrap();
        conn.query_row(
            "SELECT name, description, expr, created_at, updated_at FROM filter_presets WHERE name = ?",
            params![name],
            |row| {
                Ok(FilterPreset {
                    name: row.get(0)?,
                    description: row.get(1)?,
                    expr: serde_json::from_str(&row.get::<_, String>(2)?).unwrap(),
                    created_at: row.get(3)?,
                    updated_at: row.get(4)?,
                })
            },
        ).optional()
    }

    pub fn list_filter_presets(&self) -> rusqlite::Result<Vec<FilterPreset>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT name, description, expr, created_at, updated_at FROM filter_presets ORDER BY updated_at DESC"
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(FilterPreset {
                name: row.get(0)?,
                description: row.get(1)?,
                expr: serde_json::from_str(&row.get::<_, String>(2)?).unwrap(),
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    pub fn delete_filter_preset(&self, name: &str) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM filter_presets WHERE name = ?", params![name])?;
        Ok(())
    }

    // Bookmarks
    pub fn add_bookmark(&self, source_id: i64, line_number: i64, annotation: Option<String>) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute(
            "INSERT INTO bookmarks (source_id, line_number, annotation) VALUES (?, ?, ?)",
            params![source_id, line_number, annotation],
        )?;
        Ok(())
    }

    pub fn get_bookmarks(&self, source_id: i64) -> rusqlite::Result<Vec<Bookmark>> {
        let conn = self.conn.lock().unwrap();
        let mut stmt = conn.prepare(
            "SELECT id, source_id, line_number, annotation, created_at FROM bookmarks WHERE source_id = ? ORDER BY line_number"
        )?;
        let rows = stmt.query_map(params![source_id], |row| {
            Ok(Bookmark {
                id: row.get(0)?,
                source_id: row.get(1)?,
                line_number: row.get(2)?,
                annotation: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect()
    }

    pub fn delete_bookmark(&self, id: i64) -> rusqlite::Result<()> {
        let conn = self.conn.lock().unwrap();
        conn.execute("DELETE FROM bookmarks WHERE id = ?", params![id])?;
        Ok(())
    }
}

/// Session record.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Session {
    pub id: i64,
    pub created_at: String,
    pub updated_at: String,
    pub name: Option<String>,
    pub data: String,
}

/// Source record with position.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct StoredSource {
    pub id: i64,
    pub session_id: i64,
    pub path: String,
    pub name: String,
    pub format: crate::models::log_line::LogFormat,
    pub line_count: i64,
    pub position: i64,
    pub bookmarks: Option<String>,
}

/// Bookmark record.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Bookmark {
    pub id: i64,
    pub source_id: i64,
    pub line_number: i64,
    pub annotation: Option<String>,
    pub created_at: String,
}