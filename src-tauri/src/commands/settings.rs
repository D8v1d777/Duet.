//! Settings command handlers.

use crate::storage::Database;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::State;

static SETTINGS_DB: OnceLock<Arc<Mutex<Option<Database>>>> = OnceLock::new();

fn get_settings_db() -> &'static Arc<Mutex<Option<Database>>> {
    SETTINGS_DB.get_or_init(|| Arc::new(Mutex::new(None)))
}

/// Initialize the settings database.
pub fn init_settings(app_dir: &Path) -> Result<(), String> {
    let db_path = app_dir.join("settings.db");
    let db = Database::open(&db_path).map_err(|e| e.to_string())?;
    let mut settings_db = get_settings_db().lock().unwrap();
    *settings_db = Some(db);
    Ok(())
}

/// Get a setting value.
pub async fn get(key: String) -> Result<Option<String>, String> {
    let guard = get_settings_db().lock().unwrap();
    let db = guard.as_ref().ok_or_else(|| "Settings database not initialized".to_string())?;

    let conn_arc = db.conn();
    let conn = conn_arc.lock().unwrap();

    match conn.query_row(
        "SELECT value FROM settings WHERE key = ?",
        rusqlite::params![key],
        |row| row.get(0),
    ) {
        Ok(value) => Ok(Some(value)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Set a setting value.
pub async fn set(key: String, value: String) -> Result<(), String> {
    let guard = get_settings_db().lock().unwrap();
    let db = guard.as_ref().ok_or_else(|| "Settings database not initialized".to_string())?;

    let conn_arc = db.conn();
    let conn = conn_arc.lock().unwrap();

    conn.execute(
        "CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL)",
        [],
    ).map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)",
        rusqlite::params![key, value],
    ).map_err(|e| e.to_string())?;

    Ok(())
}