// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a crate's source reads, each a file of that crate, as much
//! outside its own folder as inside it: a change to one affects the crate
//! ([`crate::affected::crates`]), so that its tests run.
//!
//! They are read from every Rust file of every crate, through the tree's
//! one reader of syntax ([`crate::syntax`]), by the rules of [`RULES`]:
//! `rust-called` and `rust-joined`. What their matches mean, and what a
//! reader of syntax does not see, is said beside the judgment
//! ([`crate::affected::follow`]).
//!
//! The sources are read with the change ([`Context::measure`]), for every
//! change that holds a file, since a file of one crate may be one that
//! another reads; with nothing changed, and where the change holds a file
//! that every crate's build reads, nothing is read. When the sources cannot
//! be read, and in a context that was given its change by hand and so read
//! none, which crate reads a file is unknown, and a change affects every
//! crate: more than it needs, never less.

use crate::affected::crates::{owner, read_by_every_crate};
use crate::affected::follow::{self, Reach};
use crate::changed::Change;
use crate::context::Context;
use crate::finding::ToolFailure;
use crate::stages::quoted;
use crate::stages::source::walk;
use crate::syntax::rust;
use crate::syntax::scan::{self, Asked, Text};
use crate::system::System;

/// The folder under the target directory that holds the copies of the
/// sources and the configuration.
pub const FOLDER: &str = "xtask/reads";

/// The rules that ast-grep runs, in the order given to it.
pub const RULES: [&str; 3] = [rust::FILE, rust::CALLED, rust::JOINED];

/// Holds one file or folder that a crate's source reads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Read {
    /// The file, or the folder, from the root; empty for the repository's
    /// top. A folder is every file under it.
    pub path: String,
    /// The crate that reads it.
    pub package: String,
    /// Whether the path was followed to its end. One that was not is a read
    /// of the folder where its literals end.
    pub whole: bool,
    /// Where the source names it: the file, from the root, and the line.
    pub at: (String, u32),
}

impl Read {
    /// Returns whether this read holds the file at `path`, from the root:
    /// the file itself, or a file under the folder.
    #[must_use]
    pub fn holds(&self, path: &str) -> bool {
        self.path.is_empty()
            || path
                .strip_prefix(self.path.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    }
}

/// Names what is known of the files that the crates read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reads {
    /// These files and folders, each with a crate that reads it, sorted.
    Known(Vec<Read>),
    /// The sources were not read, or could not be; the text says which, as
    /// a sentence.
    Unknown(String),
}

impl Reads {
    /// What is known in a context that has not read its change by
    /// [`Context::measure`]: nothing, with what to call.
    #[must_use]
    pub fn unmeasured() -> Self {
        Self::Unknown(
            "What each crate's source reads was not read: the context was given its change by hand, and `Context::measure` reads the two together."
                .to_owned(),
        )
    }
}

/// Reads, from every crate's source, the files that it reads, when the
/// context's change holds a file and does not affect every crate already;
/// else reads nothing.
#[must_use]
pub fn read(context: &Context, system: &dyn System) -> Reads {
    let none = Reads::Known(Vec::new());
    let Change::Known { paths, .. } = &context.change else {
        return none;
    };
    if paths.is_empty()
        || paths
            .iter()
            .any(|changed| read_by_every_crate(context, &changed.path))
    {
        return none;
    }
    let texts = match sources(context, system) {
        Ok(texts) => texts,
        Err(why) => return Reads::Unknown(why),
    };
    let rules = crate::syntax::set(&RULES);
    let asked = Asked {
        folder: FOLDER,
        rules: &rules,
        wanted: "the files that it reads",
    };
    let scanned = match scan::scan(context, system, &asked, &texts) {
        Ok(scanned) => scanned,
        Err(failed) => return Reads::Unknown(first(&failed.failures)),
    };
    if !scanned.failures.is_empty() {
        return Reads::Unknown(first(&scanned.failures));
    }
    let mut found = Vec::new();
    for (text, matches) in texts.iter().zip(&scanned.read) {
        let (Some(matches), Some(package)) = (matches, owner(&context.packages, &text.copy)) else {
            continue;
        };
        let own = folder_of(&package.manifest);
        for named in follow::named(&text.copy, own, matches, &text.text) {
            let (path, whole) = match named.reach {
                Reach::To(path) => (path, true),
                Reach::Under(folder) => (folder, false),
                Reach::Out => continue,
            };
            found.push(Read {
                path,
                package: package.name.clone(),
                whole,
                at: (text.copy.clone(), named.line),
            });
        }
    }
    found.sort();
    found.dedup();
    Reads::Known(found)
}

/// Returns the text of every Rust file of every crate, each to be read
/// under its path from the root.
///
/// # Errors
///
/// Returns why, as a sentence, when a folder lies deeper than the sources
/// are read or a file cannot be read.
fn sources(context: &Context, system: &dyn System) -> Result<Vec<Text>, String> {
    let mut folders: Vec<String> = context
        .packages
        .iter()
        .map(|package| folder_of(&package.manifest).to_owned())
        .collect();
    folders.sort();
    folders.dedup();
    let walked = walk::walk(context, system, &folders);
    if let Some(deep) = walked.deeper.first() {
        return Err(format!(
            "The folder `{deep}` lies deeper than the crates' sources are read."
        ));
    }
    walked
        .files
        .into_iter()
        .map(|path| match system.read(&context.root.join(&path)) {
            Ok(text) => Ok(Text {
                shown: format!("`{path}`"),
                copy: path,
                text,
            }),
            Err(why) => Err(format!("The file `{path}` cannot be read: {why}.")),
        })
        .collect()
}

/// What the first of `failures` says.
fn first(failures: &[ToolFailure]) -> String {
    failures
        .first()
        .map_or_else(String::new, |failure| failure.message.clone())
}

/// The folder of the crate whose manifest is at `manifest`, from the root;
/// empty for a crate at the root.
fn folder_of(manifest: &str) -> &str {
    manifest
        .trim_end_matches("Cargo.toml")
        .trim_end_matches('/')
}

/// Returns the sentences that the tests' stage adds to its note, so that a
/// cost is seen where it arises: that every crate was affected because the
/// sources were not read; or, for each read that holds a changed file
/// of no crate or of another crate, the place whose path could not be
/// followed to its end, or that names the repository's top, and what its
/// crate therefore reads. A read that holds only files of its own crate
/// costs nothing, and is not said. `None` when neither is so.
#[must_use]
pub fn said(context: &Context) -> Option<String> {
    let Change::Known { paths, .. } = &context.change else {
        return None;
    };
    let reads = match &context.reads {
        Reads::Unknown(why) => {
            return Some(format!(
                "{why} So which crate reads a changed file is unknown, and the change affects every crate."
            ));
        }
        Reads::Known(reads) => reads,
    };
    let said: Vec<String> = reads
        .iter()
        .filter(|read| !read.whole || read.path.is_empty())
        .filter(|read| {
            paths.iter().any(|changed| {
                let holder = owner(&context.packages, &changed.path);
                read.holds(&changed.path) && holder.is_none_or(|own| own.name != read.package)
            })
        })
        .map(|read| {
            let (file, line) = &read.at;
            let package = quoted(&[read.package.as_str()]);
            match (read.whole, read.path.is_empty()) {
                (true, _) => format!(
                    "`{file}:{line}` names the repository's top, so {package} reads every file of the repository."
                ),
                (false, true) => format!(
                    "`{file}:{line}` names a path that cannot be followed past the repository's top, so {package} reads every file of the repository."
                ),
                (false, false) => format!(
                    "`{file}:{line}` names a path that cannot be followed past `{}`, so {package} reads every file under it.",
                    read.path
                ),
            }
        })
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}
