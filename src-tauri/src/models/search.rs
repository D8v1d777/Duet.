//! Search query and result types.

use serde::{Deserialize, Serialize};

/// Search query with options.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub query: String,
    pub is_regex: bool,
    pub is_case_sensitive: bool,
    pub fields: Option<Vec<String>>, // None = all fields
    pub level_filter: Option<Vec<crate::models::log_line::LogLevel>>,
    pub time_range: Option<TimeRange>,
    pub limit: Option<usize>,
    pub offset: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TimeRange {
    pub start: String, // ISO8601
    pub end: String,
}

/// Search result with highlighting info.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub line: crate::models::log_line::LogLine,
    pub match_spans: Vec<MatchSpan>,
    pub score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MatchSpan {
    pub field: String, // "message", "field:key", "timestamp", "level"
    pub start: usize,
    pub end: usize,
}

/// Search suggestions for autocomplete.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchSuggestion {
    pub text: String,
    #[serde(rename = "type")]
    pub r#type: SuggestionType,
    pub count: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub enum SuggestionType {
    Field,
    Value,
    Level,
    Recent,
}

/// Search statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchStats {
    pub total_hits: u64,
    pub searched_lines: u64,
    pub duration_ms: u64,
}