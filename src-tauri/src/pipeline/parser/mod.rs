//! Log parser trait and registry.
//!
//! The parser trait defines the interface for parsing log lines from various formats.
//! Each format implements this trait, and the registry auto-detects the format.

use crate::models::log_line::{LogFormat, LogLevel, ParsedField, UnifiedLogLine};
use std::borrow::Cow;

/// Trait for parsing log lines from a byte buffer.
/// Implementations should be zero-copy where possible, borrowing from the input buffer.
pub trait LogParser: Send + Sync {
    /// Format identifier.
    fn format(&self) -> LogFormat;

    /// Parse a chunk of bytes into log lines.
    /// Returns parsed lines and the number of bytes consumed.
    fn parse_chunk<'a>(&self, chunk: &'a [u8], line_number: &mut u64, source_id: usize) -> Vec<UnifiedLogLine<'a>>;

    /// Try to parse a single line. Returns None if the line doesn't match this format.
    fn try_parse_line<'a>(&self, line: &'a [u8], line_number: u64, source_id: usize) -> Option<UnifiedLogLine<'a>>;

    /// Get format detection confidence (0.0 to 1.0) for a sample.
    fn detect_confidence(&self, sample: &[u8]) -> f32;

    /// Clone this parser as a boxed trait object.
    fn box_clone(&self) -> Box<dyn LogParser>;
}

/// Parsed line result for streaming parsers.
#[derive(Debug)]
pub struct ParsedLine<'a> {
    pub line_number: u64,
    pub byte_offset: u64,
    pub line: UnifiedLogLine<'a>,
}

/// Parser registry for auto-detection and format selection.
pub struct ParserRegistry {
    parsers: Vec<Box<dyn LogParser>>,
}

impl ParserRegistry {
    pub fn new() -> Self {
        let mut registry = Self { parsers: Vec::new() };
        registry.register_default_parsers();
        registry
    }

    fn register_default_parsers(&mut self) {
        self.register(Box::new(JsonParser));
        self.register(Box::new(LogfmtParser));
        self.register(Box::new(SyslogParser));
        self.register(Box::new(NginxParser));
        self.register(Box::new(PlainTextParser));
    }

    pub fn register(&mut self, parser: Box<dyn LogParser>) {
        self.parsers.push(parser);
    }

    /// Detect the best parser for a sample of log data.
    pub fn detect_format(&self, sample: &[u8]) -> Option<&dyn LogParser> {
        self.parsers
            .iter()
            .max_by(|a, b| {
                a.detect_confidence(sample)
                    .partial_cmp(&b.detect_confidence(sample))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|p| p.as_ref())
    }

    /// Get a parser by format.
    pub fn get_parser(&self, format: LogFormat) -> Option<&dyn LogParser> {
        self.parsers.iter().find(|p| p.format() == format).map(|p| p.as_ref())
    }

    /// Get all registered parsers.
    pub fn all_parsers(&self) -> &[Box<dyn LogParser>] {
        &self.parsers
    }
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// JSON log parser (one JSON object per line).
pub struct JsonParser;

impl LogParser for JsonParser {
    fn format(&self) -> LogFormat {
        LogFormat::Json
    }

    fn parse_chunk<'a>(&self, chunk: &'a [u8], line_number: &mut u64, source_id: usize) -> Vec<UnifiedLogLine<'a>> {
        let mut lines = Vec::new();
        let mut start = 0;

        for (i, &byte) in chunk.iter().enumerate() {
            if byte == b'\n' {
                let line = &chunk[start..i];
                if !line.is_empty() {
                    if let Some(parsed) = self.try_parse_line(line, *line_number, source_id) {
                        lines.push(parsed);
                    }
                    *line_number += 1;
                }
                start = i + 1;
            }
        }

        // Handle incomplete line at end (will be processed in next chunk)
        lines
    }

    fn try_parse_line<'a>(&self, line: &'a [u8], line_number: u64, source_id: usize) -> Option<UnifiedLogLine<'a>> {
        let line_str = std::str::from_utf8(line).ok()?;
        let value: serde_json::Value = serde_json::from_str(line_str).ok()?;

        let mut fields = Vec::new();
        let mut level = None;
        let mut timestamp = None;
        let mut message = Cow::Borrowed("");

        if let serde_json::Value::Object(obj) = value {
            for (key, val) in obj {
                match key.to_lowercase().as_str() {
                    "level" | "severity" | "lvl" => {
                        if let Some(s) = val.as_str() {
                            level = LogLevel::from_str(s);
                        }
                    }
                    "timestamp" | "time" | "ts" | "@timestamp" => {
                        timestamp = val.as_str().map(|s| s.to_string());
                    }
                    "message" | "msg" | "log" => {
                        message = Cow::Owned(val.as_str().unwrap_or("").to_string());
                    }
                    _ => {
                        let field_type = match &val {
                            serde_json::Value::String(_) => crate::models::log_line::FieldType::String,
                            serde_json::Value::Number(_) => crate::models::log_line::FieldType::Number,
                            serde_json::Value::Bool(_) => crate::models::log_line::FieldType::Boolean,
                            serde_json::Value::Null => crate::models::log_line::FieldType::Null,
                            _ => crate::models::log_line::FieldType::String,
                        };
                        fields.push(ParsedField {
                            key: Cow::Owned(key),
                            value: Cow::Owned(val.to_string()),
                            field_type,
                        });
                    }
                }
            }
        } else {
            // Non-object JSON, treat whole thing as message
            message = Cow::Owned(line_str.to_string());
        }

        Some(UnifiedLogLine {
            line_number,
            byte_offset: 0, // Will be set by reader
            raw: Some(line),
            timestamp,
            level,
            message,
            fields,
            source_id,
        })
    }

    fn detect_confidence(&self, sample: &[u8]) -> f32 {
        let sample_str = std::str::from_utf8(sample).unwrap_or("");
        let lines: Vec<&str> = sample_str.lines().take(100).collect();
        if lines.is_empty() {
            return 0.0;
        }

        let mut json_count = 0;
        for line in &lines {
            if line.trim().starts_with('{') && line.trim().ends_with('}') {
                if serde_json::from_str::<serde_json::Value>(line).is_ok() {
                    json_count += 1;
                }
            }
        }

        (json_count as f32) / (lines.len() as f32)
    }

    fn box_clone(&self) -> Box<dyn LogParser> {
        Box::new(JsonParser)
    }
}

/// logfmt parser (key=value pairs).
pub struct LogfmtParser;

impl LogParser for LogfmtParser {
    fn format(&self) -> LogFormat {
        LogFormat::Logfmt
    }

    fn parse_chunk<'a>(&self, chunk: &'a [u8], line_number: &mut u64, source_id: usize) -> Vec<UnifiedLogLine<'a>> {
        let mut lines = Vec::new();
        let mut start = 0;

        for (i, &byte) in chunk.iter().enumerate() {
            if byte == b'\n' {
                let line = &chunk[start..i];
                if !line.is_empty() {
                    if let Some(parsed) = self.try_parse_line(line, *line_number, source_id) {
                        lines.push(parsed);
                    }
                    *line_number += 1;
                }
                start = i + 1;
            }
        }

        lines
    }

    fn try_parse_line<'a>(&self, line: &'a [u8], line_number: u64, source_id: usize) -> Option<UnifiedLogLine<'a>> {
        let line_str = std::str::from_utf8(line).ok()?;
        let mut fields = Vec::new();
        let mut level = None;
        let mut timestamp = None;
        let mut message = String::new();

        // Simple logfmt parsing: key=value key="quoted value"
        let mut remaining = line_str;
        while !remaining.is_empty() {
            remaining = remaining.trim_start();
            if remaining.is_empty() { break; }

            // Find key
            let key_end = remaining.find('=')?;
            let key = &remaining[..key_end].trim();
            remaining = &remaining[key_end + 1..];

            // Find value
            let (value, rest) = if remaining.starts_with('"') {
                // Quoted value
                let end = remaining[1..].find('"')?;
                let value = &remaining[1..end + 1];
                remaining = &remaining[end + 2..];
                (value, remaining)
            } else {
                // Unquoted value (space-delimited)
                let end = remaining.find(' ').unwrap_or(remaining.len());
                let value = &remaining[..end];
                remaining = &remaining[end..];
                (value, remaining)
            };

            let field_type = if value.parse::<f64>().is_ok() {
                crate::models::log_line::FieldType::Number
            } else if value.eq_ignore_ascii_case("true") || value.eq_ignore_ascii_case("false") {
                crate::models::log_line::FieldType::Boolean
            } else {
                crate::models::log_line::FieldType::String
            };

            match key.to_lowercase().as_str() {
                "level" | "lvl" | "severity" => level = LogLevel::from_str(value),
                "ts" | "timestamp" | "time" => timestamp = Some(value.to_string()),
                "msg" | "message" => message = value.to_string(),
                _ => fields.push(ParsedField {
                    key: Cow::Owned(key.to_string()),
                    value: Cow::Owned(value.to_string()),
                    field_type,
                }),
            }
        }

        // If no message field was found, use the whole line as message
        if message.is_empty() {
            message = line_str.to_string();
        }

        Some(UnifiedLogLine {
            line_number,
            byte_offset: 0,
            raw: Some(line),
            timestamp,
            level,
            message: Cow::Owned(message),
            fields,
            source_id,
        })
    }

    fn detect_confidence(&self, sample: &[u8]) -> f32 {
        let sample_str = std::str::from_utf8(sample).unwrap_or("");
        let lines: Vec<&str> = sample_str.lines().take(100).collect();
        if lines.is_empty() {
            return 0.0;
        }

        let mut logfmt_count = 0;
        for line in &lines {
            // logfmt typically has multiple key=value pairs
            if line.matches('=').count() >= 2 && !line.trim().starts_with('{') {
                logfmt_count += 1;
            }
        }

        (logfmt_count as f32) / (lines.len() as f32)
    }

    fn box_clone(&self) -> Box<dyn LogParser> {
        Box::new(LogfmtParser)
    }
}

/// Syslog parser (RFC 5424 / RFC 3164).
pub struct SyslogParser;

impl LogParser for SyslogParser {
    fn format(&self) -> LogFormat {
        LogFormat::Syslog
    }

    fn parse_chunk<'a>(&self, chunk: &'a [u8], line_number: &mut u64, source_id: usize) -> Vec<UnifiedLogLine<'a>> {
        let mut lines = Vec::new();
        let mut start = 0;

        for (i, &byte) in chunk.iter().enumerate() {
            if byte == b'\n' {
                let line = &chunk[start..i];
                if !line.is_empty() {
                    if let Some(parsed) = self.try_parse_line(line, *line_number, source_id) {
                        lines.push(parsed);
                    }
                    *line_number += 1;
                }
                start = i + 1;
            }
        }

        lines
    }

    fn try_parse_line<'a>(&self, line: &'a [u8], line_number: u64, source_id: usize) -> Option<UnifiedLogLine<'a>> {
        let line_str = std::str::from_utf8(line).ok()?;

        // RFC 5424: <priority>version timestamp hostname app-name procid msgid [structured-data] message
        // RFC 3164: <priority>timestamp hostname message

        let (pri_str, rest) = if line_str.starts_with('<') {
            let end = line_str.find('>')?;
            let pri_str = &line_str[1..end];
            (pri_str, &line_str[end + 1..])
        } else {
            return None;
        };

        let pri = pri_str.parse::<u32>().ok()?;
        let severity = pri & 7;
        let level = match severity {
            0..=2 => Some(LogLevel::Error),
            3 => Some(LogLevel::Warn),
            4 => Some(LogLevel::Warn),
            5 => Some(LogLevel::Info),
            6 => Some(LogLevel::Info),
            7 => Some(LogLevel::Debug),
            _ => None,
        };

        // Simplified: treat rest as message
        Some(UnifiedLogLine {
            line_number,
            byte_offset: 0,
            raw: Some(line),
            timestamp: None,
            level,
            message: Cow::Owned(rest.trim_start().to_string()),
            fields: vec![],
            source_id,
        })
    }

    fn detect_confidence(&self, sample: &[u8]) -> f32 {
        let sample_str = std::str::from_utf8(sample).unwrap_or("");
        let lines: Vec<&str> = sample_str.lines().take(100).collect();
        if lines.is_empty() {
            return 0.0;
        }

        let mut syslog_count = 0;
        for line in &lines {
            if line.starts_with('<') && line.contains('>') {
                syslog_count += 1;
            }
        }

        (syslog_count as f32) / (lines.len() as f32)
    }

    fn box_clone(&self) -> Box<dyn LogParser> {
        Box::new(SyslogParser)
    }
}

/// Nginx log parser (combined, common, custom).
pub struct NginxParser;

impl LogParser for NginxParser {
    fn format(&self) -> LogFormat {
        LogFormat::Nginx
    }

    fn parse_chunk<'a>(&self, chunk: &'a [u8], line_number: &mut u64, source_id: usize) -> Vec<UnifiedLogLine<'a>> {
        let mut lines = Vec::new();
        let mut start = 0;

        for (i, &byte) in chunk.iter().enumerate() {
            if byte == b'\n' {
                let line = &chunk[start..i];
                if !line.is_empty() {
                    if let Some(parsed) = self.try_parse_line(line, *line_number, source_id) {
                        lines.push(parsed);
                    }
                    *line_number += 1;
                }
                start = i + 1;
            }
        }

        lines
    }

    fn try_parse_line<'a>(&self, line: &'a [u8], line_number: u64, source_id: usize) -> Option<UnifiedLogLine<'a>> {
        let line_str = std::str::from_utf8(line).ok()?;

        // Combined log format: IP - - [timestamp] "request" status size "referer" "ua"
        // This is a simplified parser - a full implementation would use regex
        let parts: Vec<&str> = line_str.split_whitespace().collect();
        if parts.len() < 7 {
            return None;
        }

        // Extract timestamp between [ and ]
        let timestamp = line_str.find('[').and_then(|start| {
            line_str[start + 1..].find(']').map(|end| {
                line_str[start + 1..start + 1 + end].to_string()
            })
        });

        // Extract status code to determine level
        let status = parts[parts.len() - 3].parse::<u16>().ok();
        let level = status.map(|s| match s {
            500..=599 => LogLevel::Error,
            400..=499 => LogLevel::Warn,
            300..=399 => LogLevel::Info,
            _ => LogLevel::Info,
        });

        let mut fields = Vec::new();
        fields.push(ParsedField {
            key: Cow::Borrowed("remote_addr"),
            value: Cow::Borrowed(parts[0]),
            field_type: crate::models::log_line::FieldType::String,
        });
        if let Some(status) = status {
            fields.push(ParsedField {
                key: Cow::Borrowed("status"),
                value: Cow::Owned(status.to_string()),
                field_type: crate::models::log_line::FieldType::Number,
            });
        }

        Some(UnifiedLogLine {
            line_number,
            byte_offset: 0,
            raw: Some(line),
            timestamp,
            level,
            message: Cow::Owned(line_str.to_string()),
            fields,
            source_id,
        })
    }

    fn detect_confidence(&self, sample: &[u8]) -> f32 {
        let sample_str = std::str::from_utf8(sample).unwrap_or("");
        let lines: Vec<&str> = sample_str.lines().take(100).collect();
        if lines.is_empty() {
            return 0.0;
        }

        let mut nginx_count = 0;
        for line in &lines {
            // Nginx combined format typically starts with IP and has quoted request
            if line.split_whitespace().count() >= 7
                && line.contains('[')
                && line.contains(']')
                && line.contains('"')
            {
                nginx_count += 1;
            }
        }

        (nginx_count as f32) / (lines.len() as f32)
    }

    fn box_clone(&self) -> Box<dyn LogParser> {
        Box::new(NginxParser)
    }
}

/// Plain text parser (fallback).
pub struct PlainTextParser;

impl LogParser for PlainTextParser {
    fn format(&self) -> LogFormat {
        LogFormat::Plain
    }

    fn parse_chunk<'a>(&self, chunk: &'a [u8], line_number: &mut u64, source_id: usize) -> Vec<UnifiedLogLine<'a>> {
        let mut lines = Vec::new();
        let mut start = 0;

        for (i, &byte) in chunk.iter().enumerate() {
            if byte == b'\n' {
                let line = &chunk[start..i];
                if !line.is_empty() {
                    if let Some(parsed) = self.try_parse_line(line, *line_number, source_id) {
                        lines.push(parsed);
                    }
                    *line_number += 1;
                }
                start = i + 1;
            }
        }

        lines
    }

    fn try_parse_line<'a>(&self, line: &'a [u8], line_number: u64, source_id: usize) -> Option<UnifiedLogLine<'a>> {
        let line_str = std::str::from_utf8(line).ok()?;

        Some(UnifiedLogLine {
            line_number,
            byte_offset: 0,
            raw: Some(line),
            timestamp: None,
            level: None,
            message: Cow::Owned(line_str.to_string()),
            fields: vec![],
            source_id,
        })
    }

    fn detect_confidence(&self, sample: &[u8]) -> f32 {
        // Always returns low confidence as fallback
        0.1
    }

    fn box_clone(&self) -> Box<dyn LogParser> {
        Box::new(PlainTextParser)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_parser() {
        let parser = JsonParser;
        let mut line_num = 1;
        let chunk = br#"{"level":"info","message":"test","field":123}"#;
        let lines = parser.parse_chunk(chunk, &mut line_num, 0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].level, Some(LogLevel::Info));
        assert_eq!(lines[0].message, "test");
    }

    #[test]
    fn test_logfmt_parser() {
        let parser = LogfmtParser;
        let mut line_num = 1;
        let chunk = b"level=info msg=test field=123\n";
        let lines = parser.parse_chunk(chunk, &mut line_num, 0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0].level, Some(LogLevel::Info));
        assert_eq!(lines[0].message, "test");
    }
}