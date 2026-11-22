// SPDX-License-Identifier: MIT OR Apache-2.0
//! A machine that is a fake machine but for what it records and refuses: it
//! keeps every text written, and reads no file that it is told to refuse.
//! The tests of `stage.rs` run the stage on it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use xtask::system::{Invocation, Output, RunError, System};

use crate::fake::Fake;

/// A machine that is `fake` but for what it records and refuses: it keeps
/// every text written, and reads no file of `unreadable`.
pub(crate) struct Watching<'f> {
    fake: &'f Fake,
    written: Mutex<Vec<(PathBuf, String)>>,
    pub(crate) unreadable: Vec<PathBuf>,
}

impl<'f> Watching<'f> {
    pub(crate) fn over(fake: &'f Fake) -> Self {
        Self {
            fake,
            written: Mutex::new(Vec::new()),
            unreadable: Vec::new(),
        }
    }

    /// The text written at `path`, if any was.
    pub(crate) fn written_at(&self, path: &str) -> Option<String> {
        let written = self.written.lock().ok()?;
        written
            .iter()
            .find(|(at, _)| at == Path::new(path))
            .map(|(_, text)| text.clone())
    }
}

impl System for Watching<'_> {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        self.fake.run(invocation)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        if self.unreadable.iter().any(|refused| refused == path) {
            return Err("stream did not contain valid UTF-8".to_owned());
        }
        self.fake.read(path)
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.fake.remove(path)
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        if let Ok(mut written) = self.written.lock() {
            written.push((path.to_path_buf(), text.to_owned()));
        }
        Ok(())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        self.fake.list(directory)
    }

    fn is_link(&self, path: &Path) -> bool {
        self.fake.is_link(path)
    }

    fn var(&self, name: &str) -> Option<String> {
        self.fake.var(name)
    }

    fn now(&self) -> Instant {
        self.fake.now()
    }
}
