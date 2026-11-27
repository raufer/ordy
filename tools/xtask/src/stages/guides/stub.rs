// SPDX-License-Identifier: MIT OR Apache-2.0
//! A machine for the unit tests of the hubs: it lists and reads the files it
//! is given, and refuses the reads and the writes it is told to refuse. It
//! may hold symbolic links, and may read a file whatever the case of the
//! name it is asked for, as some file systems do, while it lists each name
//! as it is. It starts no program, save git where it is given git's answers.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use crate::context::Context;
use crate::system::{Invocation, Output, RunError, System};

/// Holds the files of a stand-in tree under `/r`, each by its path from the
/// top, and the paths that cannot be read or written.
#[derive(Default)]
pub(crate) struct Stub {
    /// Each file's text, by its path from the top.
    pub(crate) files: Vec<(&'static str, &'static str)>,
    /// The paths, from the top, that are listed and cannot be read.
    pub(crate) unreadable: Vec<&'static str>,
    /// Whether a write is refused.
    pub(crate) read_only: bool,
    /// The paths, from the top, that are symbolic links.
    pub(crate) links: Vec<&'static str>,
    /// Whether a file is read whatever the case of the name asked for.
    pub(crate) folds_case: bool,
    /// What git prints, with exit 0, for a command line that holds the key:
    /// the first key that the line holds wins.
    pub(crate) git: Vec<(&'static str, &'static str)>,
    /// Each path that the machine was asked to read, from the top, in the
    /// order asked.
    pub(crate) asked: Mutex<Vec<String>>,
}

/// The context of a tree at `/r` whose one crate is the tool.
pub(crate) fn context() -> Context {
    context_with(&[])
}

/// The context of a tree at `/r` that holds the tool and each crate of
/// `folders`, named for its last folder.
pub(crate) fn context_with(folders: &[&str]) -> Context {
    let crates = folders
        .iter()
        .map(|folder| {
            let word = folder.rsplit('/').next().unwrap_or(folder);
            format!(r#",{{"name":"ordy-{word}","manifest_path":"/r/{folder}/Cargo.toml"}}"#)
        })
        .collect::<Vec<String>>()
        .concat();
    let metadata = format!(
        r#"{{"packages":[{{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml"}}{crates}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}}"#
    );
    Context::from_metadata(&metadata, "cargo").unwrap_or_else(|why| panic!("{why}"))
}

impl System for Stub {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        let line = invocation.shown();
        self.git
            .iter()
            .find(|(key, _)| line.contains(key))
            .map(|(_, printed)| Output {
                code: Some(0),
                stdout: (*printed).to_owned(),
                stderr: String::new(),
            })
            .ok_or(RunError::NotFound)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        let from_top = path.strip_prefix("/r").unwrap_or(path);
        if let Ok(mut asked) = self.asked.lock() {
            asked.push(from_top.to_string_lossy().into_owned());
        }
        if self
            .unreadable
            .iter()
            .any(|refused| Path::new(refused) == from_top)
        {
            return Err("Permission denied".to_owned());
        }
        let asked = from_top.to_string_lossy();
        self.files
            .iter()
            .find(|(file, _)| {
                Path::new(file) == from_top
                    || (self.folds_case && file.eq_ignore_ascii_case(&asked))
            })
            .map(|(_, text)| (*text).to_owned())
            .ok_or_else(|| "No such file or directory".to_owned())
    }

    fn remove(&self, _path: &Path) -> Result<(), String> {
        Ok(())
    }

    fn write(&self, _path: &Path, _text: &str) -> Result<(), String> {
        if self.read_only {
            Err("Read-only file system".to_owned())
        } else {
            Ok(())
        }
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        let mut entries: Vec<PathBuf> = self
            .files
            .iter()
            .filter_map(|(file, _)| {
                let whole = Path::new("/r").join(file);
                let rest = whole.strip_prefix(directory).ok()?;
                let first = rest.components().next()?;
                Some(directory.join(first))
            })
            .collect();
        entries.sort();
        entries.dedup();
        entries
    }

    fn is_link(&self, path: &Path) -> bool {
        let from_top = path.strip_prefix("/r").unwrap_or(path);
        self.links.iter().any(|link| Path::new(link) == from_top)
    }

    fn var(&self, _name: &str) -> Option<String> {
        None
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "`Instant` has no other constructor, and no test of the hubs reads the time"
    )]
    fn now(&self) -> Instant {
        Instant::now()
    }
}
