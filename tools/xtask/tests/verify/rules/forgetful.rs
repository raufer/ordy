// SPDX-License-Identifier: MIT OR Apache-2.0
//! A machine that answers as the fake does, and no longer reads a file once
//! it is gone: one that it was told is gone, or one of those it watches,
//! once a stage removes it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use xtask::system::{Invocation, Output, RunError, System};

use crate::fake::Fake;

/// The fake machine, the files it forgets when they are removed, and the
/// files that are gone.
pub(crate) struct Forgetful {
    fake: Fake,
    watched: Vec<PathBuf>,
    gone: Mutex<Vec<PathBuf>>,
}

impl Forgetful {
    /// A machine on which each file of `gone` is listed and cannot be read,
    /// and each file of `watched` is gone once it is removed.
    pub(crate) fn new(fake: Fake, gone: &[&str], watched: &[&str]) -> Self {
        let paths = |paths: &[&str]| paths.iter().map(PathBuf::from).collect();
        Self {
            fake,
            watched: paths(watched),
            gone: Mutex::new(paths(gone)),
        }
    }
}

impl System for Forgetful {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        self.fake.run(invocation)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        let gone = self
            .gone
            .lock()
            .is_ok_and(|gone| gone.iter().any(|file| file == path));
        if gone {
            Err("No such file or directory".to_owned())
        } else {
            self.fake.read(path)
        }
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        if self.watched.iter().any(|file| file == path)
            && let Ok(mut gone) = self.gone.lock()
        {
            gone.push(path.to_path_buf());
        }
        self.fake.remove(path)
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        self.fake.write(path, text)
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
