//! Core data pipeline: watcher -> reader -> parser -> normalizer -> buffer/index.

pub mod buffer;
pub mod filter;
pub mod indexer;
pub mod normalizer;
pub mod parser;
pub mod reader;
pub mod watcher;

use crate::models::filter::FilterExpr;
use crate::models::log_line::{LogFormat, LogLine, LogSource, UnifiedLogLine};
use crate::pipeline::buffer::{OwnedRingBuffer, RingBuffer, ThreadSafeRingBuffer};
use crate::pipeline::filter::{evaluate_filter, filter_lines};
use crate::pipeline::indexer::TantivyIndexer;
use crate::pipeline::normalizer::LineNormalizer;
use crate::pipeline::parser::{LogParser, ParserRegistry};
use crate::pipeline::reader::{ChunkedReader, FileHandle, MmapReader, ReaderConfig};
use crate::pipeline::watcher::{LogWatcher, ManagedWatcher, WatchEvent};
use log;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::thread;

/// Pipeline configuration.
#[derive(Debug, Clone)]
pub struct PipelineConfig {
    pub reader: ReaderConfig,
    pub ring_buffer_capacity: usize,
    pub index_batch_size: usize,
    pub index_path: std::path::PathBuf,
}

impl Default for PipelineConfig {
    fn default() -> Self {
        Self {
            reader: ReaderConfig::default(),
            ring_buffer_capacity: 10_000,
            index_batch_size: 1000,
            index_path: std::path::PathBuf::from("./index"),
        }
    }
}

/// Source state for a single log file.
pub struct SourceState {
    pub source: LogSource,
    pub handle: FileHandle,
    pub reader: ChunkedReader,
    pub buffer: ThreadSafeRingBuffer<'static>, // 'static because we own the lines
    pub owned_buffer: OwnedRingBuffer,
    pub indexer: Option<TantivyIndexer>,
    pub parser: Box<dyn LogParser>,
    pub normalizer: LineNormalizer,
    pub line_number: u64,
    pub byte_offset: u64,
    /// Current filter expression for this source.
    pub filter: Option<FilterExpr>,
}

impl SourceState {
    /// Process new data from the file.
    pub fn process_new_data(&mut self) -> Vec<LogLine> {
        let mut new_lines = Vec::new();

        // Read new chunks
        while let Some(chunk) = self.reader.next_chunk() {
            // Parse chunk
            let parsed = self.parser.parse_chunk(chunk, &mut self.line_number, self.source.id);

            // Normalize
            let normalized = self.normalizer.normalize_batch(parsed);

            // Convert to owned and add to buffers
            let owned: Vec<LogLine> = normalized.into_iter().map(Into::into).collect();

            // Add to ring buffers
            self.owned_buffer.extend(owned.clone());
            // For thread-safe buffer, we'd need to convert lifetime - simplified here

            // Add to index
            if let Some(ref indexer) = self.indexer {
                if let Err(e) = indexer.add_lines(&owned) {
                    log::warn!("Failed to index lines: {}", e);
                }
            }

            new_lines.extend(owned);
        }

        // Update source metadata
        self.source.line_count = self.owned_buffer.len() as u64;

        new_lines
    }

    /// Get lines for virtualization (range query) with filter applied.
    pub fn get_lines(&self, start: usize, end: usize) -> Vec<LogLine> {
        let lines = self.owned_buffer.range(start, end);
        filter_lines(lines, self.filter.as_ref())
    }

    /// Get total line count (filtered).
    pub fn line_count(&self) -> usize {
        if let Some(ref filter) = self.filter {
            self.owned_buffer.iter().filter(|line| evaluate_filter(line, filter)).count()
        } else {
            self.owned_buffer.len()
        }
    }

    /// Get tail lines with filter applied.
    pub fn tail(&self, n: usize) -> Vec<LogLine> {
        let lines = self.owned_buffer.tail(n);
        filter_lines(lines, self.filter.as_ref())
    }

    /// Set the filter for this source.
    pub fn set_filter(&mut self, filter: Option<FilterExpr>) {
        self.filter = filter;
    }

    /// Get the current filter.
    pub fn get_filter(&self) -> Option<&FilterExpr> {
        self.filter.as_ref()
    }
}

/// Pipeline manager for multiple sources.
pub struct PipelineManager {
    sources: Arc<Mutex<std::collections::HashMap<usize, SourceState>>>,
    config: PipelineConfig,
    parser_registry: ParserRegistry,
    next_source_id: Arc<Mutex<usize>>,
    watcher: Option<ManagedWatcher>,
}

impl PipelineManager {
    pub fn new(config: PipelineConfig) -> notify::Result<Self> {
        let parser_registry = ParserRegistry::new();
        let watcher = ManagedWatcher::new(|source_id, event| {
            // This will be called from the watcher thread
            // We'd typically send this to a channel for the main thread to process
            log::debug!("Watcher event for source {}: {:?}", source_id, event);
        })?;

        Ok(Self {
            sources: Arc::new(Mutex::new(std::collections::HashMap::new())),
            config,
            parser_registry,
            next_source_id: Arc::new(Mutex::new(1)),
            watcher: Some(watcher),
        })
    }

    /// Open a log file and add it as a source.
    pub fn open_file<P: AsRef<Path>>(&mut self, path: P, format: Option<LogFormat>) -> Result<LogSource, String> {
        let path = path.as_ref().to_path_buf();
        let source_id = {
            let mut id = self.next_source_id.lock().unwrap();
            let current = *id;
            *id += 1;
            current
        };

        // Open file with mmap
        let reader = MmapReader::open(&path, self.config.reader.clone())
            .map_err(|e| format!("Failed to open file: {}", e))?;
        let reader = Arc::new(reader);

        // Determine format
        let format = if let Some(fmt) = format {
            fmt
        } else {
            // Auto-detect from first chunk
            let sample = reader.read_chunk(0).unwrap_or(&[]);
            self.parser_registry
                .detect_format(sample)
                .map(|p| p.format())
                .unwrap_or(LogFormat::Plain)
        };

        let parser = self.parser_registry
            .get_parser(format)
            .ok_or_else(|| format!("No parser for format: {:?}", format))?;

        // Create source state
        let source = LogSource {
            id: source_id,
            path: path.to_string_lossy().to_string(),
            name: path.file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| path.to_string_lossy().to_string()),
            line_count: 0,
            is_tailing: true,
            format,
        };

        let chunked_reader = ChunkedReader::new(reader.clone(), self.config.reader.chunk_size);
        let owned_buffer = OwnedRingBuffer::new(self.config.ring_buffer_capacity);

        // Open indexer
        let index_path = self.config.index_path.join(format!("source_{}", source_id));
        std::fs::create_dir_all(&index_path).map_err(|e| format!("Failed to create index dir: {}", e))?;
        let indexer = TantivyIndexer::open(&index_path, self.config.index_batch_size)
            .map_err(|e| format!("Failed to create index: {}", e))?;

        let state = SourceState {
            source: source.clone(),
            handle: FileHandle::new(source_id, path.clone(), reader.clone()),
            reader: chunked_reader,
            buffer: ThreadSafeRingBuffer::new(self.config.ring_buffer_capacity),
            owned_buffer,
            indexer: Some(indexer),
            parser: parser.box_clone(),
            normalizer: LineNormalizer::new(),
            line_number: 1,
            byte_offset: 0,
            filter: None,
        };

        // Start watching for changes
        if let Some(ref mut watcher) = self.watcher {
            if let Err(e) = watcher.watch_file(&path, source_id) {
                log::warn!("Failed to watch file: {}", e);
            }
        }

        // Process initial data
        let mut state = state;
        state.process_new_data();

        self.sources.lock().unwrap().insert(source_id, state);

        Ok(source)
    }

    /// Get a source by ID.
    pub fn get_source(&self, source_id: usize) -> Option<LogSource> {
        self.sources.lock().unwrap().get(&source_id).map(|s| s.source.clone())
    }

    /// Get lines from a source for virtualization.
    pub fn get_lines(&self, source_id: usize, start: usize, end: usize) -> Vec<LogLine> {
        self.sources.lock().unwrap()
            .get(&source_id)
            .map(|s| s.get_lines(start, end))
            .unwrap_or_default()
    }

    /// Get tail lines from a source.
    pub fn tail(&self, source_id: usize, n: usize) -> Vec<LogLine> {
        self.sources.lock().unwrap()
            .get(&source_id)
            .map(|s| s.tail(n))
            .unwrap_or_default()
    }

    /// Process new data for all tailing sources.
    pub fn process_all(&self) -> Vec<(usize, Vec<LogLine>)> {
        let mut results = Vec::new();
        let mut sources = self.sources.lock().unwrap();

        for (id, state) in sources.iter_mut() {
            if state.source.is_tailing {
                let new_lines = state.process_new_data();
                if !new_lines.is_empty() {
                    results.push((*id, new_lines));
                }
            }
        }
        results
    }

    /// Search within a source.
    pub fn search(&self, source_id: usize, query: &str, limit: usize) -> Vec<(LogLine, f32)> {
        self.sources.lock().unwrap()
            .get(&source_id)
            .and_then(|s| s.indexer.as_ref())
            .map(|idx| idx.search(query, limit, Some(source_id)).unwrap_or_default())
            .unwrap_or_default()
    }

    /// Apply a filter to a source.
    pub fn apply_filter(&self, source_id: usize, filter: Option<FilterExpr>) -> Result<(), String> {
        self.sources.lock().unwrap()
            .get_mut(&source_id)
            .map(|s| s.set_filter(filter))
            .ok_or_else(|| format!("Source {} not found", source_id))
    }

    /// Get the current filter for a source.
    pub fn get_filter(&self, source_id: usize) -> Option<FilterExpr> {
        self.sources.lock().unwrap()
            .get(&source_id)
            .and_then(|s| s.get_filter().cloned())
    }

    /// Get filtered line count for a source.
    pub fn filtered_line_count(&self, source_id: usize) -> usize {
        self.sources.lock().unwrap()
            .get(&source_id)
            .map(|s| s.line_count())
            .unwrap_or(0)
    }

    /// Close a source.
    pub fn close_source(&mut self, source_id: usize) {
        if let Some(mut state) = self.sources.lock().unwrap().remove(&source_id) {
            state.source.is_tailing = false;
            if let Some(ref mut watcher) = self.watcher {
                let _ = watcher.unwatch_file(&state.source.path);
            }
            // Flush index
            if let Some(ref indexer) = state.indexer {
                let _ = indexer.flush();
            }
        }
    }

    /// List all sources.
    pub fn list_sources(&self) -> Vec<LogSource> {
        self.sources.lock().unwrap().values().map(|s| s.source.clone()).collect()
    }
}