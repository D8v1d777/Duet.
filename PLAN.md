# Log Viewer Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal**: A cross-platform native desktop log viewer (Windows/macOS/Linux) built with Tauri v2, Rust backend + React/TypeScript frontend. Handles 100MB+ logs at 60fps, with lightning-fast search and beautiful "jewelry-like" UI.

**Architecture**: Hot path (parse → index → search) runs in Rust. UI built in React with TanStack Virtual for 60fps scrolling. IPC via typed serde_json. Zero-copy mmap for file reading. Ring buffer for live tail. Tantivy for full-text search.

**Tech Stack**: Tauri v2 (Rust 2021), React 19 + TypeScript, Tailwind CSS 4, TanStack Virtual, Tantivy, SQLite, Zustand, Web Workers (fallback parse)

**Spec**: ARCHITECTURE.md + this plan

## Global Constraints

- **Platform**: Windows 10+, macOS 12+, Linux (glibc 2.28+) — native binaries, no Electron
- **Binary size**: ≤ 15 MB stripped release (enforced in CI)
- **Cold start**: ≤ 800 ms to interactive (measured: process start → first paint)
- **Memory**: ≤ 150 MB RSS with 100 MB log file open
- **Tail latency**: ≤ 16 ms (1 frame) from file write → UI update
- **Scroll**: 60 fps virtualized list at 1M+ lines
- **Search**: ≤ 50 ms regex search on 1M lines
- **Rust MSRV**: 1.78 (Tauri v2 requirement)
- **TypeScript**: strict mode, noUncheckedIndexedAccess
- **IPC types**: Single source of truth in Rust (`src-tauri/src/models/`), mirrored to `src/types/ipc.ts`
- **Themes**: Light / Dark / High Contrast — CSS variables, instant switch, `prefers-color-scheme` respected
- **Accessibility**: WCAG AA minimum, keyboard navigable, screen reader compatible
- **Reduced motion**: `prefers-reduced-motion` honored — zero animation on tail
- **Persistence**: SQLite for session (open files, positions, bookmarks, filters)

## Review Focus

The following input classes are most likely to bite users if not tested:

1. **Corrupted/truncated log lines** — partial JSON, broken UTF-8, oversized lines → UI must not crash, show replacement char, continue parsing
2. **Rapid log burst** (10k+ lines/sec) — ring buffer must drop oldest, UI stays responsive, no memory leak
3. **Massive files** (500MB+) — mmap must not OOM, virtual list renders only viewport, search uses Tantivy not linear scan
4. **Concurrent file rotation** — `notify` detects rename, reopens seamlessly, line numbers reset or continue per config
5. **Malformed regex in search** — Tantivy regex syntax errors caught, user sees friendly message, no panic

---

## Phase 1 — MVP (Weeks 1-3)

### Week 1: Scaffold & Core Pipeline

#### Tauri + React + Tailwind Scaffold
- [ ] Initialize Tauri v2 project (`cargo tauri init`)
- [ ] Configure React 19 + TypeScript + Vite
- [ ] Set up Tailwind CSS 4 with `@theme` directive
- [ ] Configure ESLint, Prettier, TypeScript strict mode
- [ ] Set up `tauri.conf.json` with capabilities/permissions
- [ ] CI: GitHub Actions matrix (Win/Mac/Linux)

#### File I/O & mmap Foundation
- [ ] `MmapReader` — zero-copy memory-mapped file access
- [ ] `ChunkedReader` — streaming reads with bounds
- [ ] `notify` watcher for file changes (cross-platform)
- [ ] Windows: `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE`
- [ ] Unit tests: read ranges, large file seek, rotation detection

#### Streaming Parser Framework
- [ ] `LogParser` trait with `parse_chunk(&[u8]) -> Vec<ParsedLine>`
- [ ] Parser registry with format auto-detection (first 100 lines)
- [ ] JSON parser (serde_json + simd-json)
- [ ] logfmt parser (nom)
- [ ] Property tests: proptest + real log corpus

### Week 2: Pipeline Integration & Virtual List

#### Pipeline Engine
- [ ] `LineNormalizer` — unify formats → `UnifiedLogLine`
- [ ] `RingBuffer<UnifiedLogLine>` — fixed capacity, drop-oldest
- [ ] `Indexer` — batched Tantivy writes (background)
- [ ] Pipeline orchestration: watcher → reader → parser → normalizer → buffer/index

#### Tauri Commands (IPC Surface)
- [ ] `file.open(path)` → returns `FileHandle` + first N lines
- [ ] `file.read_range(handle, start, end)` → lines for virtual list
- [ ] `file.tail(handle)` → subscribe to live updates (Tauri events)
- [ ] `file.close(handle)`
- [ ] `search.query(handle, query)` → Tantivy results
- [ ] `settings.get/set`

#### Frontend: Virtualized Log View
- [ ] `LogView.tsx` — `@tanstack/react-virtual` with `overscan: 50`
- [ ] `LogLine.tsx` — `React.memo`, zero-layout-shift
- [ ] `useVirtualizer.ts` — config, dynamic row heights
- [ ] `useLogStream.ts` — TanStack Query + Tauri event listeners
- [ ] Keyboard: `j/k` line, `J/K` page, `g/G` top/bottom

#### Basic UI Components
- [ ] `LevelBadge` — colored level indicator (error/warn/info/debug/trace)
- [ ] `Timestamp` — relative/absolute toggle, copy on click
- [ ] `SourceTabs` — multi-file tabs with live badges (line count, tailing)
- [ ] `StatusBar` — total lines, filtered, search hits, position
- [ ] `SearchBar` — debounced substring search, history

### Week 3: Polish MVP

#### Themes & Density
- [ ] CSS variables: light/dark/high-contrast tokens
- [ ] Instant theme switch (no flash), `prefers-color-scheme`
- [ ] Density: Comfortable / Compact / Dense (line height, font size)
- [ ] Persist theme/density in SQLite

#### Session Persistence
- [ ] SQLite schema: sessions, open_files, positions, bookmarks, filters
- [ ] Restore last session on startup
- [ ] Save position per file (line number + scroll offset)

#### Performance Validation
- [ ] Benchmark: open 100MB JSON log → first paint < 200ms
- [ ] Benchmark: tail 10k lines/sec → UI latency < 16ms
- [ ] Benchmark: scroll 1M lines → 60fps sustained
- [ ] CI: `cargo bench` + frontend perf marks

#### Accessibility Baseline
- [ ] Semantic HTML, ARIA labels on interactive elements
- [ ] Keyboard navigation: all actions reachable
- [ ] Focus visible, focus trapping in modals
- [ ] Screen reader: line announced with level + timestamp + message
- [ ] `prefers-reduced-motion`: disable all animations

---

## Phase 2 — Power User (Weeks 4-6)

### Week 4: Search & Filtering

#### Tantivy Full-Text + Regex Search
- [ ] Schema: line_number, timestamp, level, message, fields (key/value)
- [ ] Incremental indexing (batch writes, commit every 1k lines)
- [ ] Query parser: fielded search (`level:error msg:"timeout"`), regex, fuzzy
- [ ] Search suggestions / autocomplete from index
- [ ] `useSearch.ts` — debounced, abortable, highlighted results

#### Visual Filter Builder
- [ ] `FilterAST` — type-safe filter expression tree
- [ ] UI: add condition (field, operator, value), AND/OR groups
- [ ] Operators: `=`, `!=`, `contains`, `starts_with`, `ends_with`, `regex`, `>`, `<`, `between`
- [ ] Presets: save/load named filter sets
- [ ] Apply filter → virtual list updates, search hits recalculated

### Week 5: Correlation & Export

#### Trace ID Correlation
- [ ] Detect UUID/trace-id/span-id patterns in fields
- [ ] Click trace ID → filter all open tabs to that ID
- [ ] Cross-file correlation view (timeline of trace across files)

#### Bookmarks & Annotations
- [ ] Right-click line → "Bookmark" / "Annotate"
- [ ] Bookmark list panel (jump to line)
- [ ] Annotations: free text, persisted in SQLite
- [ ] Export bookmarks + annotations with log export

#### Export
- [ ] `export.to_csv(filtered_view)` — streaming, handles large exports
- [ ] `export.to_json(filtered_view)` — ndjson or array
- [ ] `export.to_text(filtered_view)` — formatted lines
- [ ] `export.to_clipboard(selection)` — copy selected lines

### Week 6: Keyboard Power Tools

#### Command Palette (⌘K)
- [ ] Actions: "filter: error", "goto: 10:30", "export: selection", "theme: dark"
- [ ] Fuzzy search, keyboard-only navigation
- [ ] Extensible: plugins can register commands

#### Vim-Style Navigation
- [ ] `j/k` line, `J/K` 10 lines, `Ctrl-d/u` half page
- [ ] `/` search forward, `?` search backward, `n/N` next/prev
- [ ] `:` command line (filter, goto, export)
- [ ] Marks: `ma` set mark, `'a` jump to mark

---

## Phase 3 — Polish & Differentiators (Weeks 7-9)

### Week 7: Visualization & Insights

#### Time-Series Minimap
- [ ] Scrollbar overlay: error/warn density over time
- [ ] Click minimap → jump to time region
- [ ] Hover → tooltip with count, level breakdown

#### Field Statistics Sidebar
- [ ] Cardinality per field (unique values)
- [ ] Top N values with counts
- [ ] Sparkline: value frequency over time
- [ ] Click value → auto-add filter

### Week 8: Extensibility

#### Custom Parser Builder
- [ ] Regex with named captures → field mapping UI
- [ ] Test against sample lines, live preview
- [ ] Save as personal parser, export/share

#### Plugin API (WASM)
- [ ] `ParserPlugin` trait → compile to WASM
- [ ] Load `.wasm` parsers at runtime
- [ ] Export format plugins (CSV, JSON, custom)

### Week 9: Accessibility & Benchmarks

- [ ] High-contrast theme — WCAG AAA contrast ratios
- [ ] Screen reader polish — live regions for tail, announcements
- [ ] Benchmark suite in CI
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

## Risks & Mitigations

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Tantivy IPC overhead | Medium | High | Batch writes, measure; fallback to FlexSearch WASM |
| Windows file locking | High | Medium | `FILE_SHARE_READ \| FILE_SHARE_WRITE \| FILE_SHARE_DELETE` |
| Large file memory | Low | High | Ring buffer hard limit, mmap advice `MADV_SEQUENTIAL` |
| Parser correctness | Medium | High | Property-based tests (proptest), real log corpus |
| WebView rendering limits | Low | Medium | Canvas fallback for >10k visible lines |

---

## Decisions Log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2026-12-17 | Monorepo (Tauri default) | Simpler IPC, single CI, easier type sync |
| 2026-12-17 | Parser crate internal only for v1 | Extract later if demand; avoids premature publishing |
| 2026-12-17 | Tantivy first, FlexSearch WASM fallback | Native performance preferred; WASM for IPC bottleneck |

---

## Next Action

**Start Week 1**: Initialize Tauri v2 project with React 19 + TypeScript + Tailwind 4 scaffold. Configure CI matrix. Begin `MmapReader` and `LogParser` trait.