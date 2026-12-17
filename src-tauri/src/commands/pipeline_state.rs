//! Shared pipeline state for commands.

use crate::pipeline::PipelineManager;
use std::sync::{Arc, Mutex, OnceLock};

// Global pipeline manager state
type PipelineState = Arc<Mutex<Option<PipelineManager>>>;

static PIPELINE: OnceLock<PipelineState> = OnceLock::new();

/// Get the global pipeline state.
pub fn get_pipeline() -> &'static PipelineState {
    PIPELINE.get_or_init(|| Arc::new(Mutex::new(None)))
}

/// Initialize the pipeline manager.
pub fn init_pipeline() -> Result<(), String> {
    use crate::pipeline::PipelineConfig;
    let config = PipelineConfig::default();
    let manager = PipelineManager::new(config).map_err(|e| e.to_string())?;
    let mut pipeline = get_pipeline().lock().unwrap();
    *pipeline = Some(manager);
    Ok(())
}

/// Get a reference to the pipeline, returning an error if not initialized.
pub fn with_pipeline<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce(&PipelineManager) -> Result<R, String>,
{
    let guard = get_pipeline().lock().unwrap();
    let pipeline = guard.as_ref().ok_or_else(|| "Pipeline not initialized".to_string())?;
    f(pipeline)
}

/// Get a mutable reference to the pipeline, returning an error if not initialized.
pub fn with_pipeline_mut<F, R>(f: F) -> Result<R, String>
where
    F: FnOnce(&mut PipelineManager) -> Result<R, String>,
{
    let mut guard = get_pipeline().lock().unwrap();
    let pipeline = guard.as_mut().ok_or_else(|| "Pipeline not initialized".to_string())?;
    f(pipeline)
}