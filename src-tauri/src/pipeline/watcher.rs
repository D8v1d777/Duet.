//! File system watcher for live log tailing.

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Events emitted by the file watcher.
#[derive(Debug, Clone)]
pub enum WatchEvent {
    /// File was modified (appended to)
    Modified { path: std::path::PathBuf },
    /// File was deleted
    Deleted { path: std::path::PathBuf },
    /// File was renamed/moved
    Renamed { from: std::path::PathBuf, to: std::path::PathBuf },
    /// File was created
    Created { path: std::path::PathBuf },
}

/// File watcher for log files.
pub struct LogWatcher {
    watcher: RecommendedWatcher,
    // We keep the watcher alive by holding it
    _handler: Arc<Mutex<Option<Box<dyn Fn(WatchEvent) + Send + Sync>>>>,
}

impl LogWatcher {
    /// Create a new log watcher with the given event handler.
    pub fn new<F>(handler: F) -> notify::Result<Self>
    where
        F: Fn(WatchEvent) + Send + Sync + 'static,
    {
        let handler = Arc::new(Mutex::new(Some(Box::new(handler) as Box<dyn Fn(WatchEvent) + Send + Sync>)));

        let handler_clone = handler.clone();
        let watcher = RecommendedWatcher::new(
            move |res: notify::Result<Event>| {
                if let Ok(event) = res {
                    if let Some(h) = handler_clone.lock().unwrap().as_ref() {
                        if let Some(watch_event) = Self::convert_event(event) {
                            h(watch_event);
                        }
                    }
                }
            },
            Config::default()
                .with_poll_interval(Duration::from_millis(100))
                .with_compare_contents(true),
        )?;

        Ok(Self {
            watcher,
            _handler: handler,
        })
    }

    /// Convert a notify event to our watch event.
    fn convert_event(event: Event) -> Option<WatchEvent> {
        // Filter for relevant events
        let relevant_paths: Vec<_> = event.paths.clone().into_iter().collect();
        if relevant_paths.is_empty() {
            return None;
        }

        match event.kind {
            EventKind::Modify(_) => {
                // File was modified
                Some(WatchEvent::Modified {
                    path: relevant_paths[0].clone(),
                })
            }
            EventKind::Remove(_) => {
                Some(WatchEvent::Deleted {
                    path: relevant_paths[0].clone(),
                })
            }
            EventKind::Create(_) => {
                Some(WatchEvent::Created {
                    path: relevant_paths[0].clone(),
                })
            }
            EventKind::Any => {
                // Check for rename
                if event.paths.len() >= 2 {
                    Some(WatchEvent::Renamed {
                        from: event.paths[0].clone(),
                        to: event.paths[1].clone(),
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Watch a file or directory.
    pub fn watch<P: AsRef<Path>>(&mut self, path: P, recursive: bool) -> notify::Result<()> {
        let mode = if recursive {
            RecursiveMode::Recursive
        } else {
            RecursiveMode::NonRecursive
        };
        self.watcher.watch(path.as_ref(), mode)
    }

    /// Stop watching a path.
    pub fn unwatch<P: AsRef<Path>>(&mut self, path: P) -> notify::Result<()> {
        self.watcher.unwatch(path.as_ref())
    }
}

/// Managed watcher that tracks watched files and handles rotation.
pub struct ManagedWatcher {
    watcher: LogWatcher,
    watched_files: Arc<Mutex<std::collections::HashMap<std::path::PathBuf, usize>>>, // path -> source_id
}

impl ManagedWatcher {
    pub fn new<F>(handler: F) -> notify::Result<Self>
    where
        F: Fn(usize, WatchEvent) + Send + Sync + 'static,
    {
        let watched_files = Arc::new(Mutex::new(std::collections::HashMap::new()));
        let watched_files_clone = watched_files.clone();

        let watcher = LogWatcher::new(move |event| {
            let watched = watched_files_clone.lock().unwrap();
            match &event {
                WatchEvent::Modified { path } => {
                    if let Some(&source_id) = watched.get(path) {
                        handler(source_id, event);
                    }
                }
                WatchEvent::Deleted { path } => {
                    if let Some(&source_id) = watched.get(path) {
                        handler(source_id, event);
                    }
                }
                WatchEvent::Renamed { from, to } => {
                    if let Some(&source_id) = watched.get(from) {
                        handler(source_id, WatchEvent::Renamed {
                            from: from.clone(),
                            to: to.clone(),
                        });
                        // Update tracked path
                        drop(watched);
                        let mut watched = watched_files_clone.lock().unwrap();
                        watched.remove(from);
                        watched.insert(to.clone(), source_id);
                    }
                }
                WatchEvent::Created { path } => {
                    if let Some(&source_id) = watched.get(path) {
                        handler(source_id, event);
                    }
                }
            }
        })?;

        Ok(Self {
            watcher,
            watched_files,
        })
    }

    /// Start watching a file for a source.
    pub fn watch_file<P: AsRef<Path>>(&mut self, path: P, source_id: usize) -> notify::Result<()> {
        let path = path.as_ref().to_path_buf();
        self.watched_files.lock().unwrap().insert(path.clone(), source_id);
        self.watcher.watch(&path, false)
    }

    /// Stop watching a file.
    pub fn unwatch_file<P: AsRef<Path>>(&mut self, path: P) -> notify::Result<()> {
        let path = path.as_ref().to_path_buf();
        self.watched_files.lock().unwrap().remove(&path);
        self.watcher.unwatch(&path)
    }
}