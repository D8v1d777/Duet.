<div align="center">

<img src="https://files.manuscdn.com/search-media/310519664038236519/Ab42nL2RhCjaV5bAyo5QwL/gfYLQvrY65zrAqwmzEoPoX.gif" alt="" width="720" />

# ✦ 𝐃𝐔𝐄𝐓. ✦

### 𝘼 𝙛𝙖𝙨𝙩, 𝙣𝙖𝙩𝙞𝙫𝙚 𝙡𝙤𝙜 𝙫𝙞𝙚𝙬𝙚𝙧 𝙛𝙤𝙧 𝙨𝙚𝙧𝙞𝙤𝙪𝙨 𝙙𝙚𝙗𝙪𝙜𝙜𝙞𝙣𝙜.

[![Tauri v2](https://img.shields.io/badge/Tauri_v2-24C8DB?style=flat-square&logo=tauri&logoColor=white)](https://v2.tauri.app/) [![React 19](https://img.shields.io/badge/React_19-20232A?style=flat-square&logo=react&logoColor=61DAFB)](https://react.dev/) [![Rust](https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/) [![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)

</div>

> **⌁ 𝐃𝐮𝐞𝐭.** is a high-performance native desktop log viewer built with **Tauri v2**, **React 19**, **TypeScript**, and **Tailwind CSS 4** — designed for developers who need to inspect, search, and analyze large log files with minimal latency.

## ⟡ 𝐂𝐚𝐩𝐚𝐛𝐢𝐥𝐢𝐭𝐢𝐞𝐬

- **◈ Native Performance** — Rust backend with mmap I/O, Tantivy full-text search, and SQLite metadata; no Electron overhead
- **◉ Instant Open** — Memory-mapped files load 100 MB+ logs in <200 ms
- **▤ Virtualized Rendering** — TanStack Virtual renders 1M+ lines at 60 fps with constant memory
- **⌕ Full-Text Search** — Tantivy-powered regex and keyword search across millions of lines in <50 ms
- **↻ Live Tail** — File watcher streams new lines in real-time (<16 ms latency)
- **⌬ Multi-Format Parsing** — Auto-detects JSON, syslog, nginx, Apache, and custom formats
- **◇ Visual Filters** — Column-based filter builder with level, time range, and field matching
- **⌘ Keyboard-First** — Vim-style navigation, command palette, and customizable shortcuts
- **⊞ Cross-Platform** — Windows (MSI/EXE), macOS (DMG/AppImage), Linux (AppImage/deb/rpm/Flatpak)

## ⌬ 𝐀𝐫𝐜𝐡𝐢𝐭𝐞𝐜𝐭𝐮𝐫𝐞

```text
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

## ⌁ 𝐐𝐮𝐢𝐜𝐤 𝐒𝐭𝐚𝐫𝐭

### 𝐏𝐫𝐞𝐫𝐞𝐪𝐮𝐢𝐬𝐢𝐭𝐞𝐬

- Rust 1.78+ (`curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`)
- Node.js 20+ with pnpm (`corepack enable && corepack prepare pnpm@latest --activate`)

### 𝐃𝐞𝐯𝐞𝐥𝐨𝐩𝐦𝐞𝐧𝐭

```bash
pnpm install
pnpm tauri dev
```

### 𝐁𝐮𝐢𝐥𝐝 𝐑𝐞𝐥𝐞𝐚𝐬𝐞

```bash
pnpm tauri build
```

Artifacts in `src-tauri/target/release/bundle/`.

## ⟟ 𝐏𝐞𝐫𝐟𝐨𝐫𝐦𝐚𝐧𝐜𝐞 𝐁𝐮𝐝𝐠𝐞𝐭𝐬

| Metric | Budget |
|---|---:|
| Binary size (stripped) | ≤ 15 MB |
| Cold start → interactive | ≤ 800 ms |
| Open 100 MB log → first paint | ≤ 200 ms |
| Tail latency (write → UI) | ≤ 16 ms |
| Scroll 1M lines (virtual) | 60 fps |
| Regex search 1M lines | ≤ 50 ms |
| RSS memory (100 MB file) | ≤ 150 MB |

<div align="center">

<img src="https://files.manuscdn.com/search-media/310519664038236519/Ab42nL2RhCjaV5bAyo5QwL/B7P4EAyZvkxTj2D8VMbZLU.gif" alt="" width="720" />

</div>

## ⌘ 𝐏𝐫𝐨𝐣𝐞𝐜𝐭 𝐒𝐭𝐫𝐮𝐜𝐭𝐮𝐫𝐞

```text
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

## ◌ 𝐋𝐢𝐜𝐞𝐧𝐬𝐞

<div align="center">

Made for fast feedback loops, clean signal, and logs that stay understandable.

**MIT**

</div>
