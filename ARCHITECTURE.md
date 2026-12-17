# Log Viewer — Architecture Plan

**Target**: Cross-platform native desktop app (Windows, macOS, Linux)  
**Core Philosophy**: Speed is a feature. Beautiful is a requirement.  
**Stack**: Tauri v2 (Rust backend + React/TypeScript frontend) — minimal overhead, native performance, web-grade UI.

---

## 1. Technology Choices & Rationale

| Layer | Choice | Why |
|-------|--------|-----|
| **App Framework** | Tauri v2 | Rust backend = zero-cost abstractions, SIMD, threads. WebView = best UI toolkit. 3-5MB binary vs 100MB+ Electron. |
| **Frontend** | React 19 + TypeScript + Tailwind CSS 4 | Familiar, performant with `useMemo`/`useCallback`, great dev experience. |
| **State** | Zustand (sync) + TanStack Query (async) | Minimal boilerplate, React 19 compatible, no provider soup. |
| **Parsing** | Rust (nom/Logos) + Web Workers | Hot path in native code. Streaming parser = never block UI. |
| **Rendering** | Virtualized list (`@tanstack/react-virtual`) + Canvas fallback | 1M+ lines at 60fps. Canvas for extreme scale. |
| **Search** | Tantivy (Rust) or FlexSearch (WASM) | Sub-millisecond full-text + regex on millions of lines. |
| **File I/O** | `notify` (Rust) + memory-mapped files | Instant tail, zero-copy reads, cross-platform. |
| **Theme** | CSS custom properties + `prefers-color-scheme` | Native-feeling, instant switch, no runtime cost. |

---

## 2. Core Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                        Tauri Application                         │
├─────────────────────────────────────────────────────────────────┤
│  Frontend (WebView)                    │  Backend (Rust)        │
│  ┌─────────────────────────────────┐   │  ┌─────────────────┐   │
│  │ React App                       │   │  │ Command Router  │   │
│  │ ├─ UI Components                │◄──┤  │ (tauri::command)│   │
│  │ ├─ Virtual List (TanStack)      │   │  └────────┬────────┘   │
│  │ ├─ Zustand Store (UI state)     │   │           │            │
│  │ ├─ TanStack Query (server state)│   │  ┌────────▼────────┐   │
│  │ └─ Web Workers (parsing/search) │   │  │ Pipeline Engine │   │
│  └─────────────────────────────────┘   │  │ ├─ File Watcher │   │
│           ▲                            │  │ ├─ Line Reader  │   │
│           │ IPC (serialize: serde_json)│  │ ├─ Parser       │   │
│           ▼                            │  │ ├─ Indexer      │   │
│  ┌─────────────────────────────────┐   │  │ ├─ Filter Engine│   │
│  │ Tauri Event System              │   │  │ └─ Search Index │   │
│  └─────────────────────────────────┘   │  └────────┬────────┘   │
│                                        │           │            │
│                                        │  ┌────────▼────────┐   │
│                                        │  │ Storage Layer   │   │
│                                        │  │ ├─ MMapped Files│   │
│                                        │  │ ├─ SQLite (meta)│   │
│                                        │  │ └─ Tantivy Index│   │
│                                        │  └─────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

---

## 3. Data Pipeline (The Performance Heart)

```
File Change (notify)
       │
       ▼
┌──────────────────┐     ┌──────────────────┐     ┌──────────────────┐
│  Chunked Reader  │────▶│  Streaming Parser│────▶│  Line Normalizer │
│  (mmap + bounds) │     │  (nom/Logos)     │     │  (unify formats) │
└──────────────────┘     └──────────────────┘     └────────┬─────────┘
                                                            │
                                              ┌─────────────┼─────────────┐
                                              ▼             ▼             ▼
                                       ┌──────────┐  ┌──────────┐  ┌──────────┐
                                       │ UI Buffer│  │ Tantivy  │  │  SQLite  │
                                       │ (ring)   │  │  Index   │  │  (meta)  │
                                       └──────────┘  └──────────┘  └──────────┘
```

**Key invariants**:
- **Zero-copy**: `mmap` → parser borrows `&[u8]` → line struct references original buffer
- **Backpressure**: Ring buffer (configurable, default 10k lines) drops oldest on overflow — UI never stalls
- **Streaming parse**: Each chunk parsed independently; no full-file load ever
- **Format detection**: First 100 lines auto-detect JSON, logfmt, syslog, nginx, custom regex

---

## 4. Rust Backend Modules

```
src-tauri/
├── src/
│   ├── main.rs                    # Entry, plugin setup
│   ├── commands/                  # Tauri commands (IPC)
│   │   ├── file.rs               # open, close, tail, read_range
│   │   ├── search.rs             # query, suggest, regex
│   │   ├── filter.rs             # apply, save_preset, load_preset
│   │   ├── export.rs             # csv, json, text, clipboard
│   │   └── settings.rs           # get, set, migrate
│   ├── pipeline/
│   │   ├── watcher.rs            # notify::RecommendedWatcher
│   │   ├── reader.rs             # MmapReader, ChunkedReader
│   │   ├── parser/
│   │   │   ├── mod.rs            # Parser trait, registry
│   │   │   ├── json.rs           # serde_json + simd-json
│   │   │   ├── logfmt.rs         # nom parser
│   │   │   ├── syslog.rs         # RFC 5424/3164
│   │   │   ├── nginx.rs          # combined/common/custom
│   │   │   └── regex.rs          # user-defined (regex crate)
│   │   ├── normalizer.rs         # UnifiedLogLine struct
│   │   ├── indexer.rs            # Tantivy writer (batched)
│   │   └── buffer.rs             # RingBuffer<UnifiedLogLine>
│   ├── storage/
│   │   ├── files.rs              # FileHandle, metadata
│   │   ├── sqlite.rs             # Session, bookmarks, filters
│   │   └── tantivy.rs            # Search index management
│   ├── models/
│   │   ├── log_line.rs           # UnifiedLogLine, ParsedField
│   │   ├── filter.rs             # FilterAST, FilterPreset
│   │   └── search.rs             # SearchQuery, SearchResult
│   └── utils/
│       ├── format_detect.rs      # Heuristic + sample-based
│       ├── color.rs              # Level→color mapping
│       └── perf.rs               # Metrics, sampling profiler
```

**UnifiedLogLine** (zero-copy where possible):
```rust
pub struct UnifiedLogLine<'a> {
    pub line_number: u64,
    pub byte_offset: u64,
    pub raw: &'a [u8],           // Borrowed from mmap
    pub timestamp: Option<DateTime<Utc>>,
    pub level: Option<LogLevel>, // Error, Warn, Info, Debug, Trace
    pub message: &'a str,        // Borrowed slice
    pub fields: Vec<ParsedField<'a>>,  // key/value from JSON/logfmt
    pub source_id: usize,        // Which file/stream
}
```

---

## 5. Frontend Architecture

```
src/
├── main.tsx                     # React 19 root, providers
├── App.tsx                      # Layout, keyboard shortcuts
├── components/
│   ├── LogView.tsx             # Virtualized list (THE component)
│   ├── LogLine.tsx             # Single line render (memoized)
│   ├── FieldChip.tsx           # Inline key=value pills
│   ├── SearchBar.tsx           # Debounced, history, regex toggle
│   ├── FilterBar.tsx           # Visual filter builder + raw input
│   ├── LevelBadge.tsx          # Colored level indicator
│   ├── Timestamp.tsx           # Relative/absolute, copyable
│   ├── SourceTabs.tsx          # Multi-file tabs with live badges
│   ├── StatusBar.tsx           # Line count, filtered, search hits
│   └── CommandPalette.tsx      # ⌘K — actions, filters, navigation
├── hooks/
│   ├── useLogStream.ts         # TanStack Query + Tauri events
│   ├── useSearch.ts            # Debounced search with abort
│   ├── useFilters.ts           # Filter state + persistence
│   ├── useVirtualizer.ts       # TanStack Virtual config
│   └── useKeyboard.ts          # Global shortcuts (vim-style)
├── store/
│   ├── ui.ts                   # Zustand: theme, layout, density
│   ├── session.ts              # Open files, positions, bookmarks
│   └── preferences.ts          # Parsers, colors, keybindings
├── workers/
│   ├── parse.worker.ts         # Off-main-thread parsing (fallback)
│   └── search.worker.ts        # FlexSearch WASM (if Tantivy IPC slow)
├── styles/
│   ├── globals.css             # Tailwind + CSS variables
│   ├── theme.css               # Light/dark/high-contrast tokens
│   └── log-line.css            # Line rendering optimizations
└── types/
    ├── ipc.ts                  # Tauri command types (shared with Rust)
    └── log.ts                  # UnifiedLogLine, Filter, SearchResult
```

---

## 6. Performance Targets (Non-Negotiable)

| Metric | Target | Measurement |
|--------|--------|-------------|
| **Cold start → interactive** | < 800ms | `tauri dev` + `console.time` |
| **Open 100MB log** | < 200ms first paint | 10k lines visible immediately |
| **Tail latency (write → UI)** | < 16ms (1 frame) | `notify` event → React render |
| **Scroll 1M lines** | 60fps, no jank | `@tanstack/react-virtual` + `will-change` |
| **Regex search 1M lines** | < 50ms | Tantivy + regex optimization |
| **Memory (100MB file)** | < 150MB RSS | `mmap` + ring buffer, no duplication |
| **Binary size** | < 15MB | `strip`, `lto`, minimal deps |

---

## 7. UI/UX — The "Jewelry" Factor

### Visual Language
- **Typography**: JetBrains Mono (code) + Space Grotesk (UI) — technical but warm
- **Color**: Semantic tokens — `level.error`, `level.warn`, `timestamp`, `field.key`, `field.value`, `search.match`
- **Density**: Three modes — Comfortable (default), Compact, Dense (terminal-like)
- **Motion**: 120ms easing for filter/search transitions, zero animation on tail (instant)

### Signature Interactions
1. **Live Tail Indicator** — subtle pulse on new lines, never steals focus
2. **Field Hover** — expand `key=value` into copyable card with type badge
3. **Trace ID Linking** — click any UUID/trace-id → filters all open files to that ID
4. **Time Scrubber** — mini-map on scrollbar showing error density over time
5. **Vim Navigation** — `j/k` lines, `J/K` pages, `/` search, `?` reverse, `n/N` next/prev
6. **Command Palette** — ⌘K for everything: "filter: error", "goto: 10:30", "export: selection"

### Themes (CSS Variables — instant switch)
```css
:root {
  --bg: #0d0d0f;           --bg-elevated: #141417;
  --fg: #e8e8ea;           --fg-muted: #888899;
  --accent: #00d4aa;       --accent-dim: #00d4aa33;
  --level-error: #ff4757;  --level-warn: #ffa502;
  --level-info: #2ed573;   --level-debug: #70a1ff;
  --level-trace: #a55eea;  --search-match: #ffd600;
  --field-key: #ffd600;    --field-value: #ffffff;
  --border: #2a2a33;       --scrollbar: #3a3a44;
}
[data-theme="light"] { /* inverted, high contrast */ }
[data-theme="high-contrast"] { /* WCAG AAA */ }
```

---

## 8. Feature Phases

### Phase 1 — MVP (Weeks 1-3)
- [ ] Tauri + React + Tailwind scaffold
- [ ] File open → mmap → streaming JSON/logfmt parse → virtual list
- [ ] Live tail (notify + ring buffer)
- [ ] Level coloring, timestamp formatting, basic search (substring)
- [ ] Multi-file tabs, persistence (reopen last session)
- [ ] Light/dark theme, density selector

### Phase 2 — Power User (Weeks 4-6)
- [ ] Tantivy full-text + regex search
- [ ] Visual filter builder + Filter AST (save/load presets)
- [ ] Trace ID correlation across files
- [ ] Bookmarks + annotations (right-click line)
- [ ] Export (filtered view → CSV/JSON/text)
- [ ] Keyboard shortcuts + command palette

### Phase 3 — Polish & Differentiators (Weeks 7-9)
- [ ] Time-series minimap on scrollbar
- [ ] Field statistics sidebar (cardinality, top values)
- [ ] Custom parser builder (regex + named captures)
- [ ] Plugin API (WASM parsers, export formats)
- [ ] High-contrast theme, screen reader support
- [ ] Benchmark suite, CI performance regression tests

### Phase 4 — Platform Excellence (Weeks 10-12)
- [ ] Windows: MSIX, signed, auto-update
- [ ] macOS: .dmg, notarized, Sparkle updates
- [ ] Linux: AppImage, .deb, .rpm, Flatpak
- [ ] Shell integration: `logview file.log`, `tail -f file.log | logview`
- [ ] Telemetry (opt-in, anonymous, performance only)

---

## 9. Risks & Mitigations

| Risk | Likelihood | Impact | Mitigation |
|------|------------|--------|------------|
| Tantivy IPC overhead | Medium | High | Batch writes, measure; fallback to FlexSearch WASM |
| Windows file locking | High | Medium | `FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE` |
| Large file memory | Low | High | Ring buffer hard limit, mmap advice `MADV_SEQUENTIAL` |
| Parser correctness | Medium | High | Property-based tests (proptest), real log corpus |
| WebView rendering limits | Low | Medium | Canvas fallback for >10k visible lines |

---

## 10. Next Steps

1. **Approve this architecture** — then I'll create the detailed implementation plan (`superpowers:writing-plans`)
2. **Choose repo structure** — monorepo (Tauri default) or split `app/` + `core/` (publishable parser crate)
3. **Set up CI** — GitHub Actions: build matrix (Win/Mac/Linux), benchmark job, release automation
4. **Spike** — 2-day throwaway: Tauri + mmap JSON parse → virtual list 100k lines. Validate 60fps scroll.

---

**This plan prioritizes the hot path (parse → render → search) in Rust, keeps UI in React for velocity, and treats performance as a hard constraint — not an afterthought.** The result: a log viewer that feels like a precision instrument, not a web page.