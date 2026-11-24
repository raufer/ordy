// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile of a graph, with how many files of each kind it holds, the roots it was read under, what its statements name outside it, its cycles, and what was not read whole.

use std::collections::BTreeSet;

use ports::Revision;

use super::cycle::Cycle;
use super::found::{Imports, Roots};

/// Holds how many files of each kind a graph holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Files {
    /// How many source files.
    pub source: u64,
    /// How many test files.
    pub test: u64,
}

/// Holds what of a tree was not read whole: each list by path, each path once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    not_admitted: Vec<String>,
    capped: Vec<String>,
    left_out: LeftOut,
}

/// Holds what a tree holds and its codebase leaves out, each entry by its written path: each list in the order of the written paths, each path once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    links: Vec<String>,
    nested: Vec<String>,
    not_text: Vec<String>,
}

impl LeftOut {
    /// Returns what was left out: the links, the nested trees, and the files whose name ends in `.py` and whose path is no text, each by its written path, each once and in the order of the written paths.
    #[must_use]
    pub fn new(
        links: impl IntoIterator<Item = String>,
        nested: impl IntoIterator<Item = String>,
        not_text: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            links: ordered(links),
            nested: ordered(nested),
            not_text: ordered(not_text),
        }
    }

    /// Returns the written paths of the links, in their order.
    #[must_use]
    pub fn links(&self) -> &[String] {
        &self.links
    }

    /// Returns the written paths of the nested trees, in their order.
    #[must_use]
    pub fn nested(&self) -> &[String] {
        &self.nested
    }

    /// Returns the written paths of the files whose path is no text, in their order.
    #[must_use]
    pub fn not_text(&self) -> &[String] {
        &self.not_text
    }
}

/// Returns `count` as a profile counts and the published language carries a count: a whole number of 64 bits, the greatest one where `count` is past it.
pub(crate) fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Returns `paths`, each once and in the order of the paths.
fn ordered(paths: impl IntoIterator<Item = String>) -> Vec<String> {
    paths
        .into_iter()
        .collect::<BTreeSet<String>>()
        .into_iter()
        .collect()
}

impl Unread {
    /// Returns what was not read whole: the files that are not admitted, and the files of which a part was skipped at a cap, the rest of each read, each path once and in the order of the paths; nothing is left out.
    #[must_use]
    pub fn new(
        not_admitted: impl IntoIterator<Item = String>,
        capped: impl IntoIterator<Item = String>,
    ) -> Self {
        Self {
            not_admitted: ordered(not_admitted),
            capped: ordered(capped),
            left_out: LeftOut::default(),
        }
    }

    /// Returns what was not read, with `left_out` as what the tree holds and the codebase leaves out.
    #[must_use]
    pub fn with_left_out(self, left_out: LeftOut) -> Self {
        Self { left_out, ..self }
    }

    /// Returns the paths of the files that are not admitted, in their order.
    #[must_use]
    pub fn not_admitted(&self) -> &[String] {
        &self.not_admitted
    }

    /// Returns the paths of the files of which a part was skipped at a cap, the rest of each read, in their order.
    #[must_use]
    pub fn capped(&self) -> &[String] {
        &self.capped
    }

    /// Returns what the tree holds and the codebase leaves out.
    #[must_use]
    pub const fn left_out(&self) -> &LeftOut {
        &self.left_out
    }
}

/// Holds the profile of a graph: which state of the files it was read from, how many files of each kind it holds, the roots it was read under, what its statements name outside it, its cycles, the largest first, those that only possible edges close, and what was not read whole.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    revision: Revision,
    files: Files,
    roots: Roots,
    imports: Imports,
    cycles: Vec<Cycle>,
    possible: Vec<Cycle>,
    unread: Unread,
}

/// Returns `cycles` each once, the largest first, and cycles of one size in the order of their files' paths.
fn largest_first(mut cycles: Vec<Cycle>) -> Vec<Cycle> {
    cycles.sort_by(|left, right| {
        right
            .size()
            .cmp(&left.size())
            .then_with(|| left.files().cmp(right.files()))
    });
    cycles.dedup();
    cycles
}

impl Profile {
    /// Returns the profile of a graph read from the files as they stand in a folder, which holds `files`, with `cycles` and what is `unread`.
    #[must_use]
    pub fn working(files: Files, cycles: Vec<Cycle>, unread: Unread) -> Self {
        Self::of(Revision::Working, files, cycles, unread)
    }

    /// Returns the profile of a graph read from the files of the revision that a history holds under `id`, which holds `files`, with `cycles` and what is `unread`.
    #[must_use]
    pub fn fixed(id: impl Into<String>, files: Files, cycles: Vec<Cycle>, unread: Unread) -> Self {
        Self::of(Revision::Fixed(id.into()), files, cycles, unread)
    }

    /// Returns the profile of a graph read from the files at `revision`, which holds `files`, with `cycles` and what is `unread`.
    ///
    /// The cycles are kept each once, the largest first, and cycles of one
    /// size in the order of their files' paths, whatever order they are
    /// given in.
    pub(crate) fn of(revision: Revision, files: Files, cycles: Vec<Cycle>, unread: Unread) -> Self {
        Self {
            revision,
            files,
            roots: Roots::default(),
            imports: Imports::default(),
            cycles: largest_first(cycles),
            possible: Vec::new(),
            unread,
        }
    }

    /// Returns the profile with `roots` as the roots that the graph was read under, and the projects passed over.
    #[must_use]
    pub fn with_roots(self, roots: Roots) -> Self {
        Self { roots, ..self }
    }

    /// Returns the profile with `imports` as what its statements name outside the graph.
    #[must_use]
    pub fn with_imports(self, imports: Imports) -> Self {
        Self { imports, ..self }
    }

    /// Returns the profile with `possible` as the cycles that only possible edges close, kept as its cycles are.
    #[must_use]
    pub fn with_possible(self, possible: Vec<Cycle>) -> Self {
        Self {
            possible: largest_first(possible),
            ..self
        }
    }

    /// Returns which state of the files the graph was read from, in the context's own word for it.
    pub(crate) const fn revision(&self) -> &Revision {
        &self.revision
    }

    /// Returns how many files of each kind the graph holds.
    #[must_use]
    pub const fn files(&self) -> Files {
        self.files
    }

    /// Returns the graph's cycles: the largest first, and cycles of one size in the order of their files' paths.
    #[must_use]
    pub fn cycles(&self) -> &[Cycle] {
        &self.cycles
    }

    /// Returns the roots that the graph was read under, and the projects passed over.
    #[must_use]
    pub const fn roots(&self) -> &Roots {
        &self.roots
    }

    /// Returns what the graph's statements name outside it.
    #[must_use]
    pub const fn imports(&self) -> &Imports {
        &self.imports
    }

    /// Returns the cycles that only possible edges close: the largest first, and cycles of one size in the order of their files' paths.
    #[must_use]
    pub fn possible(&self) -> &[Cycle] {
        &self.possible
    }

    /// Returns what was not read whole.
    #[must_use]
    pub const fn unread(&self) -> &Unread {
        &self.unread
    }
}
