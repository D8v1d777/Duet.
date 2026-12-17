//! Tantivy index management for persistent search.

use crate::pipeline::indexer::{LogSchema, TantivyIndexer};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Manages Tantivy indexes for multiple sources.
pub struct TantivyManager {
    base_path: std::path::PathBuf,
    indexes: Arc<Mutex<std::collections::HashMap<usize, Arc<Mutex<TantivyIndexer>>>>>,
    batch_size: usize,
}

impl TantivyManager {
    pub fn new<P: AsRef<Path>>(base_path: P, batch_size: usize) -> Self {
        Self {
            base_path: base_path.as_ref().to_path_buf(),
            indexes: Arc::new(Mutex::new(std::collections::HashMap::new())),
            batch_size,
        }
    }

    /// Get or create an index for a source.
    pub fn get_or_create(&self, source_id: usize) -> tantivy::Result<Arc<Mutex<TantivyIndexer>>> {
        let mut indexes = self.indexes.lock().unwrap();
        if let Some(idx) = indexes.get(&source_id) {
            return Ok(idx.clone());
        }

        let index_path = self.base_path.join(format!("source_{}", source_id));
        std::fs::create_dir_all(&index_path)?;

        let indexer = if index_path.exists() && index_path.read_dir()?.next().is_some() {
            TantivyIndexer::open_existing(&index_path, self.batch_size)?
        } else {
            TantivyIndexer::open(&index_path, self.batch_size)?
        };

        let indexer = Arc::new(Mutex::new(indexer));
        indexes.insert(source_id, indexer.clone());
        Ok(indexer)
    }

    /// Remove an index for a source.
    pub fn remove(&self, source_id: usize) {
        let mut indexes = self.indexes.lock().unwrap();
        indexes.remove(&source_id);
        // Optionally delete the index directory
        let index_path = self.base_path.join(format!("source_{}", source_id));
        let _ = std::fs::remove_dir_all(&index_path);
    }

    /// Flush all indexes.
    pub fn flush_all(&self) -> tantivy::Result<()> {
        let indexes = self.indexes.lock().unwrap();
        for indexer in indexes.values() {
            indexer.lock().unwrap().flush()?;
        }
        Ok(())
    }

    /// Get statistics for all indexes.
    pub fn stats(&self) -> std::collections::HashMap<usize, crate::pipeline::indexer::IndexStats> {
        let indexes = self.indexes.lock().unwrap();
        let mut stats = std::collections::HashMap::new();
        for (id, indexer) in indexes.iter() {
            if let Ok(s) = indexer.lock().unwrap().stats() {
                stats.insert(*id, s);
            }
        }
        stats
    }
}