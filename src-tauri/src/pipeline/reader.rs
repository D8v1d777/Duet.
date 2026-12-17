//! Memory-mapped file reader with chunked streaming.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::os::windows::fs::FileExt;
use std::path::Path;
use std::sync::Arc;
use memmap2::{Mmap, MmapOptions};

/// Configuration for the mmap reader.
#[derive(Debug, Clone)]
pub struct ReaderConfig {
    /// Chunk size for streaming reads (default: 64KB)
    pub chunk_size: usize,
    /// Whether to use sequential access hint (madvise)
    pub sequential: bool,
}

impl Default for ReaderConfig {
    fn default() -> Self {
        Self {
            chunk_size: 64 * 1024,
            sequential: true,
        }
    }
}

/// Memory-mapped file reader for zero-copy access.
#[derive(Debug)]
pub struct MmapReader {
    mmap: Mmap,
    file: File,
    path: std::path::PathBuf,
    config: ReaderConfig,
    file_size: u64,
}

impl MmapReader {
    /// Open a file for memory-mapped reading.
    pub fn open<P: AsRef<Path>>(path: P, config: ReaderConfig) -> io::Result<Self> {
        let path = path.as_ref().to_path_buf();
        let file = File::open(&path)?;

        // On Windows, we need to open with FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE
        // to allow other processes to write to the file while we're reading it.
        // This is handled by the File::open on Windows with appropriate sharing mode.

        let file_size = file.metadata()?.len();
        let mut mmap = unsafe { MmapOptions::new().map(&file)? };

        // Advise kernel about access pattern
        if config.sequential {
            #[cfg(unix)]
            {
                use std::os::unix::io::AsRawFd;
                unsafe {
                    libc::madvise(
                        mmap.as_mut_ptr() as *mut libc::c_void,
                        mmap.len(),
                        libc::MADV_SEQUENTIAL,
                    );
                }
            }
            #[cfg(windows)]
            {
                // Windows doesn't have madvise, but we can use PrefetchVirtualMemory
                // For now, we'll skip this optimization on Windows
            }
        }

        Ok(Self {
            mmap,
            file,
            path,
            config,
            file_size,
        })
    }

    /// Get the total file size.
    pub fn file_size(&self) -> u64 {
        self.file_size
    }

    /// Get a slice of the file at the given offset and length.
    /// Returns None if the range is out of bounds.
    pub fn slice(&self, offset: u64, len: usize) -> Option<&[u8]> {
        let offset = offset as usize;
        let end = offset.checked_add(len)?;
        if end > self.mmap.len() {
            return None;
        }
        Some(&self.mmap[offset..end])
    }

    /// Read a chunk at the given offset.
    pub fn read_chunk(&self, offset: u64) -> Option<&[u8]> {
        let len = self.config.chunk_size.min((self.file_size - offset) as usize);
        self.slice(offset, len)
    }

    /// Read the last N bytes of the file (for tailing).
    pub fn read_tail(&self, bytes: usize) -> &[u8] {
        let start = self.file_size.saturating_sub(bytes as u64) as usize;
        &self.mmap[start..]
    }

    /// Get the file path.
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Chunked reader for streaming large files without loading everything into memory.
/// Uses a sliding window over the mmap for efficient sequential access.
pub struct ChunkedReader {
    reader: Arc<MmapReader>,
    position: u64,
    chunk_size: usize,
}

impl ChunkedReader {
    pub fn new(reader: Arc<MmapReader>, chunk_size: usize) -> Self {
        Self {
            reader,
            position: 0,
            chunk_size,
        }
    }

    /// Read the next chunk and advance position.
    pub fn next_chunk(&mut self) -> Option<&[u8]> {
        if self.position >= self.reader.file_size() {
            return None;
        }

        let chunk = self.reader.read_chunk(self.position)?;
        self.position += chunk.len() as u64;
        Some(chunk)
    }

    /// Read a chunk at a specific position without advancing.
    pub fn read_at(&self, offset: u64) -> Option<&[u8]> {
        self.reader.read_chunk(offset)
    }

    /// Seek to a specific position.
    pub fn seek(&mut self, pos: u64) {
        self.position = pos.min(self.reader.file_size());
    }

    /// Get current position.
    pub fn position(&self) -> u64 {
        self.position
    }

    /// Reset to beginning.
    pub fn rewind(&mut self) {
        self.position = 0;
    }

    /// Check if at end of file.
    pub fn is_eof(&self) -> bool {
        self.position >= self.reader.file_size()
    }

    /// Get remaining bytes.
    pub fn remaining(&self) -> u64 {
        self.reader.file_size().saturating_sub(self.position)
    }
}

/// File handle for tracking open files.
#[derive(Debug, Clone)]
pub struct FileHandle {
    pub id: usize,
    pub path: std::path::PathBuf,
    pub reader: Arc<MmapReader>,
}

impl FileHandle {
    pub fn new(id: usize, path: std::path::PathBuf, reader: Arc<MmapReader>) -> Self {
        Self { id, path, reader }
    }
}