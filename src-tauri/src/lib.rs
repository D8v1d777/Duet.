//! Log Viewer - High-performance native desktop log viewer.
//!
//! Architecture:
//! - Hot path (parse -> index -> search) runs in Rust
//! - UI built in React with TanStack Virtual for 60fps scrolling
//! - IPC via typed serde_json
//! - Zero-copy mmap for file reading
//! - Ring buffer for live tail
//! - Tantivy for full-text search

#![allow(clippy::too_many_arguments)]
// Tauri command serialization generates deeply nested serde types in release
// builds; keep this explicit so optimized builds do not hit Rust's default
// macro/type recursion limit.
#![recursion_limit = "4096"]

pub mod commands;
pub mod models;
pub mod pipeline;
pub mod storage;
pub mod utils;

use crate::commands::{file, filter, search, export, settings, pipeline_state};
use crate::storage::Database;
use std::path::PathBuf;
use tauri::Manager;

/// Application state.
pub struct AppState {
    pub data_dir: PathBuf,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            // Get app data directory
            let data_dir = app.path().app_data_dir()
                .map_err(|e| format!("Failed to get app data dir: {}", e))?;
            std::fs::create_dir_all(&data_dir).map_err(|e| format!("Failed to create data dir: {}", e))?;

            // Initialize pipeline
            pipeline_state::init_pipeline().map_err(|e| format!("Failed to init pipeline: {}", e))?;

            // Initialize databases
            crate::commands::filter::init_database(&data_dir).map_err(|e| format!("Failed to init database: {}", e))?;
            crate::commands::settings::init_settings(&data_dir).map_err(|e| format!("Failed to init settings: {}", e))?;

            // Store app state
            app.manage(AppState { data_dir });

            // Start background processing task
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let mut interval = tokio::time::interval(tokio::time::Duration::from_millis(100));
                loop {
                    interval.tick().await;
                    crate::commands::file::process_all(&app_handle);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Core
            crate::commands::greet,
            // File commands
            crate::commands::file_open,
            crate::commands::file_read_range,
            crate::commands::file_tail,
            crate::commands::file_close,
            crate::commands::file_list_sources,
            // Search commands
            crate::commands::search_query,
            crate::commands::search_suggest,
            // Filter commands
            crate::commands::filter_apply,
            crate::commands::filter_clear,
            crate::commands::filter_save_preset,
            crate::commands::filter_load_preset,
            crate::commands::filter_list_presets,
            crate::commands::filter_delete_preset,
            // Export commands
            crate::commands::export_csv,
            crate::commands::export_json,
            crate::commands::export_text,
            // Settings commands
            crate::commands::settings_get,
            crate::commands::settings_set,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
