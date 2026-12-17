//! Filter command handlers.

use crate::models::filter::{FilterExpr, FilterPreset};
use crate::commands::pipeline_state;
use crate::storage::Database;
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};
use tauri::State;

static DATABASE: OnceLock<Arc<Mutex<Option<Database>>>> = OnceLock::new();

fn get_db() -> &'static Arc<Mutex<Option<Database>>> {
    DATABASE.get_or_init(|| Arc::new(Mutex::new(None)))
}

/// Initialize the database.
pub fn init_database(app_dir: &Path) -> Result<(), String> {
    let db_path = app_dir.join("logviewer.db");
    let db = Database::open(&db_path).map_err(|e| e.to_string())?;
    let mut database = get_db().lock().unwrap();
    *database = Some(db);
    Ok(())
}

/// Apply a filter to a source.
pub async fn apply(handle_id: usize, expr: FilterExpr) -> Result<(), String> {
    pipeline_state::with_pipeline(|pipeline| pipeline.apply_filter(handle_id, Some(expr)))
}

/// Clear the filter for a source.
pub async fn clear(handle_id: usize) -> Result<(), String> {
    pipeline_state::with_pipeline(|pipeline| pipeline.apply_filter(handle_id, None))
}

/// Save a filter preset.
pub async fn save_preset(preset: FilterPreset) -> Result<(), String> {
    let guard = get_db().lock().unwrap();
    let db = guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;
    db.conn().lock().unwrap().execute(
        "INSERT OR REPLACE INTO filter_presets (name, description, expr) VALUES (?, ?, ?)",
        rusqlite::params![preset.name, preset.description, serde_json::to_string(&preset.expr).unwrap_or_default()],
    ).map_err(|e| e.to_string())?;
    Ok(())
}

/// Load a filter preset by name.
pub async fn load_preset(name: String) -> Result<FilterPreset, String> {
    let guard = get_db().lock().unwrap();
    let db = guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;
    let conn = db.conn();
    let conn = conn.lock().unwrap();
    conn.query_row(
        "SELECT name, description, expr, created_at, updated_at FROM filter_presets WHERE name = ?",
        rusqlite::params![name],
        |row| {
            let expr_str: String = row.get(2)?;
            let expr = serde_json::from_str(&expr_str).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
            Ok(FilterPreset {
                name: row.get(0)?,
                description: row.get(1).ok(),
                expr,
                created_at: row.get(3)?,
                updated_at: row.get(4)?,
            })
        },
    ).map_err(|e| {
        if matches!(e, rusqlite::Error::QueryReturnedNoRows) {
            format!("Preset '{}' not found", name)
        } else {
            e.to_string()
        }
    })
}

/// List all filter presets.
pub async fn list_presets() -> Result<Vec<FilterPreset>, String> {
    let guard = get_db().lock().unwrap();
    let db = guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;
    let conn = db.conn();
    let conn = conn.lock().unwrap();
    let mut stmt = conn.prepare("SELECT name, description, expr, created_at, updated_at FROM filter_presets").map_err(|e| e.to_string())?;
    let presets = stmt.query_map([], |row| {
        let expr_str: String = row.get(2)?;
        let expr = serde_json::from_str(&expr_str).map_err(|e| rusqlite::Error::ToSqlConversionFailure(Box::new(e)))?;
        Ok(FilterPreset {
            name: row.get(0)?,
            description: row.get(1).ok(),
            expr,
            created_at: row.get(3)?,
            updated_at: row.get(4)?,
        })
    }).map_err(|e| e.to_string())?;
    presets.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}

/// Delete a filter preset.
pub async fn delete_preset(name: String) -> Result<(), String> {
    let guard = get_db().lock().unwrap();
    let db = guard.as_ref().ok_or_else(|| "Database not initialized".to_string())?;
    let conn = db.conn();
    let conn = conn.lock().unwrap();
    let rows = conn.execute("DELETE FROM filter_presets WHERE name = ?", rusqlite::params![name]).map_err(|e| e.to_string())?;
    if rows == 0 {
        Err("Preset not found".to_string())
    } else {
        Ok(())
    }
}