//! Core log line types shared between Rust backend and TypeScript frontend.
//! These types are serialized via serde_json for IPC.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

/// Log severity levels, ordered by severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Critical,
}

impl LogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Trace => "trace",
            LogLevel::Debug => "debug",
            LogLevel::Info => "info",
            LogLevel::Warn => "warn",
            LogLevel::Error => "error",
            LogLevel::Critical => "critical",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "trace" | "trc" => Some(LogLevel::Trace),
            "debug" | "dbg" => Some(LogLevel::Debug),
            "info" | "inf" => Some(LogLevel::Info),
            "warn" | "warning" | "wrn" => Some(LogLevel::Warn),
            "error" | "err" => Some(LogLevel::Error),
            "fatal" | "crit" | "critical" => Some(LogLevel::Critical),
            _ => None,
        }
    }
}

/// A parsed field from structured log formats (JSON, logfmt).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedField<'a> {
    pub key: Cow<'a, str>,
    pub value: Cow<'a, str>,
    #[serde(rename = "type")]
    pub field_type: FieldType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldType {
    String,
    Number,
    Boolean,
    Null,
}

/// Unified log line structure used throughout the pipeline.
/// Uses zero-copy references where possible (borrowed from mmap buffer).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnifiedLogLine<'a> {
    pub line_number: u64,
    pub byte_offset: u64,
    #[serde(skip)]
    pub raw: Option<&'a [u8]>,
    pub timestamp: Option<String>,
    pub level: Option<LogLevel>,
    pub message: Cow<'a, str>,
    pub fields: Vec<ParsedField<'a>>,
    pub source_id: usize,
}

/// Owned version of UnifiedLogLine for storage and IPC.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    pub line_number: u64,
    pub byte_offset: u64,
    pub timestamp: Option<String>,
    pub level: Option<LogLevel>,
    pub message: String,
    pub fields: Vec<OwnedParsedField>,
    pub source_id: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OwnedParsedField {
    pub key: String,
    pub value: String,
    #[serde(rename = "type")]
    pub field_type: FieldType,
}

impl<'a> From<UnifiedLogLine<'a>> for LogLine {
    fn from(line: UnifiedLogLine<'a>) -> Self {
        LogLine {
            line_number: line.line_number,
            byte_offset: line.byte_offset,
            timestamp: line.timestamp,
            level: line.level,
            message: line.message.into_owned(),
            fields: line.fields.into_iter().map(|f| OwnedParsedField {
                key: f.key.into_owned(),
                value: f.value.into_owned(),
                field_type: f.field_type,
            }).collect(),
            source_id: line.source_id,
        }
    }
}

/// File source metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogSource {
    pub id: usize,
    pub path: String,
    pub name: String,
    pub line_count: u64,
    pub is_tailing: bool,
    pub format: LogFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LogFormat {
    Json,
    Logfmt,
    Syslog,
    Nginx,
    Plain,
    Custom,
}