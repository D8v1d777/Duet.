import { useEffect, useCallback, useRef, useState } from "react";

export interface VimNavigationOptions {
  enabled?: boolean;
  onLineChange?: (line: number) => void;
  onSearch?: (query: string, forward: boolean) => void;
  onCommand?: (cmd: string) => void;
  onMarkSet?: (mark: string, line: number) => void;
  onMarkJump?: (mark: string) => number | null;
  totalLines: number;
  currentLine: number;
  viewportHeight: number; // Number of visible lines
}

export interface VimState {
  mode: "normal" | "insert" | "command" | "search";
  commandBuffer: string;
  searchBuffer: string;
  searchForward: boolean;
  marks: Record<string, number>;
  lastSearch: { query: string; forward: boolean } | null;
}

export function useVimNavigation({
  enabled = true,
  onLineChange,
  onSearch,
  onCommand,
  onMarkSet,
  onMarkJump,
  totalLines,
  currentLine,
  viewportHeight,
}: VimNavigationOptions) {
  const [vimState, setVimState] = useState<VimState>({
    mode: "normal",
    commandBuffer: "",
    searchBuffer: "",
    searchForward: true,
    marks: {},
    lastSearch: null,
  });

  const pendingCountRef = useRef("");
  const isComposingRef = useRef(false);

  const clampLine = useCallback((line: number) => {
    return Math.max(1, Math.min(line, totalLines));
  }, [totalLines]);

  const gotoLine = useCallback((line: number) => {
    const clamped = clampLine(line);
    onLineChange?.(clamped);
  }, [clampLine, onLineChange]);

  const moveRelative = useCallback((delta: number) => {
    gotoLine(currentLine + delta);
  }, [currentLine, gotoLine]);

  const movePage = useCallback((direction: "up" | "down") => {
    const delta = direction === "down" ? viewportHeight : -viewportHeight;
    moveRelative(delta);
  }, [viewportHeight, moveRelative]);

  const handleNormalMode = useCallback((key: string, shift: boolean) => {
    const count = parseInt(pendingCountRef.current) || 1;
    pendingCountRef.current = "";

    switch (key) {
      // Line movement
      case "j":
        moveRelative(count);
        break;
      case "k":
        moveRelative(-count);
        break;
      case "J":
        moveRelative(count * 10);
        break;
      case "K":
        moveRelative(-count * 10);
        break;
      case "g":
        if (shift) {
          gotoLine(totalLines); // G - end
        } else {
          gotoLine(1); // g - beginning (gg handled by double press)
        }
        break;
      case "G":
        gotoLine(totalLines);
        break;

      // Page movement
      case "d":
        if (shift) {
          movePage("down"); // Ctrl-d equivalent
        }
        break;
      case "u":
        if (shift) {
          movePage("up"); // Ctrl-u equivalent
        }
        break;

      // Search
      case "/":
        setVimState(prev => ({ ...prev, mode: "search", searchBuffer: "", searchForward: true }));
        break;
      case "?":
        setVimState(prev => ({ ...prev, mode: "search", searchBuffer: "", searchForward: false }));
        break;
      case "n":
        if (vimState.lastSearch) {
          onSearch?.(vimState.lastSearch.query, vimState.lastSearch.forward);
        }
        break;
      case "N":
        if (vimState.lastSearch) {
          onSearch?.(vimState.lastSearch.query, !vimState.lastSearch.forward);
        }
        break;

      // Command mode
      case ":":
        setVimState(prev => ({ ...prev, mode: "command", commandBuffer: "" }));
        break;

      // Marks
      case "m":
        // Next key will be the mark name - handled in keydown
        break;
      case "'":
        // Next key will be the mark name - handled in keydown
        break;

      // Numbers for count prefix
      case "0":
      case "1":
      case "2":
      case "3":
      case "4":
      case "5":
      case "6":
      case "7":
      case "8":
      case "9":
        if (key !== "0" || pendingCountRef.current !== "") {
          pendingCountRef.current += key;
        }
        break;

      // Default: clear pending count
      default:
        pendingCountRef.current = "";
        break;
    }
  }, [
    moveRelative,
    movePage,
    gotoLine,
    totalLines,
    onSearch,
    vimState.lastSearch,
  ]);

  const handleSearchMode = useCallback((key: string) => {
    switch (key) {
      case "Enter":
        if (vimState.searchBuffer.trim()) {
          setVimState(prev => ({
            ...prev,
            mode: "normal",
            lastSearch: { query: prev.searchBuffer.trim(), forward: prev.searchForward },
          }));
          onSearch?.(vimState.searchBuffer.trim(), vimState.searchForward);
        } else {
          setVimState(prev => ({ ...prev, mode: "normal" }));
        }
        break;
      case "Escape":
        setVimState(prev => ({ ...prev, mode: "normal", searchBuffer: "" }));
        break;
      case "Backspace":
        setVimState(prev => ({ ...prev, searchBuffer: prev.searchBuffer.slice(0, -1) }));
        break;
      default:
        if (key.length === 1 && !isComposingRef.current) {
          setVimState(prev => ({ ...prev, searchBuffer: prev.searchBuffer + key }));
        }
        break;
    }
  }, [vimState.searchBuffer, vimState.searchForward, onSearch]);

  const handleCommandMode = useCallback((key: string) => {
    switch (key) {
      case "Enter":
        if (vimState.commandBuffer.trim()) {
          onCommand?.(vimState.commandBuffer.trim());
        }
        setVimState(prev => ({ ...prev, mode: "normal", commandBuffer: "" }));
        break;
      case "Escape":
        setVimState(prev => ({ ...prev, mode: "normal", commandBuffer: "" }));
        break;
      case "Backspace":
        setVimState(prev => ({ ...prev, commandBuffer: prev.commandBuffer.slice(0, -1) }));
        break;
      default:
        if (key.length === 1 && !isComposingRef.current) {
          setVimState(prev => ({ ...prev, commandBuffer: prev.commandBuffer + key }));
        }
        break    }
  }, [vimState.commandBuffer, onCommand]);

  const handleMarkSet = useCallback((mark: string) => {
    onMarkSet?.(mark, currentLine);
    setVimState(prev => ({ ...prev, marks: { ...prev.marks, [mark]: currentLine } }));
  }, [currentLine, onMarkSet]);

  const handleMarkJump = useCallback((mark: string) => {
    const line = onMarkJump?.(mark) ?? vimState.marks[mark] ?? null;
    if (line !== null) {
      gotoLine(line);
    }
  }, [vimState.marks, onMarkJump, gotoLine]);

  const handleCompositionStart = useCallback(() => {
    isComposingRef.current = true;
  }, []);

  const handleCompositionEnd = useCallback(() => {
    isComposingRef.current = false;
  }, []);

  const handleKeyDown = useCallback((e: KeyboardEvent) => {
    if (!enabled) return;

    // Ignore if typing in input/textarea
    const target = e.target as HTMLElement;
    if (target.tagName === "INPUT" || target.tagName === "TEXTAREA" || target.isContentEditable) {
      // Except for Escape to exit vim modes
      if (e.key === "Escape" && vimState.mode !== "normal") {
        e.preventDefault();
        if (vimState.mode === "search") {
          setVimState(prev => ({ ...prev, mode: "normal", searchBuffer: "" }));
        } else if (vimState.mode === "command") {
          setVimState(prev => ({ ...prev, mode: "normal", commandBuffer: "" }));
        }
      }
      return;
    }

    // Skip if composing (IME input)
    if (isComposingRef.current) return;

    const key = e.key;
    const shift = e.shiftKey;

    // Handle mark set/jump (m + letter, ' + letter)
    if (vimState.mode === "normal" && pendingCountRef.current === "") {
      if (key.length === 1 && /^[a-z]$/.test(key)) {
        // Check if we're in mark set/jump mode
        // This is simplified - a real implementation would track the 'm' or ''' prefix
      }
    }

    e.preventDefault();

    switch (vimState.mode) {
      case "normal":
        handleNormalMode(key, shift);
        break;
      case "search":
        handleSearchMode(key);
        break;
      case "command":
        handleCommandMode(key);
        break;
    }
  }, [enabled, vimState.mode, handleNormalMode, handleSearchMode, handleCommandMode]);

  // Register global event listeners
  useEffect(() => {
    if (!enabled) return;

    window.addEventListener("keydown", handleKeyDown);
    window.addEventListener("compositionstart", handleCompositionStart);
    window.addEventListener("compositionend", handleCompositionEnd);

    return () => {
      window.removeEventListener("keydown", handleKeyDown);
      window.removeEventListener("compositionstart", handleCompositionStart);
      window.removeEventListener("compositionend", handleCompositionEnd);
    };
  }, [enabled, handleKeyDown, handleCompositionStart, handleCompositionEnd]);

  // Expose vim state for UI indicators
  return {
    ...vimState,
    pendingCount: pendingCountRef.current,
    gotoLine,
    moveRelative,
    movePage,
    setMark: handleMarkSet,
    jumpToMark: handleMarkJump,
  };
}

// Helper to create default commands for the command palette
export function createDefaultVimCommands(
  actions: {
    gotoLine: (line: number) => void;
    setFilter: (filter: string) => void;
    setTheme: (theme: string) => void;
    exportData: (format: "csv" | "json" | "text") => void;
    toggleTailing: () => void;
  }
): Array<{ id: string; label: string; description: string; category: string; keywords: string[]; action: () => void; shortcut?: string }> {
  return [
    {
      id: "goto-line",
      label: "Go to Line",
      description: "Jump to a specific line number",
      category: "Navigation",
      keywords: ["goto", "line", "jump", "number"],
      action: () => {
        const line = prompt("Enter line number:");
        if (line) actions.gotoLine(parseInt(line, 10));
      },
      shortcut: ":",
    },
    {
      id: "filter-error",
      label: "Filter: Errors Only",
      description: "Show only error level logs",
      category: "Filter",
      keywords: ["filter", "error", "errors", "level"],
      action: () => actions.setFilter("level:error"),
      shortcut: "filter: error",
    },
    {
      id: "filter-warn",
      label: "Filter: Warnings & Errors",
      description: "Show warnings and errors",
      category: "Filter",
      keywords: ["filter", "warn", "warning", "level"],
      action: () => actions.setFilter("level:warn level:error"),
      shortcut: "filter: warn",
    },
    {
      id: "filter-clear",
      label: "Clear Filter",
      description: "Remove all filters",
      category: "Filter",
      keywords: ["filter", "clear", "remove", "reset"],
      action: () => actions.setFilter(""),
      shortcut: "filter: clear",
    },
    {
      id: "theme-dark",
      label: "Theme: Dark",
      description: "Switch to dark theme",
      category: "Theme",
      keywords: ["theme", "dark", "mode"],
      action: () => actions.setTheme("dark"),
      shortcut: "theme: dark",
    },
    {
      id: "theme-light",
      label: "Theme: Light",
      description: "Switch to light theme",
      category: "Theme",
      keywords: ["theme", "light", "mode"],
      action: () => actions.setTheme("light"),
      shortcut: "theme: light",
    },
    {
      id: "theme-high-contrast",
      label: "Theme: High Contrast",
      description: "Switch to high contrast theme",
      category: "Theme",
      keywords: ["theme", "high", "contrast", "accessibility"],
      action: () => actions.setTheme("high-contrast"),
      shortcut: "theme: high-contrast",
    },
    {
      id: "export-csv",
      label: "Export: CSV",
      description: "Export filtered logs as CSV",
      category: "Export",
      keywords: ["export", "csv", "download", "save"],
      action: () => actions.exportData("csv"),
      shortcut: "export: csv",
    },
    {
      id: "export-json",
      label: "Export: JSON",
      description: "Export filtered logs as JSON",
      category: "Export",
      keywords: ["export", "json", "download", "save"],
      action: () => actions.exportData("json"),
      shortcut: "export: json",
    },
    {
      id: "export-text",
      label: "Export: Text",
      description: "Export filtered logs as plain text",
      category: "Export",
      keywords: ["export", "text", "download", "save"],
      action: () => actions.exportData("text"),
      shortcut: "export: text",
    },
    {
      id: "toggle-tailing",
      label: "Toggle Live Tail",
      description: "Start/stop following new log lines",
      category: "View",
      keywords: ["tail", "live", "follow", "toggle"],
      action: actions.toggleTailing,
      shortcut: "T",
    },
  ];
}