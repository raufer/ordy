// SPDX-License-Identifier: MIT OR Apache-2.0
//! Some files of a codebase linked alone: the edges that linking gives each of them, read from the facts of the files that their lookups read and of no other, or the files whose facts that takes, where they were not given.
//!
//! A caller reads the facts that it can of a few files, links, and reads
//! the facts of each file wanted before it links again: the files read are
//! those that linking asks, so that the cost follows the files linked and
//! the names that they look up, and never the size of the codebase past
//! the listing of its paths. Each answer is linking's own, by the same
//! code: [`link`](super::link) is a relinking of every file with every
//! file's facts read.

use std::collections::BTreeSet;

use facts::Facts;

use super::super::codebase::{Codebase, Twice, Written, twice};
use super::super::lookup::{Lookup, extends};
use super::super::walk::Lookups;
use super::super::{pytest, strings};
use super::Linking;
use crate::build::Builder;

/// What some files of a codebase are linked with: the files linked, the
/// files whose facts are read, and what is known of the `__init__.py`
/// files whose facts are not.
#[derive(Clone, Copy, Debug)]
pub struct Reading<'reading> {
    /// The paths of the files whose edges are given.
    pub linked: &'reading BTreeSet<&'reading str>,
    /// The paths of the files whose facts the codebase gives: the facts
    /// that it gives of every other file are never read.
    pub read: &'reading BTreeSet<&'reading str>,
    /// The paths of the files whose facts are not read that bind
    /// `__path__` at their top level, so that an `__init__.py` among them
    /// extends its path (2.37 of `docs/spec/graph.md`).
    pub extending: &'reading BTreeSet<&'reading str>,
}

/// What linking some files alone gives.
#[derive(Debug)]
pub enum Relinked {
    /// The content of the graph as far as the files linked go: every file
    /// with its kind; each file linked with its module name, its edges and
    /// its edges into external packages with their lines, each as
    /// [`link`](super::link) gives it, and what linking keeps beside the
    /// content of the files linked alone; and each dotted name that gives
    /// a file linked something, with the files that it gives them. No
    /// name borne is given, and no missing import, which needs every
    /// file's edges (2.62 of `docs/spec/graph.md`).
    Linked(Box<Builder>),
    /// The paths of the files whose facts are wanted and were not read, in
    /// their order: nothing of the content is given, since none of it may
    /// be linking's.
    Wants(BTreeSet<String>),
}

/// Returns whether a file whose facts are `facts` binds `__path__` at its
/// top level by an assignment, outside the body of a function, of a class
/// and of an `if TYPE_CHECKING:`, so that an `__init__.py` that does
/// extends its path (2.37 of `docs/spec/graph.md`): what
/// [`Reading::extending`] says of the files whose facts are not read.
#[must_use]
pub fn extends_its_path(facts: &Facts) -> bool {
    extends(facts)
}

/// Returns what linking gives the files of `codebase` that `reading`
/// links, read from the facts of the files that it reads and from what it
/// says of the others, or the files whose facts are wanted: the files
/// linked whose facts are not read, before any is linked; or the files
/// that linking asked for.
///
/// Where every file whose facts linking asks for is read, each file linked
/// has the module name, the edges and the edges into external packages
/// that [`link`](super::link) gives it.
///
/// # Errors
///
/// As [`link`](super::link) says.
pub fn relink(codebase: &Codebase<'_>, reading: &Reading<'_>) -> Result<Relinked, Twice> {
    let unread = codebase
        .files
        .iter()
        .filter(|file| reading.linked.contains(file.path) && !reading.read.contains(file.path));
    let unread: BTreeSet<String> = unread.map(|file| file.path.to_owned()).collect();
    if !unread.is_empty() {
        return Ok(Relinked::Wants(unread));
    }
    let read: Vec<bool> = codebase
        .files
        .iter()
        .map(|file| reading.read.contains(file.path))
        .collect();
    let extending = |file: &Written<'_>| {
        if reading.read.contains(file.path) {
            extends(file.facts)
        } else {
            reading.extending.contains(file.path)
        }
    };
    let (index, orders) = Lookup::extended(codebase, &extending);
    twice(codebase, |path| index.first(path))?;
    let mut builder = Builder::default();
    let mut linking = Linking::of(codebase, Lookups::new(&index, orders), &mut builder, read);
    let linked: Vec<bool> = codebase
        .files
        .iter()
        .enumerate()
        .map(|(place, file)| {
            index.first(file.path) == Some(place) && reading.linked.contains(file.path)
        })
        .collect();
    let is_linked = |file: usize| linked.get(file).copied().unwrap_or(false);
    let (mut pending, mut at_import) = (Vec::new(), Vec::new());
    for file in (0..linked.len()).filter(|file| is_linked(*file)) {
        linking.imports(&mut builder, file, (&mut pending, &mut at_import));
    }
    strings::give(&mut linking, &mut builder, &is_linked);
    let paths: BTreeSet<&str> = codebase.files.iter().map(|file| file.path).collect();
    let from = paths
        .iter()
        .copied()
        .filter(|path| reading.linked.contains(path));
    pytest::give(&paths, &from.collect(), &mut builder);
    let wanted = linking
        .wanted()
        .into_iter()
        .filter_map(|file| linking.path(file));
    let wanted: BTreeSet<String> = wanted.map(str::to_owned).collect();
    if !wanted.is_empty() {
        return Ok(Relinked::Wants(wanted));
    }
    linking.names(&mut builder, &is_linked);
    Ok(Relinked::Linked(Box::new(builder)))
}
