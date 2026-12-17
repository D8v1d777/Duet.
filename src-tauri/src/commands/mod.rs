//! Tauri command handlers (IPC surface).

pub mod file;
pub mod search;
pub mod filter;
pub mod export;
pub mod settings;
pub mod pipeline_state;

use crate::models::log_line::LogLine;
use crate::models::filter::{FilterExpr, FilterPreset};
use crate::models::search::{SearchQuery, SearchResult, SearchSuggestion};
use crate::models::log_line::{LogFormat, LogLevel, LogSource, UnifiedLogLine};
use tauri::command;

#[command]
pub async fn greet(name: String) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// File commands
#[command]
pub async fn file_open(path: String) -> Result<FileHandleInfo, String> {
    file::open(path).await
}

#[command]
pub async fn file_read_range(handle_id: usize, start: usize, end: usize) -> Result<Vec<LogLine>, String> {
    file::read_range(handle_id, start, end).await
}

#[command]
pub async fn file_tail(handle_id: usize, lines: usize) -> Result<Vec<LogLine>, String> {
    file::tail(handle_id, lines).await
}

#[command]
pub async fn file_close(handle_id: usize) -> Result<(), String> {
    file::close(handle_id).await
}

#[command]
pub async fn file_list_sources() -> Result<Vec<LogSourceInfo>, String> {
    file::list_sources().await
}

// Search commands
#[command]
pub async fn search_query(handle_id: usize, query: SearchQuery) -> Result<Vec<SearchResult>, String> {
    search::query(handle_id, query).await
}

#[command]
pub async fn search_suggest(handle_id: usize, prefix: String) -> Result<Vec<SearchSuggestion>, String> {
    search::suggest(handle_id, prefix).await
}

// Filter commands
#[command]
pub async fn filter_apply(handle_id: usize, expr: FilterExpr) -> Result<(), String> {
    filter::apply(handle_id, expr).await
}

#[command]
pub async fn filter_clear(handle_id: usize) -> Result<(), String> {
    filter::clear(handle_id).await
}

#[command]
pub async fn filter_save_preset(preset: FilterPreset) -> Result<(), String> {
    filter::save_preset(preset).await
}

#[command]
pub async fn filter_load_preset(name: String) -> Result<FilterPreset, String> {
    filter::load_preset(name).await
}

#[command]
pub async fn filter_list_presets() -> Result<Vec<FilterPreset>, String> {
    filter::list_presets().await
}

#[command]
pub async fn filter_delete_preset(name: String) -> Result<(), String> {
    filter::delete_preset(name).await
}

// Export commands
#[command]
pub async fn export_csv(handle_id: usize, expr: Option<FilterExpr>) -> Result<String, String> {
    export::to_csv(handle_id, expr).await
}

#[command]
pub async fn export_json(handle_id: usize, expr: Option<FilterExpr>) -> Result<String, String> {
    export::to_json(handle_id, expr).await
}

#[command]
pub async fn export_text(handle_id: usize, expr: Option<FilterExpr>) -> Result<String, String> {
    export::to_text(handle_id, expr).await
}

// Settings commands
#[command]
pub async fn settings_get(key: String) -> Result<Option<String>, String> {
    settings::get(key).await
}

#[command]
pub async fn settings_set(key: String, value: String) -> Result<(), String> {
    settings::set(key, value).await
}

/// File handle info returned to frontend.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileHandleInfo {
    pub handle_id: usize,
    pub source: LogSourceInfo,
    pub initial_lines: Vec<LogLine>,
}

/// Log source info for frontend.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogSourceInfo {
    pub id: usize,
    pub path: String,
    pub name: String,
    pub line_count: u64,
    pub is_tailing: bool,
    pub format: LogFormat,
}