//! Export command handlers.

use crate::models::filter::FilterExpr;
use crate::pipeline::filter::filter_lines;
use crate::commands::pipeline_state;

/// Export filtered lines as CSV.
pub async fn to_csv(handle_id: usize, expr: Option<FilterExpr>) -> Result<String, String> {
    pipeline_state::with_pipeline(|pipeline| {
        // Get all lines (up to a reasonable limit for export)
        let lines = pipeline.get_lines(handle_id, 0, 100000);
        let filtered = filter_lines(lines, expr.as_ref());

        // Generate CSV
        let mut csv = String::new();
        csv.push_str("line_number,timestamp,level,message,fields\n");

        for line in filtered {
            let fields_json = serde_json::to_string(&line.fields).unwrap_or_default();
            csv.push_str(&format!(
                "{},{},{},{},{}\n",
                line.line_number,
                line.timestamp.as_deref().unwrap_or(""),
                line.level.map(|l| l.as_str()).unwrap_or(""),
                escape_csv(&line.message),
                escape_csv(&fields_json),
            ));
        }

        Ok(csv)
    })
}

/// Export filtered lines as JSON (ndjson).
pub async fn to_json(handle_id: usize, expr: Option<FilterExpr>) -> Result<String, String> {
    pipeline_state::with_pipeline(|pipeline| {
        let lines = pipeline.get_lines(handle_id, 0, 100000);
        let filtered = filter_lines(lines, expr.as_ref());

        let mut json = String::new();
        for line in filtered {
            json.push_str(&serde_json::to_string(&line).unwrap_or_default());
            json.push('\n');
        }

        Ok(json)
    })
}

/// Export filtered lines as plain text.
pub async fn to_text(handle_id: usize, expr: Option<FilterExpr>) -> Result<String, String> {
    pipeline_state::with_pipeline(|pipeline| {
        let lines = pipeline.get_lines(handle_id, 0, 100000);
        let filtered = filter_lines(lines, expr.as_ref());

        let mut text = String::new();
        for line in filtered {
            let timestamp = line.timestamp.as_deref().unwrap_or("");
            let level = line.level.map(|l| l.as_str()).unwrap_or("");
            text.push_str(&format!("{} {} {}: {}\n", timestamp, level, line.line_number, line.message));
        }

        Ok(text)
    })
}

/// Escape a string for CSV.
fn escape_csv(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        let escaped = s.replace('"', "\"\"");
        format!("\"{}\"", escaped)
    } else {
        s.to_string()
    }
}