//! Color mapping for log levels.

use crate::models::log_line::LogLevel;

/// Get the color for a log level (hex string for frontend).
pub fn level_color(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Error => "#ff4757",
        LogLevel::Warn => "#ffa502",
        LogLevel::Info => "#2ed573",
        LogLevel::Debug => "#70a1ff",
        LogLevel::Trace => "#a55eea",
        LogLevel::Critical => "#d62976",
    }
}

/// Get the background color for a log level (for badges).
pub fn level_bg_color(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Error => "#ff4757",
        LogLevel::Warn => "#ffa502",
        LogLevel::Info => "#2ed573",
        LogLevel::Debug => "#70a1ff",
        LogLevel::Trace => "#a55eea",
        LogLevel::Critical => "#d62976",
    }
}

/// Get the text color for a log level badge.
pub fn level_text_color(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Error | LogLevel::Warn | LogLevel::Info | LogLevel::Debug => "#000000",
        LogLevel::Trace | LogLevel::Critical => "#ffffff",
    }
}

/// Get all level colors as a map for frontend theme.
pub fn all_level_colors() -> std::collections::HashMap<&'static str, &'static str> {
    let mut map = std::collections::HashMap::new();
    map.insert("error", "#ff4757");
    map.insert("warn", "#ffa502");
    map.insert("info", "#2ed573");
    map.insert("debug", "#70a1ff");
    map.insert("trace", "#a55eea");
    map.insert("critical", "#d62976");
    map
}