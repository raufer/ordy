// SPDX-License-Identifier: MIT OR Apache-2.0
//! A machine for the unit tests of the hubs: it lists and reads the files it
//! is given, and refuses the reads and the writes it is told to refuse.

use std::path::{Path, PathBuf};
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
            format!(r#",{{"name":"importa-{word}","manifest_path":"/r/{folder}/Cargo.toml"}}"#)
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
    fn run(&self, _invocation: &Invocation) -> Result<Output, RunError> {
        Err(RunError::NotFound)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        let from_top = path.strip_prefix("/r").unwrap_or(path);
        if self
            .unreadable
            .iter()
            .any(|refused| Path::new(refused) == from_top)
        {
            return Err("Permission denied".to_owned());
        }
        self.files
            .iter()
            .find(|(file, _)| Path::new(file) == from_top)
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
