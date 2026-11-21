// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which Rust files of the crates that a change affects the stage reads,
//! each once, and which folders lie too deep for it.
//!
//! Every folder of a crate is read, a hidden one and one named `target`
//! among them, but for cargo's own target directory at the crate's root,
//! which is known by the mark that cargo leaves in it, the file
//! `CACHEDIR.TAG`: a folder of that name without the mark is source
//! ([`target`]). Which file of a crate the walk reads is said once, in
//! [`reads`]: the walk asks it of each file that it meets, and so does the
//! judgment of where a name leads ([`crate::stages::source::entry`]).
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

/// Names what stands at a crate's root under the name `target`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Cargo's own target directory: a folder that carries cargo's mark,
    /// which the walk does not enter.
    Cargo,
    /// No such folder, or one without the mark, which is source.
    Source,
}

/// Returns what stands under the name `target` at the root of the crate in
/// the folder `top`.
#[must_use]
pub fn target(system: &dyn System, top: &Path) -> Target {
    let marked = system
        .list(&top.join("target"))
        .iter()
        .any(|entry| entry.file_name().is_some_and(|name| name == MARK));
    if marked {
        Target::Cargo
    } else {
        Target::Source
    }
}

/// Returns whether the walk of a crate reads the file at `rest`, a path
/// from the crate's root with `/` between its parts: a Rust file, no more
/// than [`DEPTH`] folders below the root, and outside cargo's own target
/// directory when `target` says that the crate's root holds one.
#[must_use]
pub fn reads(rest: &str, target: Target) -> bool {
    let folders = rest.split('/').count().saturating_sub(1);
    let passed = target == Target::Cargo && rest.starts_with("target/");
    holds_tests(rest) && folders <= DEPTH && !passed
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
        let own_target = target(system, &top);
        // A path from the root, as a path from the crate's root.
        let within = |shown: &str| {
            let rest = shown.strip_prefix(own.as_str()).unwrap_or(shown);
            rest.trim_start_matches('/').to_owned()
        };
        // What each folder holds, with where each folder from the crate's
        // root down to it leads.
        let mut pending = vec![(system.list(&top), vec![led(&top)])];
        while let Some((entries, above)) = pending.pop() {
            for entry in entries {
                let name = entry.file_name().and_then(|name| name.to_str());
                let shown = relative(&entry.to_string_lossy(), &context.root);
                if name.is_some_and(holds_tests) {
                    if reads(&within(&shown), own_target) {
                        paths.entry(led(&entry)).or_default().push(shown);
                    }
                    continue;
                }
                let held = system.list(&entry);
                let passed =
                    own_target == Target::Cargo && above.len() == 1 && name == Some("target");
                let leads = led(&entry);
                if held.is_empty() || passed || above.contains(&leads) {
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
