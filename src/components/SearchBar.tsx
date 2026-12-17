import { useState, useRef, useEffect, useCallback, useMemo } from "react";
import { useSearch, SearchResult as HookSearchResult, SearchSuggestion as HookSearchSuggestion } from "../hooks/useSearch";

interface SearchBarProps {
  sourceId: number | null;
  onResultSelect: (lineNumber: number) => void;
  onSearchChange?: (query: string) => void;
  placeholder?: string;
}

export function SearchBar({
  sourceId,
  onResultSelect,
  onSearchChange,
  placeholder = "Search logs (regex supported)...",
}: SearchBarProps) {
  const [showSuggestions, setShowSuggestions] = useState(false);
  const [showResults, setShowResults] = useState(false);
  const [selectedResultIndex, setSelectedResultIndex] = useState(-1);
  const inputRef = useRef<HTMLInputElement>(null);
  const suggestionsRef = useRef<HTMLDivElement>(null);

  const {
    query,
    setQuery,
    results,
    suggestions,
    isSearching,
    error,
    clear,
  } = useSearch({
    sourceId,
    debounceMs: 150,
    enabled: true,
  });

  // Sync external query changes
  useEffect(() => {
    if (onSearchChange) {
      onSearchChange(query);
    }
  }, [query, onSearchChange]);

  // Handle keyboard navigation for results
  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (!showResults || results.length === 0) return;

      switch (e.key) {
        case "ArrowDown":
          e.preventDefault();
          setSelectedResultIndex((prev) =>
            Math.min(prev + 1, results.length - 1)
          );
          break;
        case "ArrowUp":
          e.preventDefault();
          setSelectedResultIndex((prev) => Math.max(prev - 1, 0));
          break;
        case "Enter":
          e.preventDefault();
          if (selectedResultIndex >= 0 && results[selectedResultIndex]) {
            onResultSelect(results[selectedResultIndex].lineNumber);
            setShowResults(false);
            setSelectedResultIndex(-1);
          }
          break;
        case "Escape":
          setShowResults(false);
          setSelectedResultIndex(-1);
          break;
      }
    },
    [showResults, results, selectedResultIndex, onResultSelect]
  );

  // Handle suggestion click
  const handleSuggestionClick = useCallback(
    (suggestion: HookSearchSuggestion) => {
      setQuery(suggestion.text);
      setShowSuggestions(false);
      inputRef.current?.focus();
    },
    [setQuery]
  );

  // Handle result click
  const handleResultClick = useCallback(
    (result: HookSearchResult) => {
      onResultSelect(result.lineNumber);
      setShowResults(false);
      setSelectedResultIndex(-1);
    },
    [onResultSelect]
  );

  // Focus management
  useEffect(() => {
    const handleFocus = () => {
      if (query.trim()) {
        setShowSuggestions(true);
      }
      if (results.length > 0) {
        setShowResults(true);
      }
    };

    const handleBlur = () => {
      // Delay to allow clicks to register
      setTimeout(() => {
        setShowSuggestions(false);
        setShowResults(false);
        setSelectedResultIndex(-1);
      }, 150);
    };

    inputRef.current?.addEventListener("focus", handleFocus);
    inputRef.current?.addEventListener("blur", handleBlur);

    return () => {
      inputRef.current?.removeEventListener("focus", handleFocus);
      inputRef.current?.removeEventListener("blur", handleBlur);
    };
  }, [query, results.length]);

  // Memoize filtered suggestions (combine API suggestions with recent)
  const allSuggestions = useMemo(() => {
    if (!query.trim()) return [];
    const seen = new Set<string>();
    const combined: HookSearchSuggestion[] = [];

    for (const s of suggestions) {
      if (!seen.has(s.text)) {
        seen.add(s.text);
        combined.push(s);
      }
    }

    return combined.slice(0, 10);
  }, [query, suggestions]);

  return (
    <div className="relative">
      {/* Search Input */}
      <div className="relative">
        <svg
          className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-[var(--color-fg-muted)]"
          fill="none"
          stroke="currentColor"
          viewBox="0 0 24 24"
          aria-hidden="true"
        >
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeWidth={2}
            d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
          />
        </svg>
        <input
          ref={inputRef}
          type="text"
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={handleKeyDown}
          placeholder={placeholder}
          className="w-full pl-10 pr-12 py-2 bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-md)] text-[var(--color-fg)] placeholder-[var(--color-fg-subtle)] focus:border-[var(--color-border-focus)] focus:outline-none focus:ring-1 focus:ring-[var(--color-border-focus)] font-mono text-sm"
          aria-label="Search logs"
          aria-autocomplete="list"
          aria-controls="search-suggestions search-results"
          aria-expanded={showSuggestions || showResults}
          autoComplete="off"
          spellCheck={false}
        />
        {isSearching && (
          <div className="absolute right-10 top-1/2 -translate-y-1/2 w-4 h-4 border-2 border-[var(--color-accent)] border-t-transparent rounded-full animate-spin" aria-label="Searching..." />
        )}
        {query && !isSearching && (
          <button
            onClick={clear}
            className="absolute right-3 top-1/2 -translate-y-1/2 p-1 text-[var(--color-fg-muted)] hover:text-[var(--color-fg)] transition-colors"
            aria-label="Clear search"
          >
            <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
              <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        )}
      </div>

      {/* Suggestions Dropdown */}
      {showSuggestions && allSuggestions.length > 0 && (
        <div
          ref={suggestionsRef}
          id="search-suggestions"
          className="absolute top-full left-0 right-0 mt-1 bg-[var(--color-bg-elevated)] border border-[var(--color-border)] rounded-[var(--radius-md)] shadow-[var(--shadow-lg)] z-20 max-h-60 overflow-auto"
          role="listbox"
        >
          {allSuggestions.map((suggestion, index) => (
            <button
              key={`${suggestion.type}-${index}`}
              onClick={() => handleSuggestionClick(suggestion)}
              className="w-full px-3 py-2 text-left text-sm font-mono text-[var(--color-fg)] hover:bg-[var(--color-bg-hover)] transition-colors flex items-center gap-2"
              role="option"
            >
              <span className="px-1.5 py-0.5 text-xs bg-[var(--color-bg)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-[var(--color-fg-subtle)] uppercase tracking-wide">
                {suggestion.type}
              </span>
              <span className="truncate">{suggestion.text}</span>
            </button>
          ))}
        </div>
      )}

      {/* Results Dropdown */}
      {showResults && results.length > 0 && (
        <div
          id="search-results"
          className="absolute top-full left-0 right-0 mt-1 bg-[var(--color-bg-elevated)] border border-[var(--color-border)] rounded-[var(--radius-md)] shadow-[var(--shadow-lg)] z-20 max-h-96 overflow-auto"
          role="listbox"
        >
          <div className="p-2 border-b border-[var(--color-border)] text-xs text-[var(--color-fg-muted)] font-medium">
            {results.length} result{results.length !== 1 ? "s" : ""} {error && `• ${error}`}
          </div>
          {results.map((result, index) => (
            <button
              key={result.lineNumber}
              onClick={() => handleResultClick(result)}
              onMouseEnter={() => setSelectedResultIndex(index)}
              className={`w-full px-3 py-2 text-left text-sm hover:bg-[var(--color-bg-hover)] transition-colors ${
                index === selectedResultIndex ? "bg-[var(--color-bg-hover)]" : ""
              }`}
              role="option"
              aria-selected={index === selectedResultIndex}
            >
              <div className="flex items-start gap-2">
                <span className="text-[var(--color-fg-muted)] font-mono text-[11px] shrink-0">
                  {result.lineNumber.toLocaleString()}
                </span>
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2 mb-1">
                    {result.snippet && (
                      <span className="text-[var(--color-fg-subtle)] text-xs shrink-0 truncate">
                        {result.snippet.slice(0, 50)}
                      </span>
                    )}
                    <span className="text-[var(--color-accent)] text-xs font-medium">
                      {result.score.toFixed(2)}
                    </span>
                  </div>
                  <div className="font-mono text-[var(--color-fg)] truncate">
                    {result.snippet}
                  </div>
                </div>
              </div>
            </button>
          ))}
        </div>
      )}

      {/* No results message */}
      {showResults && results.length === 0 && query.trim() && !isSearching && (
        <div className="absolute top-full left-0 right-0 mt-1 bg-[var(--color-bg-elevated)] border border-[var(--color-border)] rounded-[var(--radius-md)] shadow-[var(--shadow-lg)] z-20 p-4 text-center text-[var(--color-fg-muted)]">
          No results found for "{query}"
        </div>
      )}
    </div>
  );
}

// Re-export types for convenience
export type { MatchSpan } from "../types/ipc";
export type { SearchResult as HookSearchResult, SearchSuggestion as HookSearchSuggestion } from "../hooks/useSearch";