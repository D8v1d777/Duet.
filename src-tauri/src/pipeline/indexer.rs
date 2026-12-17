//! Tantivy search indexer for full-text and fielded search.

use crate::models::log_line::LogLine;
use std::path::Path;
use std::sync::Mutex;
use tantivy::{Index, IndexWriter, schema::*, TantivyDocument};
use tantivy::schema::Value as TantivyValue;

/// Schema for the log search index.
pub struct LogSchema {
    pub line_number: Field,
    pub timestamp: Field,
    pub level: Field,
    pub message: Field,
    pub fields: Field, // JSON string of fields
    pub source_id: Field,
    pub schema: Schema,
}

impl LogSchema {
    pub fn new() -> Self {
        let mut schema_builder = Schema::builder();

        let line_number = schema_builder.add_u64_field("line_number", INDEXED | STORED);
        let timestamp = schema_builder.add_text_field("timestamp", TEXT | STORED);
        let level = schema_builder.add_text_field("level", STRING | STORED);
        let message = schema_builder.add_text_field("message", TEXT | STORED);
        let fields = schema_builder.add_text_field("fields", STORED); // Store as JSON string
        let source_id = schema_builder.add_u64_field("source_id", INDEXED | STORED);

        let schema = schema_builder.build();

        Self {
            line_number,
            timestamp,
            level,
            message,
            fields,
            source_id,
            schema,
        }
    }
}

/// Tantivy indexer with batched writes for performance.
pub struct TantivyIndexer {
    index: Index,
    writer: Mutex<IndexWriter>,
    schema: LogSchema,
    batch_size: usize,
    pending_docs: Mutex<Vec<TantivyDocument>>,
}

impl TantivyIndexer {
    /// Create a new indexer at the given path.
    pub fn open<P: AsRef<Path>>(path: P, batch_size: usize) -> tantivy::Result<Self> {
        let schema = LogSchema::new();
        let index = Index::create_in_dir(path, schema.schema.clone())?;
        let writer = index.writer(50_000_000)?; // 50MB heap

        Ok(Self {
            index,
            writer: Mutex::new(writer),
            schema,
            batch_size,
            pending_docs: Mutex::new(Vec::new()),
        })
    }

    /// Open an existing index.
    pub fn open_existing<P: AsRef<Path>>(path: P, batch_size: usize) -> tantivy::Result<Self> {
        let index = Index::open_in_dir(path)?;
        let schema = LogSchema::new();
        let writer = index.writer(50_000_000)?;

        Ok(Self {
            index,
            writer: Mutex::new(writer),
            schema,
            batch_size,
            pending_docs: Mutex::new(Vec::new()),
        })
    }

    /// Add a log line to the index (batched).
    pub fn add_line(&self, line: &LogLine) -> tantivy::Result<()> {
        let mut doc = TantivyDocument::default();
        doc.add_u64(self.schema.line_number, line.line_number);

        if let Some(ref ts) = line.timestamp {
            doc.add_text(self.schema.timestamp, ts);
        }

        if let Some(ref level) = line.level {
            doc.add_text(self.schema.level, level.as_str());
        }

        doc.add_text(self.schema.message, &line.message);

        // Store fields as JSON string
        let fields_json = serde_json::to_string(&line.fields).unwrap_or_default();
        doc.add_text(self.schema.fields, &fields_json);

        doc.add_u64(self.schema.source_id, line.source_id as u64);

        let mut pending = self.pending_docs.lock().unwrap();
        pending.push(doc);

        if pending.len() >= self.batch_size {
            self.flush_pending()?;
        }

        Ok(())
    }

    /// Add multiple lines at once.
    pub fn add_lines(&self, lines: &[LogLine]) -> tantivy::Result<()> {
        for line in lines {
            self.add_line(line)?;
        }
        Ok(())
    }

    /// Flush pending documents to the index.
    pub fn flush(&self) -> tantivy::Result<()> {
        self.flush_pending()?;
        self.writer.lock().unwrap().commit()?;
        Ok(())
    }

    fn flush_pending(&self) -> tantivy::Result<()> {
        let mut pending = self.pending_docs.lock().unwrap();
        if !pending.is_empty() {
            let mut writer = self.writer.lock().unwrap();
            for doc in pending.drain(..) {
                writer.add_document(doc)?;
            }
        }
        Ok(())
    }

    /// Search the index.
    pub fn search(
        &self,
        query: &str,
        limit: usize,
        source_id: Option<usize>,
    ) -> tantivy::Result<Vec<(LogLine, f32)>> {
        self.flush_pending()?;
        self.writer.lock().unwrap().commit()?;

        let reader = self.index.reader_builder().try_into()?;
        let searcher = reader.searcher();

        // Parse query
        let query_parser = tantivy::query::QueryParser::for_index(&self.index, vec![
            self.schema.message,
            self.schema.fields,
            self.schema.level,
            self.schema.timestamp,
        ]);

        let query = query_parser.parse_query(query)?;

        // Add source_id filter if specified
        let final_query: Box<dyn tantivy::query::Query> = if let Some(sid) = source_id {
            let source_query = tantivy::query::TermQuery::new(
                Term::from_field_u64(self.schema.source_id, sid as u64),
                tantivy::schema::IndexRecordOption::Basic,
            );
            Box::new(tantivy::query::BooleanQuery::new(vec![
                (tantivy::query::Occur::Must, query),
                (tantivy::query::Occur::Must, Box::new(source_query)),
            ]))
        } else {
            query
        };

        let top_docs = searcher.search(&final_query, &tantivy::collector::TopDocs::with_limit(limit))?;

        let mut results = Vec::new();
        for (score, doc_address) in top_docs {
            let doc = searcher.doc(doc_address)?;
            let line = self.doc_to_log_line(&doc);
            results.push((line, score));
        }

        Ok(results)
    }

    fn doc_to_log_line(&self, doc: &TantivyDocument) -> LogLine {
        let mut line = LogLine {
            line_number: 0,
            byte_offset: 0,
            timestamp: None,
            level: None,
            message: String::new(),
            fields: Vec::new(),
            source_id: 0,
        };

        for value in doc.get_all(self.schema.line_number) {
            if let Some(v) = value.as_u64() {
                line.line_number = v;
            }
        }

        for value in doc.get_all(self.schema.timestamp) {
            if let Some(v) = value.as_str() {
                line.timestamp = Some(v.to_string());
            }
        }

        for value in doc.get_all(self.schema.level) {
            if let Some(v) = value.as_str() {
                line.level = crate::models::log_line::LogLevel::from_str(v);
            }
        }

        for value in doc.get_all(self.schema.message) {
            if let Some(v) = value.as_str() {
                line.message = v.to_string();
            }
        }

        for value in doc.get_all(self.schema.fields) {
            if let Some(v) = value.as_str() {
                if let Ok(fields) = serde_json::from_str(v) {
                    line.fields = fields;
                }
            }
        }

        for value in doc.get_all(self.schema.source_id) {
            if let Some(v) = value.as_u64() {
                line.source_id = v as usize;
            }
        }

        line
    }

    /// Get index statistics.
    pub fn stats(&self) -> tantivy::Result<IndexStats> {
        let reader = self.index.reader_builder().try_into()?;
        let searcher = reader.searcher();
        let segment_readers = searcher.segment_readers();
        let mut total_docs = 0;
        for seg in segment_readers {
            total_docs += seg.max_doc() as u64;
        }

        Ok(IndexStats {
            total_documents: total_docs,
        })
    }
}

/// Index statistics.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct IndexStats {
    pub total_documents: u64,
}

impl Default for TantivyIndexer {
    fn default() -> Self {
        // This is a placeholder - actual initialization requires a path
        panic!("TantivyIndexer must be initialized with open() or open_existing()")
    }
}