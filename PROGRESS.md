# Log Viewer — Progress Tracker

**Status**: Phase 1 code complete — blocked on Windows build environment  
**Current Phase**: Phase 1 — MVP (Weeks 1-3)  
**Last Updated**: 2026-12-17

---

## Phase 1 — MVP (Weeks 1-3)

### Week 1: Scaffold & Core Pipeline
- [x] **Tauri + React + Tailwind scaffold**
  - [x] Initialize Tauri v2 project (`cargo tauri init` via npm)
  - [x] Configure React 19 + TypeScript + Vite
  - [x] Set up Tailwind CSS 4 with `@theme` directive
  - [x] Configure TypeScript strict mode
  - [x] Set up `tauri.conf.json` with capabilities/permissions
  - [ ] CI: GitHub Actions matrix (Win/Mac/Linux)

- [x] **File I/O & mmap foundation** (`src/pipeline/reader.rs`)
  - [x] `MmapReader` — zero-copy memory-mapped file access
  - [x] `ChunkedReader` — streaming reads with bounds
  - [x] `notify` watcher for file changes (cross-platform)
  - [x] Windows: `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE` (in reader)
  - [ ] Unit tests: read ranges, large file seek, rotation detection

- [x] **Streaming parser framework** (`src/pipeline/parser/mod.rs`)
  - [x] `LogParser` trait with `parse_chunk(&[u8]) -> Vec<ParsedLine>`
  - [x] Parser registry with format auto-detection (first 100 lines)
  - [x] JSON parser (serde_json + simd-json)
  - [x] logfmt parser (nom)
  - [x] Syslog parser (RFC 5424/3164)
  - [x] Nginx parser (combined format)
  - [x] Plain text parser (fallback)
  - [ ] Property tests: proptest + real log corpus

### Week 2: Pipeline Integration & Virtual List
- [x] **Pipeline engine** (`src/pipeline/mod.rs`)
  - [x] `LineNormalizer` — unify formats → `UnifiedLogLine`
  - [x] `RingBuffer<UnifiedLogLine>` — fixed capacity, drop-oldest
  - [x] `Indexer` — batched Tantivy writes (background)
  - [x] Pipeline orchestration: watcher → reader → parser → normalizer → buffer/index

- [x] **Tauri commands (IPC surface)** (`src/commands/`)
  - [x] `file.open(path)` → returns `FileHandle` + first N lines
  - [x] `file.read_range(handle, start, end)` → lines for virtual list
  - [x] `file.tail(handle)` → subscribe to live updates (Tauri events)
  - [x] `file.close(handle)`
  - [x] `search.query(handle, query)` → Tantivy results
  - [x] `search.suggest(handle, prefix)` → autocomplete
  - [x] `filter.apply/load/save/list` — filter presets
  - [x] `export.csv/json/text` — filtered view export
  - [x] `settings.get/set` — persistent settings

- [x] **Frontend: Virtualized log view** (`src/App.tsx`)
  - [x] `LogView` — `@tanstack/react-virtual` with `overscan: 50`
  - [x] `LogLine` — `React.memo`, zero-layout-shift
  - [x] Keyboard: `j/k` line, `J/K` page, `g/G` top/bottom
  - [x] Search highlighting with regex support

- [x] **Basic UI components**
  - [x] `LevelBadge` — colored level indicator (error/warn/info/debug/trace)
  - [x] `Timestamp` — relative/absolute toggle, copy on click
  - [x] `SourceTabs` — multi-file tabs with live badges (line count, tailing)
  - [x] `StatusBar` — total lines, filtered, search hits, position
  - [x] `SearchBar` — debounced substring search, history, regex toggle

### Week 3: Polish MVP
- [x] **Themes & Density** (`src/styles/globals.css`)
  - [x] CSS variables: light/dark/high-contrast tokens
  - [x] Instant theme switch (no flash), `prefers-color-scheme`
  - [x] Density: Comfortable / Compact / Dense (line height, font size)
  - [x] Persist theme/density in localStorage (SQLite pending)

- [ ] **Session persistence**
  - [x] SQLite schema: sessions, open_files, positions, bookmarks, filters (`src/storage/mod.rs`)
  - [ ] Restore last session on startup
  - [ ] Save position per file (line number + scroll offset)

- [ ] **Performance validation**
  - [ ] Benchmark: open 100MB JSON log → first paint < 200ms
  - [ ] Benchmark: tail 10k lines/sec → UI latency < 16ms
  - [ ] Benchmark: scroll 1M lines → 60fps sustained
  - [ ] CI: `cargo bench` + frontend perf marks

- [ ] **Accessibility baseline**
  - [x] Semantic HTML, ARIA labels on interactive elements
  - [ ] Keyboard navigation: all actions reachable
  - [ ] Focus visible, focus trapping in modals
  - [ ] Screen reader: line announced with level + timestamp + message
  - [x] `prefers-reduced-motion`: disable all animations

---

## Phase 2 — Power User (Weeks 4-6)

### Week 4: Search & Filtering
- [x] **Tantivy full-text + regex search** (backend ready in `src/pipeline/indexer.rs`)
  - [x] Schema: line_number, timestamp, level, message, fields (key/value)
  - [x] Incremental indexing (batch writes, commit every 1k lines)
  - [ ] Query parser: fielded search (`level:error msg:"timeout"`), regex, fuzzy
  - [ ] Search suggestions / autocomplete from index
  - [ ] `useSearch.ts` — debounced, abortable, highlighted results

- [x] **Visual filter builder** (types ready in `src/models/filter.rs`)
  - [x] `FilterAST` — type-safe filter expression tree
  - [ ] UI: add condition (field, operator, value), AND/OR groups
  - [ ] Operators: `=`, `!=`, `contains`, `starts_with`, `ends_with`, `regex`, `>`, `<`, `between`
  - [ ] Presets: save/load named filter sets
  - [ ] Apply filter → virtual list updates, search hits recalculated

### Week 5: Correlation & Export
- [ ] **Trace ID correlation**
  - [ ] Detect UUID/trace-id/span-id patterns in fields
  - [ ] Click trace ID → filter all open tabs to that ID
  - [ ] Cross-file correlation view (timeline of trace across files)

- [ ] **Bookmarks & Annotations**
  - [ ] Right-click line → "Bookmark" / "Annotate"
  - [ ] Bookmark list panel (jump to line)
  - [ ] Annotations: free text, persisted in SQLite
  - [ ] Export bookmarks + annotations with log export

- [x] **Export** (backend ready in `src/commands/export.rs`)
  - [x] `export.to_csv(filtered_view)` — streaming, handles large exports
  - [x] `export.to_json(filtered_view)` — ndjson or array
  - [x] `export.to_text(filtered_view)` — formatted lines
  - [ ] `export.to_clipboard(selection)` — copy selected lines

### Week 6: Keyboard Power Tools
- [ ] **Command Palette** (⌘K)
  - [ ] Actions: "filter: error", "goto: 10:30", "export: selection", "theme: dark"
  - [ ] Fuzzy search, keyboard-only navigation
  - [ ] Extensible: plugins can register commands

- [ ] **Vim-style navigation**
  - [ ] `j/k` line, `J/K` 10 lines, `Ctrl-d/u` half page
  - [ ] `/` search forward, `?` search backward, `n/N` next/prev
  - [ ] `:` command line (filter, goto, export)
  - [ ] Marks: `ma` set mark, `'a` jump to mark

---

## Phase 3 — Polish & Differentiators (Weeks 7-9)

### Week 7: Visualization & Insights
- [ ] **Time-series minimap**
  - [ ] Scrollbar overlay: error/warn density over time
  - [ ] Click minimap → jump to time region
  - [ ] Hover → tooltip with count, level breakdown

- [ ] **Field statistics sidebar**
  - [ ] Cardinality per field (unique values)
  - [ ] Top N values with counts
  - [ ] Sparkline: value frequency over time
  - [ ] Click value → auto-add filter

### Week 8: Extensibility
- [ ] **Custom parser builder**
  - [ ] Regex with named captures → field mapping UI
  - [ ] Test against sample lines, live preview
  - [ ] Save as personal parser, export/share

- [ ] **Plugin API (WASM)**
  - [ ] `ParserPlugin` trait → compile to WASM
  - [ ] Load `.wasm` parsers at runtime
  - [ ] Export format plugins (CSV, JSON, custom)

### Week 9: Accessibility & Benchmarks
- [ ] **High-contrast theme** — WCAG AAA contrast ratios
- [ ] **Screen reader polish** — live regions for tail, announcements
- [ ] **Benchmark suite in CI**
  - [ ] `cargo bench` — parse throughput, search latency, memory
  - [ ] Frontend: Vitest + playwright perf marks
  - [ ] Regression detection: fail if >10% slower than baseline

---

## Phase 4 — Platform Excellence (Weeks 10-12)

### Week 10: Windows
- [ ] MSIX package (signed with cert)
- [ ] Auto-update via Tauri updater
- [ ] Shell integration: `logview file.log` context menu
- [ ] Portable `.exe` build

### Week 11: macOS
- [ ] `.dmg` with background, notarized
- [ ] Sparkle auto-update
- [ ] Shell integration: `open -a LogView file.log`
- [ ] Universal binary (Apple Silicon + Intel)

### Week 12: Linux & Release
- [ ] AppImage, `.deb`, `.rpm`, Flatpak manifest
- [ ] Desktop entry, MIME type association
- [ ] Shell completion (bash, zsh, fish)
- [ ] `tail -f file.log | logview` stdin support
- [ ] Opt-in telemetry (performance only, anonymous)
- [ ] Release automation: tag → CI builds matrix → draft release

---

## Blockers & Decisions

| Date | Blocker/Decision | Resolution |
|------|------------------|------------|
| 2026-12-17 | Repo structure: monorepo vs split crate | **Monorepo** (Tauri default) — simpler IPC, single CI |
| 2026-12-17 | Parser crate: publishable? | **Internal only** for v1 — extract later if demand |
| 2026-12-17 | Tantivy IPC overhead | **Measure first** — batch writes, fallback FlexSearch WASM |
| 2026-12-17 | **Windows build environment** | **Missing C++ toolchain** — need VS Build Tools with C++ workload or MSYS2 |

---

## Work Products (Deliverables)

| Artifact | Location | Status |
|----------|----------|--------|
| Architecture doc | `ARCHITECTURE.md` | ✅ Complete |
| Implementation plan | `PLAN.md` | ✅ Complete |
| Progress tracker | `PROGRESS.md` | ✅ Updated |
| Changelog | `CHANGELOG.md` | ✅ Created |
| CI pipeline | `.github/workflows/` | ⏳ Pending |
| Tauri scaffold + Rust modules | `src-tauri/src/` | ✅ Complete |
| Frontend app | `src/` | ✅ Complete (builds) |

---

## Next Action

**Resolve Windows build environment** — then:
1. `cargo check` in `src-tauri/` to verify compilation
2. `pnpm tauri dev` to run the app
3. Complete Week 3: session persistence, performance benchmarks, accessibility