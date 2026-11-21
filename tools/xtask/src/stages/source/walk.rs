// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which Rust files of the crates that a change affects the stage reads,
//! each once, and which folders lie too deep for it.
//!
//! Every folder of a crate is read, a hidden one and one named `target`
//! among them, but for cargo's own target directory at the crate's root,
//! which is known by the mark that cargo leaves in it, the file
//! `CACHEDIR.TAG`: a folder of that name without the mark is source.
//!
//! A file is read once, by where its path leads
//! ([`crate::system::System::canonical`]): of the paths that lead to one
//! file its own is kept, or the first in sorted order when none of them is
//! its own, as when a link leads out of the tree. A folder that leads back
//! to a folder above it is not entered. On a machine that cannot say where
//! a path leads, a path counts as its own.
//!
//! A folder more than [`DEPTH`] folders below its crate's root is not read,
//! and is named, so that no file goes unread in silence.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::context::Context;
use crate::finding::relative;
use crate::known::weakened::holds_tests;
use crate::system::System;

/// How many folders below a crate's root the stage reads: far deeper than a
/// crate's sources lie.
pub const DEPTH: usize = 64;

/// The file that cargo leaves in its own target directory.
const MARK: &str = "CACHEDIR.TAG";

/// Holds what the walk of the crates found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Walked {
    /// The Rust files to read, from the root, sorted, each once.
    pub files: Vec<String>,
    /// The folders that lie deeper than the walk reads, from the root,
    /// sorted.
    pub deeper: Vec<String>,
}

/// Returns the Rust files of the crates in the folders `crates`, each from
/// the root, and the folders of those crates that lie too deep to read.
#[must_use]
pub fn walk(context: &Context, system: &dyn System, crates: &[String]) -> Walked {
    let led = |path: &Path| {
        system
            .canonical(path)
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let mut paths: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    let mut walked = Walked::default();
    for own in crates {
        let top = context.root.join(own);
        // What each folder holds, with where each folder from the crate's
        // root down to it leads.
        let mut pending = vec![(system.list(&top), vec![led(&top)])];
        while let Some((entries, above)) = pending.pop() {
            for entry in entries {
                let name = entry.file_name().and_then(|name| name.to_str());
                let shown = relative(&entry.to_string_lossy(), &context.root);
                if name.is_some_and(holds_tests) {
                    paths.entry(led(&entry)).or_default().push(shown);
                    continue;
                }
                let held = system.list(&entry);
                let cargo_s = above.len() == 1 && name == Some("target") && marked(&held);
                let leads = led(&entry);
                if held.is_empty() || cargo_s || above.contains(&leads) {
                    continue;
                }
                if above.len() > DEPTH {
                    walked.deeper.push(shown);
                    continue;
                }
                let mut below = above.clone();
                below.push(leads);
                pending.push((held, below));
            }
        }
    }
    let root = led(&context.root);
    walked.files = paths
        .into_iter()
        .filter_map(|(file, mut shown)| {
            shown.sort();
            let own = relative(&file.to_string_lossy(), &root);
            let kept = shown.iter().position(|path| *path == own).unwrap_or(0);
            shown.into_iter().nth(kept)
        })
        .collect();
    walked.files.sort();
    walked.files.dedup();
    walked.deeper.sort();
    walked.deeper.dedup();
    walked
}

/// Whether a folder that holds `entries` carries cargo's own mark.
fn marked(entries: &[PathBuf]) -> bool {
    entries
        .iter()
        .any(|entry| entry.file_name().is_some_and(|name| name == MARK))
}
