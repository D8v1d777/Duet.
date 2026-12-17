import { useState, useEffect, useRef, useMemo } from "react";

export interface Command {
  id: string;
  label: string;
  description: string;
  category: string;
  keywords: string[];
  action: () => void | Promise<void>;
  shortcut?: string;
}

export interface CommandPaletteProps {
  isOpen: boolean;
  onClose: () => void;
  onAction?: (command: Command) => void;
  commands: Command[];
  placeholder?: string;
}

function fuzzyMatch(query: string, target: string): { score: number; indices: number[] } | null {
  const q = query.toLowerCase();
  const t = target.toLowerCase();
  let score = 0;
  const indices: number[] = [];
  let lastIndex = -1;

  for (let i = 0; i < q.length; i++) {
    const char = q[i];
    const index = t.indexOf(char, lastIndex + 1);
    if (index === -1) return null;
    indices.push(index);
    // Bonus for consecutive matches
    if (index === lastIndex + 1) score += 2;
    // Bonus for start of word
    if (index === 0 || t[index - 1] === " ") score += 3;
    lastIndex = index;
  }

  // Base score favors shorter targets and earlier matches
  score += (100 - t.length) / 10;
  score -= indices[0] * 0.5;

  return { score, indices };
}

function highlightMatch(text: string, indices: number[]): React.ReactNode {
  if (indices.length === 0) return text;

  const parts: React.ReactNode[] = [];
  let lastIndex = 0;

  for (const index of indices) {
    if (index > lastIndex) {
      parts.push(text.slice(lastIndex, index));
    }
    parts.push(<mark key={index} className="command-highlight">{text[index]}</mark>);
    lastIndex = index + 1;
  }

  if (lastIndex < text.length) {
    parts.push(text.slice(lastIndex));
  }

  return <span>{parts}</span>;
}

export function CommandPalette({
  isOpen,
  onClose,
  onAction,
  commands,
  placeholder = "Type a command...",
}: CommandPaletteProps) {
  const [query, setQuery] = useState("");
  const [selectedIndex, setSelectedIndex] = useState(0);
  const inputRef = useRef<HTMLInputElement>(null);
  const listRef = useRef<HTMLDivElement>(null);

  const filteredCommands = useMemo(() => {
    if (!query.trim()) {
      return commands.slice(0, 10).map((cmd, i) => ({ command: cmd, score: 100 - i, indices: [] as number[] }));
    }

    return commands
      .map(cmd => {
        const labelMatch = fuzzyMatch(query, cmd.label);
        const descMatch = fuzzyMatch(query, cmd.description);
        const keywordMatch = cmd.keywords.some(k => fuzzyMatch(query, k));

        let bestScore = -Infinity;
        let bestIndices: number[] = [];

        if (labelMatch) {
          bestScore = labelMatch.score;
          bestIndices = labelMatch.indices;
        }
        if (descMatch && descMatch.score > bestScore) {
          bestScore = descMatch.score;
          bestIndices = descMatch.indices;
        }
        if (keywordMatch && bestScore < 50) {
          bestScore = 50;
        }

        return bestScore > -Infinity
          ? { command: cmd, score: bestScore, indices: bestIndices }
          : null;
      })
      .filter((r): r is { command: Command; score: number; indices: number[] } => r !== null)
      .sort((a, b) => b.score - a.score)
      .slice(0, 10);
  }, [query, commands]);

  // Focus input on open
  useEffect(() => {
    if (isOpen) {
      setQuery("");
      setSelectedIndex(0);
      setTimeout(() => inputRef.current?.focus(), 0);
    }
  }, [isOpen]);

  // Handle keyboard navigation
  useEffect(() => {
    if (!isOpen) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      switch (e.key) {
        case "Escape":
          onClose();
          break;
        case "ArrowDown":
          e.preventDefault();
          setSelectedIndex(prev => Math.min(prev + 1, filteredCommands.length - 1));
          break;
        case "ArrowUp":
          e.preventDefault();
          setSelectedIndex(prev => Math.max(prev - 1, 0));
          break;
        case "Enter":
          e.preventDefault();
          const selected = filteredCommands[selectedIndex];
          if (selected) {
            selected.command.action();
            onAction?.(selected.command);
            onClose();
          }
          break;
        case "Tab":
          e.preventDefault();
          setSelectedIndex(prev => (prev + 1) % filteredCommands.length);
          break;
      }
    };

    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, [isOpen, filteredCommands, selectedIndex, onClose, onAction]);

  // Scroll selected item into view
  useEffect(() => {
    if (!isOpen) return;
    const item = listRef.current?.querySelector(`[data-index="${selectedIndex}"]`);
    item?.scrollIntoView({ block: "nearest" });
  }, [selectedIndex, isOpen]);

  if (!isOpen) return null;

  return (
    <div className="command-palette-overlay fixed inset-0 z-50 flex items-start justify-center pt-16" role="dialog" aria-modal="true">
      {/* Backdrop */}
      <div
        className="absolute inset-0 bg-black/50 backdrop-blur-sm"
        onClick={onClose}
        aria-hidden="true"
      />

      {/* Palette */}
      <div className="relative w-full max-w-2xl bg-[var(--color-bg-elevated)] border border-[var(--color-border)] rounded-[var(--radius-lg)] shadow-[var(--shadow-xl)] overflow-hidden animate-slide-down">
        {/* Input */}
        <div className="p-3 border-b border-[var(--color-border)]">
          <div className="relative">
            <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-[var(--color-fg-muted)]" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
            </svg>
            <input
              ref={inputRef}
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder={placeholder}
              className="w-full pl-10 pr-4 py-3 bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-md)] text-[var(--color-fg)] placeholder-[var(--color-fg-subtle)] focus:border-[var(--color-border-focus)] focus:outline-none text-base font-mono"
              aria-label="Command palette"
              autoComplete="off"
              spellCheck={false}
            />
            <kbd className="absolute right-3 top-1/2 -translate-y-1/2 px-2 py-1 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg-muted)] font-sans">
              ⌘K
            </kbd>
          </div>
        </div>

        {/* Results */}
        <div ref={listRef} className="max-h-[50vh] overflow-y-auto" role="listbox">
          {filteredCommands.length === 0 ? (
            <div className="p-8 text-center text-[var(--color-fg-muted)]">
              <svg className="w-12 h-12 mx-auto mb-3 opacity-30" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M9.172 16.172a4 4 0 015.656 0M9 10h.01M15 10h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
              </svg>
              <p>No commands found</p>
              {query && <p className="text-sm mt-1">Try a different search term</p>}
            </div>
          ) : (
            <div className="py-2">
              {filteredCommands.map(({ command, indices }, index) => (
                <button
                  key={command.id}
                  data-index={index}
                  onClick={() => {
                    command.action();
                    onAction?.(command);
                    onClose();
                  }}
                  className={`w-full px-4 py-3 text-left transition-colors ${
                    index === selectedIndex
                      ? "bg-[var(--color-bg-hover)]"
                      : "hover:bg-[var(--color-bg-hover)]"
                  }`}
                  role="option"
                  aria-selected={index === selectedIndex}
                >
                  <div className="flex items-start gap-3">
                    <div className="flex-1 min-w-0">
                      <div className="flex items-center gap-2 mb-1">
                        <span className="text-sm font-medium text-[var(--color-fg)]">
                          {highlightMatch(command.label, indices)}
                        </span>
                        {command.shortcut && (
                          <kbd className="px-1.5 py-0.5 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg-muted)] font-sans whitespace-nowrap">
                            {command.shortcut}
                          </kbd>
                        )}
                      </div>
                      <p className="text-sm text-[var(--color-fg-muted)] truncate">
                        {highlightMatch(command.description, indices)}
                      </p>
                    </div>
                    <span className="px-2 py-0.5 text-xs text-[var(--color-fg-subtle)] uppercase tracking-wide shrink-0">
                      {command.category}
                    </span>
                  </div>
                </button>
              ))}
            </div>
          )}
        </div>

        {/* Footer hint */}
        <div className="px-4 py-2 border-t border-[var(--color-border)] bg-[var(--color-bg)]">
          <div className="flex items-center justify-between text-xs text-[var(--color-fg-muted)]">
            <span>↑↓ navigate • Enter select • Esc close</span>
            <span>{filteredCommands.length} command{filteredCommands.length !== 1 ? "s" : ""}</span>
          </div>
        </div>
      </div>
    </div>
  );
}

// Animation keyframes
const style = document.createElement("style");
style.textContent = `
@keyframes slide-down {
  from {
    opacity: 0;
    transform: translateY(-10px);
  }
  to {
    opacity: 1;
    transform: translateY(0);
  }
}
.animate-slide-down {
  animation: slide-down 150ms ease-out;
}
.command-highlight {
  background: var(--color-accent);
  color: black;
  padding: 0 2px;
  border-radius: 2px;
}
`;
if (typeof document !== "undefined" && !document.querySelector("style[data-command-palette]")) {
  style.setAttribute("data-command-palette", "true");
  document.head.appendChild(style);
}