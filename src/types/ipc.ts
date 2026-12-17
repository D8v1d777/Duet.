// IPC Types - Mirrors Rust types from src-tauri/src/models/
// Keep in sync with Rust definitions!

// ============================================
// Log Line Types
// ============================================

export type LogLevel = "error" | "warn" | "info" | "debug" | "trace" | "critical";

export interface ParsedField {
  key: string;
  value: string;
  field_type: "string" | "number" | "boolean" | "null";
}

export interface LogLine {
  lineNumber: number;
  byteOffset: number;
  timestamp: string | null;
  level: LogLevel | null;
  message: string;
  fields: ParsedField[];
  sourceId: number;
}

export interface LogSource {
  id: number;
  path: string;
  name: string;
  lineCount: number;
  isTailing: boolean;
}

export interface FileHandle {
  id: number;
  path: string;
  name: string;
  totalLines: number;
  format: string;
}

// ============================================
// Search Types
// ============================================

export interface SearchQuery {
  query: string;
  isRegex: boolean;
  isCaseSensitive: boolean;
  fields: string[] | null;
  levelFilter: LogLevel[] | null;
  timeRange: TimeRange | null;
  limit: number | null;
  offset: number | null;
}

export interface TimeRange {
  start: string; // ISO8601
  end: string;
}

export interface SearchResult {
  line: LogLine;
  matchSpans: MatchSpan[];
  score: number;
}

export interface MatchSpan {
  field: string; // "message", "field:key", "timestamp", "level"
  start: number;
  end: number;
}

export interface SearchSuggestion {
  text: string;
  type: "Field" | "Value" | "Level" | "Recent";
  count: number;
}

export interface SearchStats {
  totalHits: number;
  searchedLines: number;
  durationMs: number;
}

// ============================================
// Filter Types
// ============================================

export type FilterOperator =
  | "eq"
  | "ne"
  | "contains"
  | "starts_with"
  | "ends_with"
  | "regex"
  | "gt"
  | "lt"
  | "gte"
  | "lte"
  | "between"
  | "exists"
  | "not_exists";

export type FilterLogic = "and" | "or";

export type FilterField =
  | "level"
  | "timestamp"
  | "message"
  | `field:${string}`;

export type CompareOp = FilterOperator;

export type FilterValue =
  | string
  | number
  | boolean
  | null
  | FilterValue[];

export type FilterExpr =
  | { type: "compare"; field: string; op: CompareOp; value: FilterValue }
  | { type: "and"; expressions: FilterExpr[] }
  | { type: "or"; expressions: FilterExpr[] }
  | { type: "not"; expression: FilterExpr }
  | { type: "true" }
  | { type: "false" };

export interface FilterCondition {
  id: string;
  field: FilterField;
  operator: FilterOperator;
  value: string;
  value2?: string;
}

export interface FilterGroup {
  id: string;
  logic: FilterLogic;
  conditions: FilterCondition[];
  groups: FilterGroup[];
}

export interface FilterPreset {
  id: string;
  name: string;
  description: string | null;
  expr: FilterExpr;
  createdAt: string; // ISO8601
  updatedAt: string;
}

export interface FilterState {
  sourceId: number;
  expr: FilterExpr | null;
  presetName: string | null;
}

// ============================================
// Settings Types
// ============================================

export type Theme = "dark" | "light" | "high-contrast";
export type Density = "comfortable" | "compact" | "dense";

export interface Settings {
  theme: Theme;
  density: Density;
  fontSize: number;
  fontFamily: string;
  showLineNumbers: boolean;
  showTimestamps: boolean;
  relativeTimestamps: boolean;
  autoTail: boolean;
  maxLines: number;
  searchDebounceMs: number;
  highlightMatches: boolean;
}

// ============================================
// Export Types
// ============================================

export type ExportFormat = "csv" | "json" | "text";

export interface ExportOptions {
  format: ExportFormat;
  sourceId: number;
  filter: FilterExpr | null;
  searchQuery: string | null;
  range: { start: number; end: number } | null;
  includeFields: boolean;
}

// ============================================
// Event Types (Tauri Events)
// ============================================

export interface LogLinesEvent {
  sourceId: number;
  lines: LogLine[];
  startLine: number;
}

export interface TailEvent {
  sourceId: number;
  line: LogLine;
}

export interface FileRotatedEvent {
  sourceId: number;
  newPath: string;
}

export interface SearchProgressEvent {
  sourceId: number;
  progress: number; // 0-100
  totalLines: number;
}

export interface IndexProgressEvent {
  sourceId: number;
  indexedLines: number;
  totalLines: number;
}