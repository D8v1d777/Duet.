import { memo, useMemo } from "react";
import type { LogLine, ParsedField } from "../types/ipc";

interface LogLineProps {
  line: LogLine;
  searchQuery: string;
  isSelected?: boolean;
  onClick?: (lineNumber: number) => void;
  onDoubleClick?: (lineNumber: number) => void;
}

const levelColorMap: Record<string, string> = {
  trace: "var(--color-level-trace)",
  debug: "var(--color-level-debug)",
  info: "var(--color-level-info)",
  warn: "var(--color-level-warn)",
  error: "var(--color-level-error)",
  critical: "var(--color-level-critical)",
};

const fieldTypeColors: Record<string, string> = {
  string: "var(--color-field-string)",
  number: "var(--color-field-number)",
  boolean: "var(--color-field-boolean)",
  null: "var(--color-field-null)",
};

const LogLineComponent = memo(function LogLineComponent({
  line,
  searchQuery,
  isSelected = false,
  onClick,
  onDoubleClick,
}: LogLineProps) {
  const levelClass = line.level ? `level-${line.level.toLowerCase()}` : "level-unknown";

  const highlightedMessage = useMemo(() => {
    if (!searchQuery) return [{ text: line.message, highlight: false }];

    try {
      const regex = new RegExp(`(${searchQuery.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")})`, "gi");
      const parts = line.message.split(regex);
      return parts.map((part, _i) => ({
        text: part,
        highlight: regex.test(part) && part.length > 0,
      })).filter(p => p.text.length > 0 || p.highlight);
    } catch {
      return [{ text: line.message, highlight: false }];
    }
  }, [line.message, searchQuery]);

  const handleClick = () => onClick?.(line.lineNumber);
  const handleDoubleClick = () => onDoubleClick?.(line.lineNumber);

  return (
    <div
      className={`log-line flex items-start gap-3 py-1 px-2 rounded-[var(--radius-sm)] transition-colors ${
        isSelected ? "bg-[var(--color-selection)]" : "hover:bg-[var(--color-bg-hover)]"
      }`}
      style={{ minHeight: "20px", cursor: onClick ? "pointer" : "default" }}
      onClick={handleClick}
      onDoubleClick={handleDoubleClick}
      data-line-number={line.lineNumber}
      data-level={line.level?.toLowerCase() || "unknown"}
    >
      {/* Line number */}
      <span
        className="line-number text-[var(--color-fg-subtle)] w-10 text-right font-mono text-[11px] shrink-0 select-none"
        title={`Line ${line.lineNumber}`}
      >
        {line.lineNumber.toLocaleString()}
      </span>

      {/* Timestamp */}
      {line.timestamp && (
        <span
          className="timestamp shrink-0 px-2 text-[var(--color-fg-muted)] font-mono text-[11px] select-none"
          title="Click to copy timestamp"
        >
          {line.timestamp}
        </span>
      )}

      {/* Level badge */}
      {line.level && (
        <span
          className={`level-badge ${levelClass} shrink-0 px-2 py-0.5 rounded-[var(--radius-xs)] font-mono text-[10px] font-medium uppercase`}
          style={{
            backgroundColor: levelColorMap[line.level.toLowerCase()] || "var(--color-level-unknown)",
            color: "var(--color-fg)",
          }}
          title={`Log level: ${line.level}`}
        >
          {line.level.toUpperCase()}
        </span>
      )}

      {/* Message */}
      <span
        className="log-message flex-1 min-w-0 break-all whitespace-pre-wrap font-mono"
        style={{ fontSize: "var(--font-size-log)" }}
      >
        {highlightedMessage.map((part, i) =>
          part.highlight ? (
            <mark key={i} className="search-highlight" style={{ backgroundColor: "var(--color-search-highlight)" }}>
              {part.text}
            </mark>
          ) : (
            <span key={i}>{part.text}</span>
          )
        )}
      </span>

      {/* Fields */}
      {line.fields.length > 0 && (
        <div className="log-fields flex flex-wrap gap-1.5 ml-2 shrink-0" style={{ minWidth: "0" }}>
          {line.fields.map((field: ParsedField, i: number) => (
            <span
              key={i}
              className="field-chip inline-flex items-center gap-1 px-2 py-0.5 rounded-[var(--radius-xs)] text-[10px] font-mono border border-[var(--color-border)]"
              style={{ backgroundColor: "var(--color-bg-elevated)" }}
              title={`${field.key}: ${field.value} (${field.field_type})`}
            >
              <span className="field-key text-[var(--color-fg-muted)]">{field.key}</span>
              <span className="text-[var(--color-fg-subtle)]">=</span>
              <span
                className={`field-value ${field.field_type}`}
                style={{ color: fieldTypeColors[field.field_type] || "var(--color-fg)" }}
              >
                {field.value}
              </span>
            </span>
          ))}
        </div>
      )}
    </div>
  );
});

LogLineComponent.displayName = "LogLine";

export { LogLineComponent as LogLine };