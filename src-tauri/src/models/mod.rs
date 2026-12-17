//! Shared types for IPC between Rust backend and TypeScript frontend.

pub mod filter;
pub mod log_line;
pub mod search;

pub use filter::{CompareOp, FilterExpr, FilterPreset, FilterState, FilterValue};
pub use log_line::{
    FieldType, LogFormat, LogLevel, LogLine, LogSource, OwnedParsedField, ParsedField, UnifiedLogLine,
};
pub use search::{MatchSpan, SearchQuery, SearchResult, SearchStats, SearchSuggestion, SuggestionType, TimeRange};