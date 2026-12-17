//! Filter evaluation logic for log lines.

use crate::models::filter::{CompareOp, FilterExpr, FilterValue};
use crate::models::log_line::LogLine;

/// Evaluate a filter expression against a log line.
pub fn evaluate_filter(line: &LogLine, expr: &FilterExpr) -> bool {
    match expr {
        FilterExpr::Compare { field, op, value } => evaluate_compare(line, field, *op, value),
        FilterExpr::And(exprs) => exprs.iter().all(|e| evaluate_filter(line, e)),
        FilterExpr::Or(exprs) => exprs.iter().any(|e| evaluate_filter(line, e)),
        FilterExpr::Not(expr) => !evaluate_filter(line, expr),
        FilterExpr::True => true,
        FilterExpr::False => false,
    }
}

/// Evaluate a single comparison against a log line.
fn evaluate_compare(line: &LogLine, field: &str, op: CompareOp, value: &FilterValue) -> bool {
    let field_value = get_field_value(line, field);
    match (field_value, value) {
        (Some(ref fv), FilterValue::String(sv)) => compare_strings(fv, sv, op),
        (Some(ref fv), FilterValue::Number(nv)) => compare_numbers(fv, *nv, op),
        (Some(ref fv), FilterValue::Boolean(bv)) => compare_booleans(fv, *bv, op),
        (None, FilterValue::Null) => matches!(op, CompareOp::Eq | CompareOp::Exists),
        (Some(_), FilterValue::Null) => matches!(op, CompareOp::Ne | CompareOp::NotExists),
        (None, _) => matches!(op, CompareOp::NotExists),
        (_, FilterValue::Array(_)) => false, // Array comparisons not implemented for single values
    }
}

/// Get the string value of a field from a log line.
fn get_field_value(line: &LogLine, field: &str) -> Option<String> {
    match field {
        "message" => Some(line.message.clone()),
        "level" => line.level.as_ref().map(|l| l.as_str().to_string()),
        "timestamp" => line.timestamp.clone(),
        "line_number" => Some(line.line_number.to_string()),
        "byte_offset" => Some(line.byte_offset.to_string()),
        "source_id" => Some(line.source_id.to_string()),
        _ => {
            // Check custom fields
            line.fields.iter()
                .find(|f| f.key == field)
                .map(|f| f.value.clone())
        }
    }
}

/// Compare string values.
fn compare_strings(field_value: &str, search_value: &str, op: CompareOp) -> bool {
    match op {
        CompareOp::Eq => field_value == search_value,
        CompareOp::Ne => field_value != search_value,
        CompareOp::Contains => field_value.contains(search_value),
        CompareOp::StartsWith => field_value.starts_with(search_value),
        CompareOp::EndsWith => field_value.ends_with(search_value),
        CompareOp::Regex => regex::Regex::new(search_value).map(|re| re.is_match(field_value)).unwrap_or(false),
        CompareOp::Gt => field_value > search_value,
        CompareOp::Lt => field_value < search_value,
        CompareOp::Gte => field_value >= search_value,
        CompareOp::Lte => field_value <= search_value,
        CompareOp::Between => false, // Requires two values
        CompareOp::Exists => !field_value.is_empty(),
        CompareOp::NotExists => field_value.is_empty(),
    }
}

/// Compare numeric values.
fn compare_numbers(field_value: &str, search_value: f64, op: CompareOp) -> bool {
    field_value.parse::<f64>().map(|fv| match op {
        CompareOp::Eq => (fv - search_value).abs() < f64::EPSILON,
        CompareOp::Ne => (fv - search_value).abs() >= f64::EPSILON,
        CompareOp::Gt => fv > search_value,
        CompareOp::Lt => fv < search_value,
        CompareOp::Gte => fv >= search_value,
        CompareOp::Lte => fv <= search_value,
        CompareOp::Between => false, // Requires two values
        CompareOp::Exists => true,
        CompareOp::NotExists => false,
        _ => false,
    }).unwrap_or(false)
}

/// Compare boolean values.
fn compare_booleans(field_value: &str, search_value: bool, op: CompareOp) -> bool {
    let field_bool = match field_value.to_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => true,
        "false" | "0" | "no" | "off" => false,
        _ => return false,
    };
    match op {
        CompareOp::Eq => field_bool == search_value,
        CompareOp::Ne => field_bool != search_value,
        _ => false,
    }
}

/// Filter a vector of log lines.
pub fn filter_lines(lines: Vec<LogLine>, expr: Option<&FilterExpr>) -> Vec<LogLine> {
    match expr {
        Some(expr) => lines.into_iter().filter(|line| evaluate_filter(line, expr)).collect(),
        None => lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::filter::{CompareOp, FilterExpr, FilterValue};
    use crate::models::log_line::{LogLevel, LogLine, ParsedField};

    fn sample_line() -> LogLine {
        use crate::models::log_line::{OwnedParsedField, FieldType};
        LogLine {
            line_number: 1,
            timestamp: Some("2024-01-15T10:30:00Z".to_string()),
            level: Some(LogLevel::Error),
            message: "Connection failed to database".to_string(),
            fields: vec![
                OwnedParsedField { key: "host".to_string(), value: "db-01".to_string(), field_type: FieldType::String },
                OwnedParsedField { key: "port".to_string(), value: "5432".to_string(), field_type: FieldType::Number },
            ],
            source_id: 0,
            byte_offset: 0,
        }
    }

    #[test]
    fn test_compare_message_contains() {
        let line = sample_line();
        let expr = FilterExpr::Compare {
            field: "message".to_string(),
            op: CompareOp::Contains,
            value: FilterValue::String("failed".to_string()),
        };
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_compare_message_not_contains() {
        let line = sample_line();
        let expr = FilterExpr::Compare {
            field: "message".to_string(),
            op: CompareOp::Contains,
            value: FilterValue::String("success".to_string()),
        };
        assert!(!evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_compare_level_eq() {
        let line = sample_line();
        let expr = FilterExpr::Compare {
            field: "level".to_string(),
            op: CompareOp::Eq,
            value: FilterValue::String("error".to_string()),
        };
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_and_expression() {
        let line = sample_line();
        let expr = FilterExpr::And(vec![
            FilterExpr::Compare {
                field: "level".to_string(),
                op: CompareOp::Eq,
                value: FilterValue::String("error".to_string()),
            },
            FilterExpr::Compare {
                field: "message".to_string(),
                op: CompareOp::Contains,
                value: FilterValue::String("database".to_string()),
            },
        ]);
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_or_expression() {
        let line = sample_line();
        let expr = FilterExpr::Or(vec![
            FilterExpr::Compare {
                field: "level".to_string(),
                op: CompareOp::Eq,
                value: FilterValue::String("warn".to_string()),
            },
            FilterExpr::Compare {
                field: "message".to_string(),
                op: CompareOp::Contains,
                value: FilterValue::String("database".to_string()),
            },
        ]);
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_not_expression() {
        let line = sample_line();
        let expr = FilterExpr::Not(Box::new(FilterExpr::Compare {
            field: "level".to_string(),
            op: CompareOp::Eq,
            value: FilterValue::String("warn".to_string()),
        }));
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_custom_field() {
        let line = sample_line();
        let expr = FilterExpr::Compare {
            field: "host".to_string(),
            op: CompareOp::Eq,
            value: FilterValue::String("db-01".to_string()),
        };
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_regex() {
        let line = sample_line();
        let expr = FilterExpr::Compare {
            field: "message".to_string(),
            op: CompareOp::Regex,
            value: FilterValue::String(r"failed to \w+".to_string()),
        };
        assert!(evaluate_filter(&line, &expr));
    }

    #[test]
    fn test_true_false() {
        let line = sample_line();
        assert!(evaluate_filter(&line, &FilterExpr::True));
        assert!(!evaluate_filter(&line, &FilterExpr::False));
    }
}