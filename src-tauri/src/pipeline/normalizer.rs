//! Line normalizer to unify parsed lines from different formats.

use crate::models::log_line::{LogLevel, ParsedField, UnifiedLogLine};
use std::borrow::Cow;

/// Normalizes parsed lines into a unified format.
pub struct LineNormalizer {
    /// Custom level mapping for non-standard level names
    level_aliases: std::collections::HashMap<String, LogLevel>,
}

impl LineNormalizer {
    pub fn new() -> Self {
        let mut aliases = std::collections::HashMap::new();
        // Common aliases
        aliases.insert("fatal".to_string(), LogLevel::Critical);
        aliases.insert("crit".to_string(), LogLevel::Critical);
        aliases.insert("critical".to_string(), LogLevel::Critical);
        aliases.insert("warning".to_string(), LogLevel::Warn);
        aliases.insert("warn".to_string(), LogLevel::Warn);
        aliases.insert("err".to_string(), LogLevel::Error);
        aliases.insert("info".to_string(), LogLevel::Info);
        aliases.insert("debug".to_string(), LogLevel::Debug);
        aliases.insert("trace".to_string(), LogLevel::Trace);
        aliases.insert("trc".to_string(), LogLevel::Trace);
        aliases.insert("dbg".to_string(), LogLevel::Debug);

        Self { level_aliases: aliases }
    }

    /// Add a custom level alias.
    pub fn add_alias(&mut self, alias: String, level: LogLevel) {
        self.level_aliases.insert(alias.to_lowercase(), level);
    }

    /// Normalize a parsed line.
    pub fn normalize<'a>(&self, mut line: UnifiedLogLine<'a>) -> UnifiedLogLine<'a> {
        // Normalize level if present
        if let Some(ref mut level) = line.level {
            // Level is already normalized by parsers, but we can apply additional logic here
        }

        // Ensure message is not empty
        if line.message.is_empty() && !line.fields.is_empty() {
            // Try to construct message from fields
            line.message = Cow::Owned(
                line.fields
                    .iter()
                    .map(|f| format!("{}={}", f.key, f.value))
                    .collect::<Vec<_>>()
                    .join(" "),
            );
        }

        line
    }

    /// Normalize a batch of lines.
    pub fn normalize_batch<'a>(&self, lines: Vec<UnifiedLogLine<'a>>) -> Vec<UnifiedLogLine<'a>> {
        lines.into_iter().map(|l| self.normalize(l)).collect()
    }
}

impl Default for LineNormalizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::log_line::FieldType;

    #[test]
    fn test_normalize() {
        let normalizer = LineNormalizer::new();
        let line = UnifiedLogLine {
            line_number: 1,
            byte_offset: 0,
            raw: None,
            timestamp: Some("2024-01-01T00:00:00Z".to_string()),
            level: Some(LogLevel::Info),
            message: Cow::Borrowed("test message"),
            fields: vec![ParsedField {
                key: Cow::Borrowed("key"),
                value: Cow::Borrowed("value"),
                field_type: FieldType::String,
            }],
            source_id: 0,
        };

        let normalized = normalizer.normalize(line);
        assert_eq!(normalized.message, "test message");
        assert_eq!(normalized.level, Some(LogLevel::Info));
    }
}