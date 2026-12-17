//! Utility modules.

pub mod color;
pub mod format_detect;
pub mod perf;

pub use color::{all_level_colors, level_bg_color, level_color, level_text_color};
pub use format_detect::{detect_format, format_confidence};
pub use perf::{global_metrics, Metrics, MetricsSnapshot, Timer};