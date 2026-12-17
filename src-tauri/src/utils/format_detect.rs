//! Format detection utilities.

use crate::models::log_line::LogFormat;

/// Detect log format from a sample of lines.
pub fn detect_format(sample: &str) -> LogFormat {
    let lines: Vec<&str> = sample.lines().take(100).collect();
    if lines.is_empty() {
        return LogFormat::Plain;
    }

    let mut json_score = 0;
    let mut logfmt_score = 0;
    let mut syslog_score = 0;
    let mut nginx_score = 0;

    for line in &lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        // JSON detection
        if line.starts_with('{') && line.ends_with('}') {
            if serde_json::from_str::<serde_json::Value>(line).is_ok() {
                json_score += 1;
            }
        }

        // logfmt detection (multiple key=value pairs)
        if line.matches('=').count() >= 2 && !line.starts_with('{') {
            logfmt_score += 1;
        }

        // Syslog detection (RFC 5424/3164)
        if line.starts_with('<') && line.contains('>') {
            syslog_score += 1;
        }

        // Nginx detection
        if line.split_whitespace().count() >= 7
            && line.contains('[')
            && line.contains(']')
            && line.contains('"')
        {
            nginx_score += 1;
        }
    }

    let total = lines.len() as f32;
    let _ = total; // suppress unused warning
    let max_score = json_score.max(logfmt_score).max(syslog_score).max(nginx_score);

    if max_score == 0 {
        LogFormat::Plain
    } else if max_score == json_score {
        LogFormat::Json
    } else if max_score == logfmt_score {
        LogFormat::Logfmt
    } else if max_score == syslog_score {
        LogFormat::Syslog
    } else {
        LogFormat::Nginx
    }
}

/// Calculate confidence scores for all formats.
pub fn format_confidence(sample: &str) -> [(LogFormat, f32); 5] {
    let lines: Vec<&str> = sample.lines().take(100).collect();
    if lines.is_empty() {
        return [
            (LogFormat::Plain, 1.0),
            (LogFormat::Json, 0.0),
            (LogFormat::Logfmt, 0.0),
            (LogFormat::Syslog, 0.0),
            (LogFormat::Nginx, 0.0),
        ];
    }

    let mut scores = [0u32; 5];

    for line in &lines {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        // JSON
        if line.starts_with('{') && line.ends_with('}') {
            if serde_json::from_str::<serde_json::Value>(line).is_ok() {
                scores[1] += 1;
            }
        }

        // logfmt
        if line.matches('=').count() >= 2 && !line.starts_with('{') {
            scores[2] += 1;
        }

        // Syslog
        if line.starts_with('<') && line.contains('>') {
            scores[3] += 1;
        }

        // Nginx
        if line.split_whitespace().count() >= 7
            && line.contains('[')
            && line.contains(']')
            && line.contains('"')
        {
            scores[4] += 1;
        }

        scores[0] += 1; // Plain always gets a point
    }

    let total = lines.len() as f32;
    [
        (LogFormat::Plain, scores[0] as f32 / total),
        (LogFormat::Json, scores[1] as f32 / total),
        (LogFormat::Logfmt, scores[2] as f32 / total),
        (LogFormat::Syslog, scores[3] as f32 / total),
        (LogFormat::Nginx, scores[4] as f32 / total),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_detection() {
        let sample = r#"{"level":"info","message":"test"}
{"level":"error","message":"failed"}"#;
        assert_eq!(detect_format(sample), LogFormat::Json);
    }

    #[test]
    fn test_logfmt_detection() {
        let sample = "level=info msg=test key=value\nlevel=error msg=failed";
        assert_eq!(detect_format(sample), LogFormat::Logfmt);
    }
}