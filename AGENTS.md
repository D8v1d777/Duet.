# Log Viewer — Agent Instructions

**Project**: High-performance native desktop log viewer  
**Stack**: Tauri v2 (Rust backend) + React 19 + TypeScript + Tailwind CSS 4  
**Target**: Windows, macOS, Linux — native binaries, no Electron

---

## Architecture at a Glance

```
┌─────────────────────────────────────────────────────────────────┐
│                      Tauri v2 Application                        │
├─────────────────────────────────────────────────────────────────┤
│  Frontend (WebView - OS Native)        │  Backend (Rust)       │
│  ├─ React 19 + TypeScript              │  ├─ Tauri Commands    │
│  ├─ TanStack Virtual (60fps list)      │  ├─ Pipeline Engine   │
│  ├─ Zustand + TanStack Query           │  ├─ Tantivy Search    │
│  └─ Tailwind CSS 4 + CSS Variables     │  └─ SQLite + MMAP     │
└─────────────────────────────────────────────────────────────────┘
```

**Key Principle**: Hot path (file I/O → parse → index → search) runs in Rust. UI stays responsive.

---

## Agent Roles & Responsibilities

### 1. Rust Backend Agent (`rust-backend`)
**Owns**: `src-tauri/src/**`
- Pipeline: watcher → reader → parser → normalizer → indexer → buffer
- Tauri commands (IPC surface)
- Tantivy search index management
- SQLite metadata persistence
- Performance: zero-copy, SIMD, thread safety

**Patterns**:
- All hot-path types in `models/` — shared with frontend via `tauri::ipc`
- Commands in `commands/` — thin, validate input, delegate to pipeline
- Parser trait in `parser/mod.rs` — add formats by implementing `LogParser`
- Ring buffer in `pipeline/buffer.rs` — fixed capacity, drop-oldest

### 2. Frontend Agent (`frontend`)
**Owns**: `src/**`
- Virtualized log view (`LogView.tsx` + `LogLine.tsx`)
- Search/filter state (TanStack Query + Zustand)
- Theme system (CSS variables, instant switch)
- Keyboard shortcuts (vim-style, command palette)
- Worker offloading (parse/search fallback)

**Patterns**:
- `LogLine` memoized with `React.memo` — render only changed lines
- TanStack Virtual `overscan: 50` — smooth scroll
- Zustand selectors stable — no object spreading in render
- Tailwind 4 `@theme` — design tokens in CSS, not JS

### 3. Integration Agent (`integration`)
**Owns**: IPC types, build config, cross-cutting
- `src-tauri/src/commands/` ↔ `src/types/ipc.ts` — **must stay in sync**
- `tauri.conf.json` — capabilities, permissions, bundle config
- CI/CD: GitHub Actions matrix (Win/Mac/Linux)
- Performance benchmarks (cargo bench + Vitest)

---

## Development Workflow

### Prerequisites
```bash
# Rust (stable)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Node (LTS) + pnpm
corepack enable && corepack prepare pnpm@latest --activate

# Tauri deps (per platform)
# Windows: Visual Studio Build Tools + WebView2
# macOS: Xcode Command Line Tools
# Linux: webkit2gtk-4.1, libssl-dev, etc.
```

### Commands
```bash
# Dev (hot reload both sides)
pnpm tauri dev

# Build release (all platforms via CI)
pnpm tauri build

# Lint
pnpm lint          # frontend (eslint)
cargo clippy       # backend

# Test
pnpm test          # frontend (vitest)
cargo test         # backend

# Benchmark
cargo bench        # backend hot paths
```

---

## Code Standards

### Rust (Backend)
- **Edition**: 2021
- **MSRV**: 1.78 (Tauri v2 requirement)
- **Clippy**: `deny(warnings)` in CI
- **Async**: `tokio` — prefer `spawn_blocking` for CPU work
- **Error**: `thiserror` + `anyhow` — `Result<T, AppError>` in commands
- **Serialization**: `serde` + `serde_json` — `#[derive(Serialize, Deserialize)]` on all IPC types
- **Zero-copy**: `&[u8]` / `&str` borrows from mmap; `Cow` where ownership unclear

### TypeScript (Frontend)
- **Strict**: `strict: true`, `noUncheckedIndexedAccess: true`
- **React**: 19 + `@types/react@19` — use `use` hook, `useOptimistic`
- **State**: Zustand for UI, TanStack Query for server state
- **Virtualization**: `@tanstack/react-virtual` — never render full list
- **Styles**: Tailwind 4 — `@theme` in CSS, utility classes in JSX
- **Workers**: `workerize-loader` or Vite `?worker` — offload parse/search

### IPC Contract (The Golden Rule)
**Types defined ONCE in Rust, exported to TS via `tauri-cli` or manual sync.**
```rust
// src-tauri/src/models/log_line.rs
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LogLine {
    pub line_number: u64,
    pub timestamp: Option<String>,  // ISO8601 string
    pub level: Option<LogLevel>,
    pub message: String,
    pub fields: Vec<Field>,
    pub source_id: usize,
}
```
```typescript
// src/types/ipc.ts (generated or mirrored)
export interface LogLine {
  lineNumber: number;
  timestamp: string | null;
  level: LogLevel | null;
  message: string;
  fields: Field[];
  sourceId: number;
}
```

---

## File Ownership Map

| Path | Owner | Description |
|------|-------|-------------|
| `src-tauri/src/main.rs` | rust-backend | App entry, plugin setup |
| `src-tauri/src/commands/*.rs` | rust-backend | Tauri command handlers |
| `src-tauri/src/pipeline/*.rs` | rust-backend | Core data pipeline |
| `src-tauri/src/parser/*.rs` | rust-backend | Format parsers (trait + impls) |
| `src-tauri/src/storage/*.rs` | rust-backend | SQLite, Tantivy, mmap |
| `src-tauri/src/models/*.rs` | rust-backend | **Shared IPC types** |
| `src/components/LogView.tsx` | frontend | Virtual list container |
| `src/components/LogLine.tsx` | frontend | Single line (memoized) |
| `src/components/SearchBar.tsx` | frontend | Search input + history |
| `src/components/FilterBar.tsx` | frontend | Visual filter builder |
| `src/hooks/useLogStream.ts` | frontend | TanStack Query + events |
| `src/hooks/useVirtualizer.ts` | frontend | Virtual list config |
| `src/store/ui.ts` | frontend | Theme, density, layout |
| `src/store/session.ts` | frontend | Open files, positions |
| `src/styles/globals.css` | frontend | Tailwind + CSS variables |
| `src/types/ipc.ts` | integration | **IPC type mirror** |
| `tauri.conf.json` | integration | App config, permissions |
| `.github/workflows/*.yml` | integration | CI/CD matrix |

---

## Performance Budgets (Enforced in CI)

| Metric | Budget | Fail Build If |
|--------|--------|---------------|
| Binary size (striped) | ≤ 15 MB | > 18 MB |
| Cold start → interactive | ≤ 800 ms | > 1200 ms |
| Open 100 MB log → first paint | ≤ 200 ms | > 500 ms |
| Tail latency (write → UI) | ≤ 16 ms | > 33 ms |
| Scroll 1M lines (virtual) | 60 fps | < 55 fps |
| Regex search 1M lines | ≤ 50 ms | > 100 ms |
| RSS memory (100 MB file) | ≤ 150 MB | > 200 MB |

---

## Testing Strategy

### Backend (Rust)
- **Unit**: Parser correctness (proptest + real log corpus)
- **Integration**: Pipeline end-to-end (temp files, notify events)
- **Property**: Ring buffer invariants, index consistency
- **Bench**: `cargo bench` — parse throughput, search latency

### Frontend (TypeScript)
- **Unit**: Hooks, utils, filter AST (Vitest)
- **Component**: `LogLine` render variants, `SearchBar` interactions
- **E2E**: Playwright — open file, tail, filter, search, export

### Cross-cutting
- IPC type compatibility (compile-time via `ts-rs` or CI check)
- Performance regression (benchmark history in CI)

---

## Git Workflow

### Branch Naming
```
feat/<short-description>     # New feature
fix/<short-description>      # Bug fix
perf/<short-description>     # Performance improvement
refactor/<short-description> # Code cleanup
docs/<short-description>     # Documentation
```

### Commit Format (Conventional)
```
feat(parser): add nginx combined format support
fix(search): handle empty query in Tantivy
perf(buffer): reduce ring buffer allocation by 40%
refactor(ipc): unify LogLevel enum across Rust/TS
```

### PR Requirements
- All CI checks pass (lint, test, bench, build matrix)
- Performance budgets met
- IPC types synchronized
- CHANGELOG.md entry (if user-facing)

---

## Release Process

1. **Version bump**: `cargo set-version` + `pnpm version` (sync)
2. **Changelog**: Generate from conventional commits
3. **Tag**: `git tag v<major>.<minor>.<patch>`
4. **CI Release**: GitHub Action builds matrix, creates draft release
5. **Artifacts**:
   - Windows: `.msi` (signed), `.exe` (portable)
   - macOS: `.dmg` (notarized), `.app.tar.gz`
   - Linux: `.AppImage`, `.deb`, `.rpm`, Flatpak manifest
6. **Auto-update**: Tauri updater configured per platform

---

## Key Documents

| File | Purpose |
|------|---------|
| `ARCHITECTURE.md` | Full system design, data pipeline, phases |
| `PLAN.md` | Implementation plan (this skill's output) |
| `PROGRESS.md` | Task tracker, blockers, decisions |
| `CHANGELOG.md` | Release history (Keep a Changelog format) |
| `tauri.conf.json` | App metadata, permissions, bundle config |

---

## Agent Coordination Protocol

When multiple agents work simultaneously:

1. **Rust backend** defines IPC types first → **Integration** mirrors to TS
2. **Frontend** consumes types → builds UI against mocked data
3. **Integration** wires IPC commands → verifies round-trip
4. **All** run CI → fix regressions

**Never** modify IPC types without updating both sides in same PR.

---

## Escalation Path

| Issue | First Try | Escalate To |
|-------|-----------|-------------|
| Parser bug | Unit test + proptest | Real log corpus + property test |
| UI jank | React DevTools Profiler | `cargo bench` pipeline, check ring buffer |
| IPC mismatch | `cargo check` + `tsc` | Regenerate types, check `tauri.conf.json` |
| Platform bug | CI logs (matrix) | Local repro via VM/docker |
| Perf regression | CI benchmark history | `perf`/`instruments` profile |

---

## Contact

**Maintainer**: APEX//24  
**Repo**: `Log Viewer` (local)  
**Stack**: Tauri v2, Rust 2021, React 19, Tailwind 4