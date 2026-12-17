//! Ring buffer for live log tailing with fixed capacity.

use crate::models::log_line::UnifiedLogLine;
use std::sync::{Arc, Mutex};
use std::collections::VecDeque;

/// Ring buffer with fixed capacity that drops oldest entries on overflow.
pub struct RingBuffer<'a> {
    buffer: VecDeque<UnifiedLogLine<'a>>,
    capacity: usize,
    dropped_count: u64,
}

impl<'a> RingBuffer<'a> {
    /// Create a new ring buffer with the given capacity.
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            dropped_count: 0,
        }
    }

    /// Push a new line to the buffer. Returns the dropped line if buffer was full.
    pub fn push(&mut self, line: UnifiedLogLine<'a>) -> Option<UnifiedLogLine<'a>> {
        if self.buffer.len() >= self.capacity {
            self.dropped_count += 1;
            self.buffer.pop_front()
        } else {
            None
        };
        self.buffer.push_back(line);
        None
    }

    /// Push multiple lines efficiently.
    pub fn extend(&mut self, lines: impl IntoIterator<Item = UnifiedLogLine<'a>>) -> u64 {
        let mut dropped = 0;
        for line in lines {
            if self.buffer.len() >= self.capacity {
                dropped += 1;
                self.buffer.pop_front();
            }
            self.buffer.push_back(line);
        }
        self.dropped_count += dropped;
        dropped
    }

    /// Get a slice of the buffer as a vector.
    pub fn to_vec(&self) -> Vec<&UnifiedLogLine<'a>> {
        self.buffer.iter().collect()
    }

    /// Get lines in a range (for pagination/virtualization).
    pub fn range(&self, start: usize, end: usize) -> Vec<&UnifiedLogLine<'a>> {
        let start = start.min(self.buffer.len());
        let end = end.min(self.buffer.len());
        self.buffer.range(start..end).collect()
    }

    /// Get the last N lines.
    pub fn tail(&self, n: usize) -> Vec<&UnifiedLogLine<'a>> {
        let start = self.buffer.len().saturating_sub(n);
        self.buffer.range(start..).collect()
    }

    /// Get the current length.
    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Check if buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    /// Get the capacity.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Get the number of dropped lines.
    pub fn dropped_count(&self) -> u64 {
        self.dropped_count
    }

    /// Clear the buffer.
    pub fn clear(&mut self) {
        self.buffer.clear();
        self.dropped_count = 0;
    }

    /// Get an iterator over the buffer.
    pub fn iter(&self) -> impl Iterator<Item = &UnifiedLogLine<'a>> {
        self.buffer.iter()
    }
}

/// Thread-safe ring buffer for concurrent access.
pub struct ThreadSafeRingBuffer<'a> {
    inner: Arc<Mutex<RingBuffer<'a>>>,
}

impl<'a> ThreadSafeRingBuffer<'a> {
    pub fn new(capacity: usize) -> Self {
        Self {
            inner: Arc::new(Mutex::new(RingBuffer::new(capacity))),
        }
    }

    pub fn push(&self, line: UnifiedLogLine<'a>) -> Option<UnifiedLogLine<'a>> {
        self.inner.lock().unwrap().push(line)
    }

    pub fn extend(&self, lines: impl IntoIterator<Item = UnifiedLogLine<'a>> + Send) -> u64 {
        self.inner.lock().unwrap().extend(lines)
    }

    pub fn to_vec(&self) -> Vec<UnifiedLogLine<'a>> {
        self.inner.lock().unwrap().to_vec().into_iter().cloned().collect()
    }

    pub fn range(&self, start: usize, end: usize) -> Vec<UnifiedLogLine<'a>> {
        self.inner.lock().unwrap().range(start, end).into_iter().cloned().collect()
    }

    pub fn tail(&self, n: usize) -> Vec<UnifiedLogLine<'a>> {
        self.inner.lock().unwrap().tail(n).into_iter().cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.inner.lock().unwrap().len()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.lock().unwrap().is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.inner.lock().unwrap().capacity()
    }

    pub fn dropped_count(&self) -> u64 {
        self.inner.lock().unwrap().dropped_count()
    }

    pub fn clear(&self) {
        self.inner.lock().unwrap().clear()
    }

    /// Clone the Arc for sharing across threads.
    pub fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}

/// Owned version of ring buffer for long-term storage (converts borrowed lines to owned).
pub struct OwnedRingBuffer {
    buffer: VecDeque<crate::models::log_line::LogLine>,
    capacity: usize,
    dropped_count: u64,
}

impl OwnedRingBuffer {
    pub fn new(capacity: usize) -> Self {
        Self {
            buffer: VecDeque::with_capacity(capacity),
            capacity,
            dropped_count: 0,
        }
    }

    pub fn push(&mut self, line: crate::models::log_line::LogLine) {
        if self.buffer.len() >= self.capacity {
            self.dropped_count += 1;
            self.buffer.pop_front();
        }
        self.buffer.push_back(line);
    }

    pub fn extend(&mut self, lines: impl IntoIterator<Item = crate::models::log_line::LogLine>) -> u64 {
        let mut dropped = 0;
        for line in lines {
            if self.buffer.len() >= self.capacity {
                dropped += 1;
                self.buffer.pop_front();
            }
            self.buffer.push_back(line);
        }
        self.dropped_count += dropped;
        dropped
    }

    pub fn to_vec(&self) -> Vec<crate::models::log_line::LogLine> {
        self.buffer.iter().cloned().collect()
    }

    pub fn range(&self, start: usize, end: usize) -> Vec<crate::models::log_line::LogLine> {
        let start = start.min(self.buffer.len());
        let end = end.min(self.buffer.len());
        self.buffer.range(start..end).cloned().collect()
    }

    pub fn tail(&self, n: usize) -> Vec<crate::models::log_line::LogLine> {
        let start = self.buffer.len().saturating_sub(n);
        self.buffer.range(start..).cloned().collect()
    }

    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn dropped_count(&self) -> u64 {
        self.dropped_count
    }

    pub fn clear(&mut self) {
        self.buffer.clear();
        self.dropped_count = 0;
    }

    /// Get an iterator over the buffer.
    pub fn iter(&self) -> impl Iterator<Item = &crate::models::log_line::LogLine> {
        self.buffer.iter()
    }
}