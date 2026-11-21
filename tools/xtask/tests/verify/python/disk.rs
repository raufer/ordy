// SPDX-License-Identifier: MIT OR Apache-2.0
//! A machine that answers as the fake does, and holds files as a disk does:
//! a file is gone once it is removed, a folder that is removed takes
//! everything in it, and a program leaves a file when it runs, and not
//! before. Another run may keep its lock for a time: the lock is had when
//! that time fits the wait, and says so when it is let go. It keeps what
//! happened, in order.
//!
//! The fake itself keeps a file that was removed, and the replays of other
//! stages lean on that: the test runner's report is removed before the run
//! and read after it, from the one file that the fake holds. So the order of
//! a removal and a run, and a file that must be gone, are shown here.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use xtask::system::{Invocation, Output, RunError, System};

use crate::fake::Fake;

/// The fake machine, the files that programs leave, the files that are not
/// there now, and what happened so far.
pub(crate) struct Disk {
    fake: Fake,
    /// A part of a program's command line, and a file of the fake that the
    /// program leaves when it ends with code 0.
    leaves: Vec<(String, PathBuf)>,
    /// The files of the fake that the machine does not hold now.
    gone: Mutex<Vec<PathBuf>>,
    /// Each program started, as `ran <command line>`, each file or folder
    /// removed, as `removed <path>`, and what became of the lock, in order.
    events: Arc<Mutex<Vec<String>>>,
    /// How long another run keeps the lock; nothing when no run has it.
    kept: Option<Duration>,
}

/// The lock that the machine gave, which says so when it is let go.
struct Held {
    path: PathBuf,
    events: Arc<Mutex<Vec<String>>>,
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Ok(mut events) = self.events.lock() {
            events.push(format!("unlocked {}", self.path.display()));
        }
    }
}

impl Disk {
    /// A machine that holds every file of `fake`.
    pub(crate) fn new(fake: Fake) -> Self {
        Self {
            fake,
            leaves: Vec::new(),
            gone: Mutex::new(Vec::new()),
            events: Arc::new(Mutex::new(Vec::new())),
            kept: None,
        }
    }

    /// The same machine, on which another run keeps the lock for `time`.
    pub(crate) fn with_the_lock_kept_for(mut self, time: Duration) -> Self {
        self.kept = Some(time);
        self
    }

    /// The same machine, on which the file at `path` is not there until a
    /// program whose command line holds `key` ends with code 0.
    pub(crate) fn leaving(mut self, key: &str, path: &str) -> Self {
        self.leaves.push((key.to_owned(), PathBuf::from(path)));
        if let Ok(gone) = self.gone.get_mut() {
            gone.push(PathBuf::from(path));
        }
        self
    }

    /// What happened so far, in order.
    pub(crate) fn events(&self) -> Vec<String> {
        self.events
            .lock()
            .map_or_else(|_| Vec::new(), |events| events.clone())
    }

    /// Whether the machine holds the file at `path` now.
    pub(crate) fn holds(&self, path: &str) -> bool {
        self.read(Path::new(path)).is_ok()
    }

    /// Whether the file at `path` is not there now.
    fn is_gone(&self, path: &Path) -> bool {
        self.gone
            .lock()
            .is_ok_and(|gone| gone.iter().any(|file| file == path))
    }

    /// Keeps `event` after what happened before it.
    fn happened(&self, event: String) {
        if let Ok(mut events) = self.events.lock() {
            events.push(event);
        }
    }
}

impl System for Disk {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        let line = invocation.shown();
        self.happened(format!("ran {line}"));
        let output = self.fake.run(invocation)?;
        if output.succeeded()
            && let Ok(mut gone) = self.gone.lock()
        {
            gone.retain(|file| {
                !self
                    .leaves
                    .iter()
                    .any(|(key, left)| left == file && line.contains(key.as_str()))
            });
        }
        Ok(output)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        if self.is_gone(path) {
            Err("No such file or directory".to_owned())
        } else {
            self.fake.read(path)
        }
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.happened(format!("removed {}", path.display()));
        if let Ok(mut gone) = self.gone.lock() {
            gone.push(path.to_path_buf());
        }
        self.fake.remove(path)
    }

    fn remove_folder(&self, folder: &Path) -> Result<(), String> {
        self.happened(format!("removed {}", folder.display()));
        if let Ok(mut gone) = self.gone.lock() {
            gone.extend(
                self.fake
                    .files
                    .iter()
                    .map(|(file, _)| file)
                    .filter(|file| file.starts_with(folder))
                    .cloned(),
            );
        }
        self.fake.remove_folder(folder)
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        self.fake.write(path, text)
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        let mut entries: Vec<PathBuf> = self
            .fake
            .files
            .iter()
            .filter(|(file, _)| !self.is_gone(file))
            .filter_map(|(file, _)| {
                let rest = file.strip_prefix(directory).ok()?;
                let first = rest.components().next()?;
                Some(directory.join(first))
            })
            .collect();
        entries.sort();
        entries.dedup();
        entries
    }

    fn is_link(&self, path: &Path) -> bool {
        self.fake.is_link(path)
    }

    fn lock(&self, path: &Path, wait: Duration) -> Result<Option<Box<dyn Send>>, String> {
        self.happened(format!(
            "asked the lock {} for {} s",
            path.display(),
            wait.as_secs()
        ));
        if self.kept.is_some_and(|time| time > wait) {
            return Ok(None);
        }
        self.happened(format!("locked {}", path.display()));
        Ok(Some(Box::new(Held {
            path: path.to_path_buf(),
            events: Arc::clone(&self.events),
        })))
    }

    fn var(&self, name: &str) -> Option<String> {
        self.fake.var(name)
    }

    fn now(&self) -> Instant {
        self.fake.now()
    }
}
