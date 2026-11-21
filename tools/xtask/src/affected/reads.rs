// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a crate's source reads, each a file of that crate, as much
//! outside its own folder as inside it: a change to one affects the crate
//! ([`crate::affected::crates`]), so that its tests run.
//!
//! They are read from every Rust file of every crate, through the tree's
//! one reader of syntax ([`crate::syntax`]), by the rules of [`RULES`]:
//! `rust-called` and `rust-joined`, and with them `rust-docline`
//! ([`DOCS`]) for a file whose doc lines spell a read, for its doc tests.
//! What their matches mean, and what a reader of syntax does not see, is
//! said beside the judgment ([`crate::affected::follow`]). With them come
//! the files that the build itself reads for a crate from outside its
//! folder: the source of each target and of the build script, as
//! `cargo metadata` gives them.
//!
//! **A read is where its path leads.** A path that is followed is resolved
//! as the walk of a crate resolves its files
//! ([`crate::system::System::canonical`]): through every link, and to the
//! name that the disk holds. One that cannot be resolved inside the
//! repository is followed nowhere.
//!
//! **A read that is followed nowhere** is taken for the repository's top,
//! so that every change affects its crate; the stage `source` refuses it
//! where it stands ([`crate::stages::source::followed`]).
//!
//! The sources are read with the change ([`Context::measure`]), for every
//! change that holds a file and for one that cannot be read; with nothing
//! changed, nothing is read, unless the run judges everything
//! ([`Context::measure_whole`]). When the sources cannot be read, and in a
//! context that was given its change by hand and so read none, which crate
//! reads a file is unknown, and a change affects every crate: more than it
//! needs, never less.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::affected::crates::owner;
use crate::affected::follow::{self, Reach, Unfollowed};
use crate::changed::Change;
use crate::context::{Built, Context, Package};
use crate::finding::ToolFailure;
use crate::stages::quoted;
use crate::stages::source::{doctest, walk};
use crate::syntax::found::Match;
use crate::syntax::rust;
use crate::syntax::scan::{self, Asked, Text};
use crate::system::System;

/// The folder under the target directory that holds the copies of the
/// sources and the configuration.
pub const FOLDER: &str = "xtask/reads";

/// The rules that ast-grep runs over a file none of whose doc lines spells
/// a read, in the order given to it.
pub const RULES: [&str; 3] = [rust::FILE, rust::CALLED, rust::JOINED];

/// The rules that ast-grep runs over a file one of whose doc lines spells a
/// read ([`doctest::spells_a_read`]): the same, and each line of its docs.
/// A line of a doc is one match, so the docs of the other files, which
/// hold no doc test that reads, are not asked for.
pub const DOCS: [&str; 4] = [rust::FILE, rust::CALLED, rust::JOINED, rust::DOCLINE];

/// Holds one file or folder that a crate's source reads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Read {
    /// The file, or the folder, from the root; empty for the repository's
    /// top. A folder is every file under it.
    pub path: String,
    /// The crate that reads it.
    pub package: String,
    /// Why the read is followed nowhere, when it is: such a read is taken
    /// for the repository's top.
    pub unfollowed: Option<Unfollowed>,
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

/// Reads, from every crate's source and from what the build reads for each
/// crate, the files that it reads, unless the context's change is known to
/// hold no file: with nothing changed nothing is judged, and nothing is
/// read.
#[must_use]
pub fn read(context: &Context, system: &dyn System) -> Reads {
    if matches!(&context.change, Change::Known { paths, .. } if paths.is_empty()) {
        return Reads::Known(Vec::new());
    }
    whole(context, system)
}

/// Reads the same whatever the context's change holds: for a run that
/// judges everything.
#[must_use]
pub fn whole(context: &Context, system: &dyn System) -> Reads {
    let texts = match sources(context, system) {
        Ok(texts) => texts,
        Err(why) => return Reads::Unknown(why),
    };
    let (documented, plain): (Vec<Text>, Vec<Text>) = texts
        .into_iter()
        .partition(|text| doctest::spells_a_read(&text.text));
    let mut read = Vec::new();
    for (rules, texts) in [(RULES.as_slice(), &plain), (DOCS.as_slice(), &documented)] {
        match scanned(context, system, rules, texts) {
            Ok(matches) => read.extend(texts.iter().zip(matches)),
            Err(why) => return Reads::Unknown(why),
        }
    }
    let mut led = Led::new(context, system);
    let mut found = built(context);
    for (text, matches) in &read {
        let (Some(matches), Some(package)) = (matches, owner(&context.packages, &text.copy)) else {
            continue;
        };
        let own = folder_of(&package.manifest);
        for named in follow::named(&text.copy, own, matches, &text.text) {
            // A path that leads nowhere inside the repository is followed
            // nowhere.
            let (path, unfollowed) = match named.reach {
                Reach::To(path) => led
                    .to(&path)
                    .map_or((String::new(), Some(Unfollowed::Unresolved)), |led| {
                        (led, None)
                    }),
                Reach::Unfollowed(why) => (String::new(), Some(why)),
                Reach::Out => continue,
            };
            found.push(Read {
                unfollowed,
                path,
                package: package.name.clone(),
                at: (text.copy.clone(), named.line),
            });
        }
    }
    found.sort();
    found.dedup();
    Reads::Known(found)
}

/// Returns what `rules` match in each of `texts`, in their order; none for
/// a text of white space alone.
///
/// # Errors
///
/// Returns why, as a sentence, when ast-grep does not read every text.
fn scanned(
    context: &Context,
    system: &dyn System,
    rules: &[&str],
    texts: &[Text],
) -> Result<Vec<Option<Vec<Match>>>, String> {
    let rules = crate::syntax::set(rules);
    let asked = Asked {
        folder: FOLDER,
        rules: &rules,
        wanted: "the files that it reads",
    };
    match scan::scan(context, system, &asked, texts) {
        Ok(scanned) if scanned.failures.is_empty() => Ok(scanned.read),
        Ok(scanned) => Err(first(&scanned.failures)),
        Err(failed) => Err(first(&failed.failures)),
    }
}

/// The source of each target and of each build script that lies outside
/// its crate's folder, as a read of that crate at its manifest.
fn built(context: &Context) -> Vec<Read> {
    context
        .packages
        .iter()
        .flat_map(|package| {
            outside(package).map(|built| Read {
                path: built.source.clone(),
                package: package.name.clone(),
                unfollowed: None,
                at: (package.manifest.clone(), 1),
            })
        })
        .collect()
}

/// Returns what cargo builds for `package`, its targets and its build
/// script, from a source that lies outside the crate's folder.
pub fn outside(package: &Package) -> impl Iterator<Item = &Built> {
    let own = folder_of(&package.manifest);
    package.built.iter().filter(move |built| {
        let inside = own.is_empty()
            || built
                .source
                .strip_prefix(own)
                .is_some_and(|rest| rest.starts_with('/'));
        !inside
    })
}

/// Resolves the paths that the sources name, each once.
struct Led<'a> {
    /// The machine.
    system: &'a dyn System,
    /// The repository's root, as the sources' paths are joined to it.
    root: &'a Path,
    /// Where the root itself leads.
    top: Option<PathBuf>,
    /// Where each path that was asked leads.
    known: BTreeMap<String, Option<String>>,
}

impl<'a> Led<'a> {
    /// A resolver of the paths of `context`'s repository.
    fn new(context: &'a Context, system: &'a dyn System) -> Self {
        Self {
            system,
            root: &context.root,
            top: system.canonical(&context.root).ok(),
            known: BTreeMap::new(),
        }
    }

    /// Where `path`, from the root, leads, from the root: through every
    /// link, and by the name that the disk holds. `None` for a path that
    /// cannot be resolved, or that leads out of the repository.
    fn to(&mut self, path: &str) -> Option<String> {
        if let Some(known) = self.known.get(path) {
            return known.clone();
        }
        let led = self.top.as_ref().and_then(|top| {
            let real = self.system.canonical(&self.root.join(path)).ok()?;
            let inside = real.strip_prefix(top).ok()?;
            Some(inside.to_string_lossy().replace('\\', "/"))
        });
        self.known.insert(path.to_owned(), led.clone());
        led
    }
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
/// sources were not read; or, for each read that is followed to the
/// repository's top and holds a changed file of no crate or of another
/// crate, the place that names the top, and what its crate therefore reads.
/// A read that is followed nowhere is not said here: the stage `source`
/// refuses it. `None` when neither is so.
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
        .filter(|read| read.unfollowed.is_none() && read.path.is_empty())
        .filter(|read| {
            paths.iter().any(|changed| {
                owner(&context.packages, &changed.path).is_none_or(|own| own.name != read.package)
            })
        })
        .map(|read| {
            let (file, line) = &read.at;
            format!(
                "`{file}:{line}` names the repository's top, so {} reads every file of the repository.",
                quoted(&[read.package.as_str()])
            )
        })
        .collect();
    (!said.is_empty()).then(|| said.join(" "))
}
