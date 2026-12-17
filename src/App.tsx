import { useState, useEffect, useMemo, useRef } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { SearchBar } from "./components/SearchBar";
import { FilterBuilder } from "./components/FilterBuilder";
import { CommandPalette } from "./components/CommandPalette";
import { LogView } from "./components/LogView";
import { useSearch } from "./hooks/useSearch";
import { useVimNavigation, createDefaultVimCommands } from "./hooks/useVimNavigation";
import type {
  LogLine,
  FilterPreset,
  FilterGroup,
  FilterExpr,
  FilterValue,
  LogLinesEvent,
  TailEvent,
} from "./types/ipc";

// ============================================
// Types
// ============================================

interface Source {
  id: number;
  path: string;
  name: string;
  lineCount: number;
  isTailing: boolean;
}

// ============================================
// Main App Component
// ============================================

function App() {
  const [sources, setSources] = useState<Source[]>([]);
  const [activeSourceId, setActiveSourceId] = useState<number | null>(null);
  const [logLines, setLogLines] = useState<LogLine[]>([]);
  const [isLoading, setIsLoading] = useState(false);
  const [theme, setTheme] = useState<"dark" | "light" | "high-contrast">("dark");
  const [density, setDensity] = useState<"comfortable" | "compact" | "dense">("comfortable");
  const [showSearch, setShowSearch] = useState(false);
  const [showFilterBuilder, setShowFilterBuilder] = useState(false);
  const [showCommandPalette, setShowCommandPalette] = useState(false);
  const [filter, setFilter] = useState<FilterGroup | null>(null);
  const [filterPresets, setFilterPresets] = useState<FilterPreset[]>([]);
  const [availableFields, setAvailableFields] = useState<string[]>([]);
  const [selectedLine, setSelectedLine] = useState<number | null>(null);
  const scrollToLineRef = useRef<((lineNumber: number) => void) | null>(null);

  // Search hook
  const search = useSearch({
    sourceId: activeSourceId,
    debounceMs: 150,
  });

  // Vim navigation hook
  const vim = useVimNavigation({
    enabled: true,
    onLineChange: (line) => {
      const targetLine = logLines.find(l => l.lineNumber === line);
      if (targetLine) {
        setSelectedLine(targetLine.lineNumber);
        scrollToLineRef.current?.(targetLine.lineNumber);
      }
    },
    onSearch: (query, _forward) => {
      search.setQuery(query);
    },
    onCommand: (cmd) => {
      // Handle vim commands
      console.log("Vim command:", cmd);
    },
    onMarkSet: (_mark, line) => {
      console.log(`Set mark ${_mark} at line ${line}`);
    },
    onMarkJump: (_mark) => {
      // Return line number for mark
      return null;
    },
    totalLines: logLines.length,
    currentLine: selectedLine || (logLines[0]?.lineNumber || 1),
    viewportHeight: 50,
  });

  // Initialize theme from localStorage
  useEffect(() => {
    const savedTheme = localStorage.getItem("theme") as "dark" | "light" | "high-contrast" | null;
    const savedDensity = localStorage.getItem("density") as "comfortable" | "compact" | "dense" | null;
    if (savedTheme) setTheme(savedTheme);
    if (savedDensity) setDensity(savedDensity);
    document.documentElement.setAttribute("data-theme", savedTheme || "dark");
  }, []);

  // Persist theme and density
  useEffect(() => {
    localStorage.setItem("theme", theme);
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    localStorage.setItem("density", density);
  }, [density]);

  // Load sources on startup
  useEffect(() => {
    loadSources();
  }, []);

  // Load filter presets
  useEffect(() => {
    loadFilterPresets();
  }, []);

  // Set up Tauri event listeners
  useEffect(() => {
    const unlistenLogLines = listen<LogLinesEvent>("log-lines", (event) => {
      if (event.payload.sourceId === activeSourceId) {
        setLogLines((prev) => {
          // Append new lines, keep max 10000 for performance
          const combined = [...prev, ...event.payload.lines];
          return combined.slice(-10000);
        });
      }
    });

    const unlistenTail = listen<TailEvent>("log-tail", (event) => {
      if (event.payload.sourceId === activeSourceId) {
        setLogLines((prev) => {
          const combined = [...prev, event.payload.line];
          return combined.slice(-10000);
        });
      }
    });

    return () => {
      unlistenLogLines.then((fn) => fn());
      unlistenTail.then((fn) => fn());
    };
  }, [activeSourceId]);

  const activeSource = sources.find((s) => s.id === activeSourceId);

  // Command palette commands
  const paletteCommands = useMemo(
    () =>
      createDefaultVimCommands({
        gotoLine: (line) => {
          // Navigate to line in virtual list
          console.log("Go to line:", line);
        },
        setFilter: (filterStr) => {
          // Parse and apply filter
          console.log("Set filter:", filterStr);
        },
        setTheme: (themeName) => {
          setTheme(themeName as "dark" | "light" | "high-contrast");
        },
        exportData: (format) => {
          exportLogs(format);
        },
        toggleTailing: () => {
          toggleTailing();
        },
      }),
    []
  );

  // ============================================
  // Event Handlers
  // ============================================

  const loadSources = async () => {
    try {
      const loadedSources = await invoke<Source[]>("list_sources");
      setSources(loadedSources);
      if (loadedSources.length > 0 && activeSourceId === null) {
        setActiveSourceId(loadedSources[0].id);
      }
    } catch (err) {
      console.error("Failed to load sources:", err);
    }
  };

  const loadFilterPresets = async () => {
    try {
      const presets = await invoke<FilterPreset[]>("filter_list_presets");
      setFilterPresets(presets);
    } catch (err) {
      console.error("Failed to load filter presets:", err);
    }
  };

  const handleOpenFile = async () => {
    try {
      await invoke<{ id: number; path: string; name: string; totalLines: number; format: string }>("file_open", {
        path: "", // This would come from a file dialog
      });
      // Refresh sources
      loadSources();
    } catch (err) {
      console.error("Failed to open file:", err);
    }
  };

  const handleSourceChange = async (sourceId: number) => {
    setActiveSourceId(sourceId);
    setLogLines([]);
    setIsLoading(true);

    try {
      const result = await invoke<{ lines: LogLine[] }>("file_read_range", {
        handleId: sourceId,
        start: 0,
        end: 1000,
      });
      setLogLines(result.lines);
      // Extract available fields
      const fields = new Set<string>();
      result.lines.forEach((line) => {
        line.fields.forEach((f) => fields.add(f.key));
      });
      setAvailableFields(Array.from(fields));
    } catch (err) {
      console.error("Failed to load log lines:", err);
    } finally {
      setIsLoading(false);
    }
  };

  const handleSaveFilterPreset = async (name: string, filterGroup: FilterGroup) => {
    // Convert FilterGroup to FilterExpr
    const expr = filterGroupToExpr(filterGroup);
    const preset: FilterPreset = {
      id: Math.random().toString(36).slice(2),
      name,
      description: null,
      expr,
      createdAt: new Date().toISOString(),
      updatedAt: new Date().toISOString(),
    };
    await invoke("filter_save_preset", { preset });
    loadFilterPresets();
  };

  const handleLoadFilterPreset = (preset: FilterPreset) => {
    const group = exprToFilterGroup(preset.expr);
    setFilter(group);
  };

  const handleFilterChange = (newFilter: FilterGroup) => {
    setFilter(newFilter);
    // Apply filter to source
    if (activeSourceId !== null) {
      const expr = filterGroupToExpr(newFilter);
      invoke("filter_apply", { handleId: activeSourceId, expr });
    }
  };

  const exportLogs = async (format: "csv" | "json" | "text") => {
    if (activeSourceId === null) return;
    try {
      await invoke("export_logs", {
        handleId: activeSourceId,
        format,
        filter: filter ? filterGroupToExpr(filter) : null,
      });
    } catch (err) {
      console.error("Export failed:", err);
    }
  };

  const toggleTailing = async () => {
    if (activeSourceId === null) return;
    const source = sources.find((s) => s.id === activeSourceId);
    if (!source) return;
    try {
      await invoke("file_tail", { handleId: activeSourceId, enable: !source.isTailing });
      loadSources();
    } catch (err) {
      console.error("Toggle tail failed:", err);
    }
  };

  // ============================================
  // Render
  // ============================================

  return (
    <div className={`h-full w-full flex flex-col font-ui bg-[var(--color-bg)] text-[var(--color-fg)] log-line-${density}`}>
      {/* Top Bar */}
      <header className="flex items-center gap-3 px-4 py-2 border-b border-[var(--color-border)] bg-[var(--color-bg-elevated)] shrink-0">
        <div className="flex items-center gap-2">
          <svg className="w-5 h-5 text-[var(--color-accent)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 17v-2m3 2v-4m3 4v-6m2 10H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
          </svg>
          <span className="font-semibold text-lg">Log Viewer</span>
        </div>

        {/* Source Tabs */}
        <div className="flex-1 flex items-center gap-1 overflow-x-auto px-2" role="tablist">
          {sources.map((source) => (
            <button
              key={source.id}
              role="tab"
              aria-selected={activeSourceId === source.id}
              onClick={() => handleSourceChange(source.id)}
              className={`flex items-center gap-2 px-3 py-1.5 rounded-[var(--radius-sm)] text-sm font-mono transition-colors ${
                activeSourceId === source.id
                  ? "bg-[var(--color-bg-hover)] text-[var(--color-fg)] border border-[var(--color-border)]"
                  : "text-[var(--color-fg-muted)] hover:text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)]"
              }`}
            >
              <span className="truncate max-w-[150px]">{source.name}</span>
              <span className="flex items-center gap-1 text-[10px] text-[var(--color-fg-subtle)]">
                {source.lineCount.toLocaleString()} lines
                {source.isTailing && (
                  <span className="w-1.5 h-1.5 rounded-full bg-[var(--color-level-info)] live-indicator" aria-label="Live tailing" />
                )}
              </span>
            </button>
          ))}
          {sources.length === 0 && (
            <button
              onClick={handleOpenFile}
              className="flex items-center gap-2 px-3 py-1.5 rounded-[var(--radius-sm)] text-sm text-[var(--color-fg-muted)] hover:text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)]"
            >
              <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M12 4v16m8-8H4" />
              </svg>
              <span>Open Log File</span>
            </button>
          )}
        </div>

        {/* Search Toggle */}
        <button
          onClick={() => setShowSearch(!showSearch)}
          className={`p-2 rounded-[var(--radius-sm)] transition-colors ${
            showSearch
              ? "bg-[var(--color-bg-hover)] text-[var(--color-accent)]"
              : "text-[var(--color-fg-muted)] hover:text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)]"
          }`}
          aria-label="Toggle search"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
        </button>

        {/* Filter Builder Toggle */}
        <button
          onClick={() => setShowFilterBuilder(!showFilterBuilder)}
          className={`p-2 rounded-[var(--radius-sm)] transition-colors ${
            showFilterBuilder
              ? "bg-[var(--color-bg-hover)] text-[var(--color-accent)]"
              : "text-[var(--color-fg-muted)] hover:text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)]"
          }`}
          aria-label="Toggle filter builder"
        >
          <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M3 4a1 1 0 011-1h16a1 1 0 011 1v2.586a1 1 0 01-.293.707l-6.414 6.414a1 1 0 00-.293.707V17l-4 4v-6.586a1 1 0 00-.293-.707L3.293 7.293A1 1 0 013 6.586V4z" />
          </svg>
        </button>

        {/* Command Palette Toggle */}
        <button
          onClick={() => setShowCommandPalette(true)}
          className={`p-2 rounded-[var(--radius-sm)] transition-colors text-[var(--color-fg-muted)] hover:text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)]`}
          aria-label="Command palette"
        >
          <kbd className="px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] font-sans">⌘K</kbd>
        </button>

        {/* Theme & Density Controls */}
        <div className="flex items-center gap-1">
          <select
            value={theme}
            onChange={(e) => setTheme(e.target.value as "dark" | "light" | "high-contrast")}
            className="px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none"
            aria-label="Theme"
          >
            <option value="dark">Dark</option>
            <option value="light">Light</option>
            <option value="high-contrast">High Contrast</option>
          </select>

          <select
            value={density}
            onChange={(e) => setDensity(e.target.value as "comfortable" | "compact" | "dense")}
            className="px-2 py-1 text-sm bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg)] focus:border-[var(--color-border-focus)] focus:outline-none"
            aria-label="Density"
          >
            <option value="comfortable">Comfortable</option>
            <option value="compact">Compact</option>
            <option value="dense">Dense</option>
          </select>
        </div>
      </header>

      {/* Search Bar */}
      {showSearch && (
        <div className="px-4 py-2 border-b border-[var(--color-border)] bg-[var(--color-bg-elevated)] shrink-0">
          <SearchBar
            sourceId={activeSourceId}
            onResultSelect={(lineNumber) => {
              // Scroll to line in virtual list
              console.log("Go to line:", lineNumber);
            }}
            onSearchChange={(_query) => {
              // Search query changed
            }}
          />
        </div>
      )}

      {/* Filter Builder */}
      {showFilterBuilder && (
        <div className="px-4 py-2 border-b border-[var(--color-border)] bg-[var(--color-bg-elevated)] shrink-0">
          <FilterBuilder
            sourceId={activeSourceId}
            availableFields={availableFields}
            onFilterChange={handleFilterChange}
            initialFilter={filter || undefined}
            onSavePreset={handleSaveFilterPreset}
            onLoadPreset={handleLoadFilterPreset}
            presets={filterPresets}
          />
        </div>
      )}

      {/* Log View Area */}
      <main className="flex-1 overflow-hidden relative">
        {activeSource ? (
          <div className="h-full w-full">
            <LogView
              lines={logLines}
              searchQuery={search.query}
              density={density}
              isLoading={isLoading}
              onLineClick={(lineNumber) => setSelectedLine(lineNumber)}
              onLineDoubleClick={(lineNumber) => setSelectedLine(lineNumber)}
              selectedLine={selectedLine ?? undefined}
              onScrollToLine={(fn) => { scrollToLineRef.current = fn; }}
            />
          </div>
        ) : (
          <div className="h-full w-full flex flex-col items-center justify-center gap-4 text-[var(--color-fg-muted)]">
            <svg className="w-16 h-16 opacity-30" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M9 17v-2m3 2v-4m3 4v-6m2 10H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
            </svg>
            <p className="text-lg">No log file open</p>
            <button
              onClick={handleOpenFile}
              className="px-4 py-2 bg-[var(--color-accent)] text-black font-medium rounded-[var(--radius-sm)] hover:opacity-90 transition-opacity"
            >
              Open Log File
            </button>
          </div>
        )}
      </main>

      {/* Status Bar */}
      <footer className="flex items-center gap-4 px-4 py-2 border-t border-[var(--color-border)] bg-[var(--color-bg-elevated)] shrink-0 text-xs text-[var(--color-fg-muted)] font-mono">
        <span>{logLines.length.toLocaleString()} lines</span>
        {search.query && <span>| search: {search.query}</span>}
        {filter && <span>| filter: {filterGroupToString(filter)}</span>}
        {vim.mode !== "normal" && <span>| {vim.mode.toUpperCase()}</span>}
        <span className="flex-1 text-right">
          {activeSource ? `${activeSource.name} • ${activeSource.lineCount.toLocaleString()} total` : "No source"}
        </span>
      </footer>

      {/* Command Palette */}
      <CommandPalette
        isOpen={showCommandPalette}
        onClose={() => setShowCommandPalette(false)}
        commands={paletteCommands}
        placeholder="Type a command or search..."
      />
    </div>
  );
}

// ============================================
// Filter Helper Functions
// ============================================

function filterGroupToExpr(group: FilterGroup): FilterExpr {
  const conditions: FilterExpr[] = group.conditions.map((cond) => ({
    type: "compare",
    field: cond.field,
    op: cond.operator,
    value: cond.value2 !== undefined ? [cond.value, cond.value2] : cond.value,
  }));

  const groups: FilterExpr[] = group.groups.map((g) => filterGroupToExpr(g));

  const allExprs = [...conditions, ...groups];

  if (allExprs.length === 0) return { type: "true" };
  if (allExprs.length === 1) return allExprs[0];

  return group.logic === "and" ? { type: "and", expressions: allExprs } : { type: "or", expressions: allExprs };
}

function exprToFilterGroup(expr: FilterExpr): FilterGroup {
  if (expr.type === "true") return { id: Math.random().toString(36).slice(2), logic: "and", conditions: [], groups: [] };
  if (expr.type === "false") return { id: Math.random().toString(36).slice(2), logic: "and", conditions: [], groups: [] };

  const group: FilterGroup = {
    id: Math.random().toString(36).slice(2),
    logic: "and",
    conditions: [],
    groups: [],
  };

  function processExpr(e: FilterExpr, parent: FilterGroup) {
    if (e.type === "compare") {
      const val = e.value;
      const toString = (v: FilterValue): string => v === null ? "" : String(v);
      parent.conditions.push({
        id: Math.random().toString(36).slice(2),
        field: e.field as any,
        operator: e.op as any,
        value: Array.isArray(val) ? toString(val[0]) : toString(val),
        value2: Array.isArray(val) ? toString(val[1]) : undefined,
      });
    } else if (e.type === "and" || e.type === "or") {
      const subGroup: FilterGroup = {
        id: Math.random().toString(36).slice(2),
        logic: e.type === "and" ? "and" : "or",
        conditions: [],
        groups: [],
      };
      parent.groups.push(subGroup);
      e.expressions.forEach((subExpr) => processExpr(subExpr, subGroup));
    } else if (e.type === "not") {
      processExpr(e.expression, parent);
    }
  }

  processExpr(expr, group);
  return group;
}

function filterGroupToString(group: FilterGroup): string {
  const parts: string[] = [];

  for (const cond of group.conditions) {
    const opLabels: Record<string, string> = {
      eq: "=",
      ne: "!=",
      contains: "contains",
      starts_with: "starts with",
      ends_with: "ends with",
      regex: "matches",
      gt: ">",
      lt: "<",
      gte: ">=",
      lte: "<=",
      between: "between",
      exists: "exists",
      not_exists: "not exists",
    };
    const op = opLabels[cond.operator] || cond.operator;
    if (cond.operator === "between") {
      parts.push(`${cond.field} ${op} ${cond.value} and ${cond.value2}`);
    } else if (cond.operator === "exists" || cond.operator === "not_exists") {
      parts.push(`${cond.field} ${op}`);
    } else {
      parts.push(`${cond.field} ${op} "${cond.value}"`);
    }
  }

  for (const subGroup of group.groups) {
    parts.push(`(${filterGroupToString(subGroup)})`);
  }

  return parts.join(` ${group.logic.toUpperCase()} `);
}

export default App;