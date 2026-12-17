# Log Viewer

A high-performance native desktop log viewer built with **Tauri v2**, **React 19**, **TypeScript**, and **Tailwind CSS 4**. Designed for developers who need to inspect, search, and analyze large log files with minimal latency.

## Features

- **Native Performance** — Rust backend with mmap I/O, Tantivy full-text search, and SQLite metadata; no Electron overhead
- **Instant Open** — Memory-mapped files load 100 MB+ logs in <200 ms
- **Virtualized Rendering** — TanStack Virtual renders 1M+ lines at 60 fps with constant memory
- **Full-Text Search** — Tantivy-powered regex and keyword search across millions of lines in <50 ms
- **Live Tail** — File watcher streams new lines in real-time (<16 ms latency)
- **Multi-Format Parsing** — Auto-detects JSON, syslog, nginx, Apache, and custom formats
- **Visual Filters** — Column-based filter builder with level, time range, and field matching
- **Keyboard-First** — Vim-style navigation, command palette, and customizable shortcuts
- **Cross-Platform** — Windows (MSI/EXE), macOS (DMG/AppImage), Linux (AppImage/deb/rpm/Flatpak)

## Architecture

```
┌─────────────────────────────────────────────────────────────┐
│                    Tauri v2 Application                      │
├─────────────────────────────────────────────────────────────┤
│  Frontend (WebView)              │  Backend (Rust)         │
│  ├─ React 19 + TypeScript        │  ├─ Tauri Commands (IPC)│
│  ├─ TanStack Virtual (60 fps)    │  ├─ Pipeline Engine     │
│  ├─ Zustand + TanStack Query     │  ├─ Tantivy Search      │
│  └─ Tailwind CSS 4 + CSS Vars    │  └─ SQLite + MMAP       │
└─────────────────────────────────────────────────────────────┘
```

**Hot path runs entirely in Rust** — file I/O → parse → normalize → index → buffer. UI stays responsive.

## Quick Start

### Prerequisites
- Rust 1.78+ (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- Node.js 20+ with pnpm (`corepack enable && corepack prepare pnpm@latest --activate`)

### Development
```bash
pnpm install
pnpm tauri dev
```

### Build Release
```bash
pnpm tauri build
```

Artifacts in `src-tauri/target/release/bundle/`

## Performance Budgets (CI-Enforced)

| Metric | Budget |
|--------|--------|
| Binary size (stripped) | ≤ 15 MB |
| Cold start → interactive | ≤ 800 ms |
| Open 100 MB log → first paint | ≤ 200 ms |
| Tail latency (write → UI) | ≤ 16 ms |
| Scroll 1M lines (virtual) | 60 fps |
| Regex search 1M lines | ≤ 50 ms |
| RSS memory (100 MB file) | ≤ 150 MB |

## Project Structure

```
src/                    # Frontend (React + TypeScript)
├── components/         # LogView, LogLine, SearchBar, FilterBar
├── hooks/              # useLogStream, useVirtualizer
├── store/              # ui.ts, session.ts (Zustand)
├── styles/             # globals.css (Tailwind 4 + @theme)
└── types/ipc.ts        # IPC type mirror (synced with Rust)

src-tauri/src/          # Backend (Rust)
├── commands/           # Tauri command handlers
├── pipeline/           # watcher → reader → parser → normalizer → indexer → buffer
├── parser/             # LogParser trait + format implementations
├── storage/            # SQLite, Tantivy, mmap readers
└── models/             # Shared IPC types (LogLine, LogLevel, etc.)
```

## License

MIT