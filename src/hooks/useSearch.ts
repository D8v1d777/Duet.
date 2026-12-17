import { useState, useCallback, useRef, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";

export interface SearchResult {
  lineNumber: number;
  score: number;
  snippet: string;
  contextBefore: string[];
  contextAfter: string[];
}

export interface SearchSuggestion {
  text: string;
  type: "Field" | "Value" | "Recent";
}

interface UseSearchOptions {
  sourceId: number | null;
  debounceMs?: number;
  enabled?: boolean;
}

interface UseSearchReturn {
  query: string;
  setQuery: (query: string) => void;
  results: SearchResult[];
  suggestions: SearchSuggestion[];
  isSearching: boolean;
  error: string | null;
  search: (q: string) => Promise<void>;
  clear: () => void;
  goToResult: (lineNumber: number) => void;
  onGoToLine: ((line: number) => void) | null;
  setOnGoToLine: (fn: (line: number) => void) => void;
}

export function useSearch({
  sourceId,
  debounceMs = 150,
  enabled = true,
}: UseSearchOptions): UseSearchReturn {
  const [query, setQuery] = useState("");
  const [results, setResults] = useState<SearchResult[]>([]);
  const [suggestions, setSuggestions] = useState<SearchSuggestion[]>([]);
  const [isSearching, setIsSearching] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [onGoToLine, setOnGoToLine] = useState<((line: number) => void) | null>(null);

  const abortControllerRef = useRef<AbortController | null>(null);
  const debounceTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);
  const recentQueriesRef = useRef<string[]>([]);

  // Load recent queries from localStorage
  useEffect(() => {
    try {
      const saved = localStorage.getItem("logviewer:recent-searches");
      if (saved) {
        recentQueriesRef.current = JSON.parse(saved);
      }
    } catch {
      // Ignore parse errors
    }
  }, []);

  const saveRecentQueries = useCallback((queries: string[]) => {
    try {
      localStorage.setItem("logviewer:recent-searches", JSON.stringify(queries.slice(0, 20)));
    } catch {
      // Ignore storage errors
    }
  }, []);

  const fetchSuggestions = useCallback(async (prefix: string) => {
    if (!sourceId || !prefix || prefix.length < 2) {
      setSuggestions([]);
      return;
    }

    try {
      const results = await invoke<SearchSuggestion[]>("search_suggest", {
        handle_id: sourceId,
        prefix,
      });
      setSuggestions(results);
    } catch (err) {
      console.debug("Failed to fetch suggestions:", err);
    }
  }, [sourceId]);

  const performSearch = useCallback(async (searchQuery: string) => {
    if (!sourceId || !searchQuery.trim()) {
      setResults([]);
      setError(null);
      return;
    }

    // Cancel any in-flight request
    if (abortControllerRef.current) {
      abortControllerRef.current.abort();
    }
    abortControllerRef.current = new AbortController();

    setIsSearching(true);
    setError(null);

    try {
      const searchResults = await invoke<SearchResult[]>("search_query", {
        handle_id: sourceId,
        query: {
          query: searchQuery,
          is_regex: false,
          is_case_sensitive: false,
          fields: null,
          level_filter: null,
          time_range: null,
          limit: 100,
          offset: null,
        },
      });
      setResults(searchResults);

      // Update recent queries
      const filtered = recentQueriesRef.current.filter(q => q !== searchQuery);
      recentQueriesRef.current = [searchQuery, ...filtered].slice(0, 20);
      saveRecentQueries(recentQueriesRef.current);
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err);
      setError(message);
      setResults([]);
    } finally {
      setIsSearching(false);
    }
  }, [sourceId, saveRecentQueries]);

  const debouncedSearch = useCallback((searchQuery: string) => {
    if (debounceTimerRef.current) {
      clearTimeout(debounceTimerRef.current);
    }

    debounceTimerRef.current = setTimeout(() => {
      performSearch(searchQuery);
    }, debounceMs);
  }, [performSearch, debounceMs]);

  const search = useCallback(async (searchQuery: string) => {
    setQuery(searchQuery);
    if (enabled) {
      await performSearch(searchQuery);
    }
  }, [performSearch, enabled]);

  const clear = useCallback(() => {
    setQuery("");
    setResults([]);
    setSuggestions([]);
    setError(null);
    if (debounceTimerRef.current) {
      clearTimeout(debounceTimerRef.current);
    }
    if (abortControllerRef.current) {
      abortControllerRef.current.abort();
    }
  }, []);

  const goToResult = useCallback((lineNumber: number) => {
    onGoToLine?.(lineNumber);
  }, [onGoToLine]);

  // Effect for debounced search and suggestions
  useEffect(() => {
    if (!enabled) return;

    if (query.trim()) {
      debouncedSearch(query);
      fetchSuggestions(query);
    } else {
      setResults([]);
      setSuggestions(
        recentQueriesRef.current.map(q => ({ text: q, type: "Recent" as const }))
      );
    }

    return () => {
      if (debounceTimerRef.current) {
        clearTimeout(debounceTimerRef.current);
      }
    };
  }, [query, enabled, debouncedSearch, fetchSuggestions]);

  // Cleanup on unmount
  useEffect(() => {
    return () => {
      if (abortControllerRef.current) {
        abortControllerRef.current.abort();
      }
      if (debounceTimerRef.current) {
        clearTimeout(debounceTimerRef.current);
      }
    };
  }, []);

  return {
    query,
    setQuery,
    results,
    suggestions,
    isSearching,
    error,
    search,
    clear,
    goToResult,
    onGoToLine,
    setOnGoToLine,
  };
}