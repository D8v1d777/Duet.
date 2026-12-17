//! File command handlers.

use crate::models::log_line::{LogLine, LogSource};
use crate::commands::{FileHandleInfo, LogSourceInfo, pipeline_state};
use tauri::{AppHandle, Emitter};

/// Initialize the pipeline manager.
pub fn init_pipeline(_app: &AppHandle) -> Result<(), String> {
    pipeline_state::init_pipeline()
}

/// Open a log file.
pub async fn open(path: String) -> Result<super::FileHandleInfo, String> {
    pipeline_state::with_pipeline_mut(|pipeline| {
        let source = pipeline.open_file(&path, None)?;

        // Get initial lines (first 1000)
        let lines = pipeline.get_lines(source.id, 0, 1000);

        Ok(super::FileHandleInfo {
            handle_id: source.id,
            source: source.into(),
            initial_lines: lines,
        })
    })
}

/// Read a range of lines from a source.
pub async fn read_range(handle_id: usize, start: usize, end: usize) -> Result<Vec<LogLine>, String> {
    pipeline_state::with_pipeline(|pipeline| Ok(pipeline.get_lines(handle_id, start, end)))
}

/// Get tail lines from a source.
pub async fn tail(handle_id: usize, lines: usize) -> Result<Vec<LogLine>, String> {
    pipeline_state::with_pipeline(|pipeline| Ok(pipeline.tail(handle_id, lines)))
}

/// Close a source.
pub async fn close(handle_id: usize) -> Result<(), String> {
    pipeline_state::with_pipeline_mut(|pipeline| {
        pipeline.close_source(handle_id);
        Ok(())
    })
}

/// List all open sources.
pub async fn list_sources() -> Result<Vec<LogSourceInfo>, String> {
    pipeline_state::with_pipeline(|pipeline| {
        let sources = pipeline.list_sources();
        Ok(sources.into_iter().map(Into::into).collect())
    })
}

/// Convert LogSource to LogSourceInfo.
impl From<LogSource> for crate::commands::LogSourceInfo {
    fn from(source: LogSource) -> Self {
        Self {
            id: source.id,
            path: source.path,
            name: source.name,
            line_count: source.line_count,
            is_tailing: source.is_tailing,
            format: source.format,
        }
    }
}

/// Process new data for all sources (called periodically).
pub fn process_all(app: &AppHandle) -> Vec<(usize, Vec<LogLine>)> {
    pipeline_state::with_pipeline_mut(|pipeline| {
        let results = pipeline.process_all();
        // Emit events for new lines
        for (source_id, lines) in &results {
            if !lines.is_empty() {
                let _ = app.emit("log-lines", (source_id, lines));
            }
        }
        Ok(results)
    }).unwrap_or_default()
}