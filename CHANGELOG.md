# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

### Added
- Initial project structure and planning documents
- Architecture specification (`ARCHITECTURE.md`)
- Implementation plan (`PLAN.md`)
- Progress tracker (`PROGRESS.md`)

---

## [0.1.0] - TBD

### Added
- Tauri v2 + React 19 + TypeScript + Tailwind CSS 4 scaffold
- Memory-mapped file reader (`MmapReader`) with zero-copy access
- Streaming parser framework with `LogParser` trait
- JSON and logfmt parser implementations
- Format auto-detection (first 100 lines)
- Ring buffer for live tail with configurable capacity
- Tantivy search index with incremental batching
- SQLite persistence for sessions, bookmarks, filters
- Virtualized log view with `@tanstack/react-virtual` (60fps at 1M+ lines)
- Multi-file tab support with live badges
- Level coloring (Error/Warn/Info/Debug/Trace)
- Timestamp formatting (relative/absolute)
- Substring search with history
- Light/Dark/High-Contrast themes via CSS variables
- Three density modes: Comfortable / Compact / Dense
- Session restore (reopen files, positions, filters)
- Vim-style keyboard navigation (j/k, J/K, g/G, /, ?, n/N)
- Command Palette (⌘K) for actions and navigation
- Full-text + regex search via Tantivy
- Visual filter builder with Filter AST
- Filter presets (save/load)
- Trace ID correlation across files
- Bookmarks and annotations
- Export to CSV/JSON/Text/Clipboard
- Time-series minimap on scrollbar
- Field statistics sidebar (cardinality, top values, sparklines)
- Custom parser builder (regex with named captures)
- WASM plugin API for parsers and export formats
- High-contrast theme (WCAG AAA)
- Screen reader support with live regions
- CI benchmark suite with regression detection
- Windows: MSIX (signed), portable .exe, auto-update
- macOS: .dmg (notarized), universal binary, Sparkle updates
- Linux: AppImage, .deb, .rpm, Flatpak
- Shell integration and stdin support (`tail -f file.log | logview`)
- Opt-in anonymous performance telemetry

---

## Release Process

### Version Bump
```bash
# Sync versions
cargo set-version 0.1.0
pnpm version 0.1.0 --no-git-tag-version
```

### Changelog Generation
```bash
# From conventional commits since last tag
git log $(git describe --tags --abbrev=0)..HEAD --pretty=format:"- %s (%h)" --reverse
```

### Tag & Release
```bash
git tag v0.1.0
git push origin v0.1.0
# GitHub Action builds matrix, creates draft release
```

### Artifacts Per Platform
| Platform | Formats |
|----------|---------|
| Windows | `.msi` (signed), `.exe` (portable) |
| macOS | `.dmg` (notarized), `.app.tar.gz` |
| Linux | `.AppImage`, `.deb`, `.rpm`, Flatpak manifest |

---

## Commit Convention

```
<type>(<scope>): <subject>

<body>

<footer>
```

**Types**: `feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `chore`, `build`, `ci`

**Scopes**: `parser`, `pipeline`, `search`, `ui`, `ipc`, `storage`, `theme`, `a11y`, `bench`, `release`

**Examples**:
```
feat(parser): add nginx combined format support
fix(search): handle empty query in Tantivy
perf(buffer): reduce ring buffer allocation by 40%
refactor(ipc): unify LogLevel enum across Rust/TS
docs(readme): add installation instructions
```

---

## Links

- [Repository](https://github.com/apex24/log-viewer)
- [Issues](https://github.com/apex24/log-viewer/issues)
- [Releases](https://github.com/apex24/log-viewer/releases)