import { useRef, useEffect, useCallback, useState } from "react";
import { useVirtualizer } from "@tanstack/react-virtual";
import { LogLine } from "./LogLine";
import type { LogLine as LogLineType } from "../types/ipc";

interface LogViewProps {
  lines: LogLineType[];
  searchQuery: string;
  density: "comfortable" | "compact" | "dense";
  isLoading: boolean;
  onLineClick?: (lineNumber: number) => void;
  onLineDoubleClick?: (lineNumber: number) => void;
  selectedLine?: number;
  onScrollToLine?: (scrollFn: (lineNumber: number) => void) => void;
}

const LINE_HEIGHTS = {
  comfortable: 28,
  compact: 22,
  dense: 18,
} as const;

const OVERSCAN = 50;

export function LogView({
  lines,
  searchQuery,
  density,
  isLoading,
  onLineClick,
  onLineDoubleClick,
  selectedLine,
  onScrollToLine,
}: LogViewProps) {
  const parentRef = useRef<HTMLDivElement>(null);
  const scrollContainerRef = useRef<HTMLDivElement>(null);
  const lineHeight = LINE_HEIGHTS[density];

  // Create virtualizer with proper typing
  const virtualizer = useVirtualizer<HTMLDivElement, Element, number>({
    count: lines.length,
    getScrollElement: () => scrollContainerRef.current,
    estimateSize: () => lineHeight,
    overscan: OVERSCAN,
    paddingStart: 0,
    paddingEnd: 0,
    initialRect: { width: 0, height: 0 },
    scrollMargin: 0,
    horizontal: false,
    measureElement: (element: Element | null) => {
      if (!element) return 0;
      return element.getBoundingClientRect().height;
    },
  });

  // Scroll to specific line
  const scrollToLine = useCallback(
    (lineNumber: number) => {
      const index = lines.findIndex((l) => l.lineNumber === lineNumber);
      if (index >= 0) {
        virtualizer.scrollToIndex(index, { align: "center" });
      }
    },
    [lines, virtualizer]
  );

  // Expose scrollToLine to parent
  useEffect(() => {
    if (onScrollToLine) {
      onScrollToLine(scrollToLine);
    }
  }, [onScrollToLine, scrollToLine]);

  // Handle keyboard navigation
  useEffect(() => {
    const container = scrollContainerRef.current;
    if (!container) return;

    const handleKeyDown = (e: KeyboardEvent) => {
      const currentIndex = virtualizer.getVirtualItems()[0]?.index ?? 0;

      switch (e.key) {
        case "ArrowDown":
          e.preventDefault();
          virtualizer.scrollToIndex(Math.min(currentIndex + 1, lines.length - 1));
          break;
        case "ArrowUp":
          e.preventDefault();
          virtualizer.scrollToIndex(Math.max(currentIndex - 1, 0));
          break;
        case "PageDown":
          e.preventDefault();
          virtualizer.scrollToIndex(Math.min(currentIndex + 50, lines.length - 1));
          break;
        case "PageUp":
          e.preventDefault();
          virtualizer.scrollToIndex(Math.max(currentIndex - 50, 0));
          break;
        case "Home":
          e.preventDefault();
          virtualizer.scrollToIndex(0);
          break;
        case "End":
          e.preventDefault();
          virtualizer.scrollToIndex(lines.length - 1);
          break;
      }
    };

    container.addEventListener("keydown", handleKeyDown);
    return () => container.removeEventListener("keydown", handleKeyDown);
  }, [lines.length, virtualizer]);

  // Auto-scroll to selected line
  useEffect(() => {
    if (selectedLine !== undefined && selectedLine !== null) {
      const index = lines.findIndex((l) => l.lineNumber === selectedLine);
      if (index >= 0) {
        virtualizer.scrollToIndex(index, { align: "center" });
      }
    }
  }, [selectedLine, lines, virtualizer]);

  // Handle new lines being added (tail mode) - auto-scroll to bottom if at bottom
  const [isAtBottom, setIsAtBottom] = useState(true);

  useEffect(() => {
    if (!scrollContainerRef.current) return;

    const container = scrollContainerRef.current;
    const handleScroll = () => {
      const { scrollTop, scrollHeight, clientHeight } = container;
      const threshold = 100; // pixels from bottom
      setIsAtBottom(scrollHeight - scrollTop - clientHeight < threshold);
    };

    container.addEventListener("scroll", handleScroll, { passive: true });
    handleScroll();
    return () => container.removeEventListener("scroll", handleScroll);
  }, []);

  // Auto-scroll to bottom when new lines arrive and user is at bottom
  useEffect(() => {
    if (isAtBottom && scrollContainerRef.current && lines.length > 0) {
      // Use requestAnimationFrame to ensure DOM is updated
      requestAnimationFrame(() => {
        if (scrollContainerRef.current) {
          scrollContainerRef.current.scrollTop = scrollContainerRef.current.scrollHeight;
        }
      });
    }
  }, [lines.length, isAtBottom]);

  const virtualRows = virtualizer.getVirtualItems();

  return (
    <div
      ref={parentRef}
      className="h-full w-full flex flex-col"
      style={{ fontFamily: "var(--font-mono)" }}
    >
      {isLoading && (
        <div className="flex items-center justify-center px-4 py-8 border-b border-[var(--color-border)] bg-[var(--color-bg-elevated)] shrink-0">
          <div className="flex items-center gap-3">
            <div className="w-5 h-5 border-2 border-[var(--color-accent)] border-t-transparent rounded-full animate-spin" />
            <span className="text-sm text-[var(--color-fg-muted)]">Loading log lines...</span>
          </div>
        </div>
      )}

      <div
        ref={scrollContainerRef}
        className="flex-1 overflow-auto relative"
        tabIndex={0}
        role="listbox"
        aria-label="Log lines"
      >
        <div
          style={{
            height: `${virtualizer.getTotalSize()}px`,
            width: "100%",
            position: "relative",
          }}
        >
          {lines.length === 0 && !isLoading && (
            <div
              className="flex items-center justify-center h-[300px] text-[var(--color-fg-muted)]"
              style={{ width: "100%" }}
            >
              <div className="text-center">
                <svg className="w-12 h-12 mx-auto mb-3 opacity-30" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={1.5} d="M9 17v-2m3 2v-4m3 4v-6m2 10H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
                </svg>
                <p className="text-lg">{searchQuery ? "No matching lines" : "No log lines yet"}</p>
                {searchQuery && (
                  <p className="text-sm mt-1">Try adjusting your search query</p>
                )}
              </div>
            </div>
          )}

          {virtualRows.map((virtualRow) => (
            <div
              key={virtualRow.index}
              style={{
                position: "absolute",
                top: `${virtualRow.start}px`,
                left: 0,
                right: 0,
                height: `${virtualRow.size}px`,
              }}
            >
              <LogLine
                line={lines[virtualRow.index]}
                searchQuery={searchQuery}
                isSelected={selectedLine === lines[virtualRow.index].lineNumber}
                onClick={onLineClick}
                onDoubleClick={onLineDoubleClick}
              />
            </div>
          ))}
        </div>

        {/* Scroll shadow indicator */}
        {virtualizer.scrollElement && (
          <div
            className="pointer-events-none absolute bottom-0 left-0 right-0 h-8 bg-gradient-to-t from-[var(--color-bg)] to-transparent opacity-0 transition-opacity duration-300"
            style={{
              opacity: isAtBottom ? 0 : 1,
            }}
          />
        )}
      </div>

      {/* Virtualizer debug info (development only) */}
      {import.meta.env.DEV && (
        <div className="fixed bottom-4 right-4 p-2 bg-[var(--color-bg-elevated)] border border-[var(--color-border)] rounded-[var(--radius-sm)] text-xs text-[var(--color-fg-muted)] font-mono pointer-events-none z-50">
          <div>Visible: {virtualRows.length} / {lines.length}</div>
          <div>Scroll: {Math.round(virtualizer.scrollElement?.scrollTop ?? 0)}px</div>
          <div>Total: {Math.round(virtualizer.getTotalSize())}px</div>
        </div>
      )}
    </div>
  );
}