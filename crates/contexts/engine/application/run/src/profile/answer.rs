// SPDX-License-Identifier: MIT OR Apache-2.0
//! The profile of a graph, with how many files of each kind it holds and what was not read.

use std::collections::BTreeSet;

use ports::Revision;

use super::cycle::Cycle;

/// Holds how many files of each kind a graph holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Files {
    /// How many source files.
    pub source: u64,
    /// How many test files.
    pub test: u64,
}

/// Holds what was not read of a graph's files: each list by path, each path once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unread {
    not_admitted: Vec<String>,
    capped: Vec<String>,
    missing_imports: u64,
    left_out: LeftOut,
    stated_roots: Vec<String>,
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
    /// Returns what was not read: the files that the grammar does not admit, the files with a statement left out at a cap, the rest of each read, each path once and in the order of the paths, and how many imports are missing; nothing is left out, and no project's statement of its roots is unread.
    #[must_use]
    pub fn new(
        not_admitted: impl IntoIterator<Item = String>,
        capped: impl IntoIterator<Item = String>,
        missing_imports: u64,
    ) -> Self {
        Self {
            not_admitted: ordered(not_admitted),
            capped: ordered(capped),
            missing_imports,
            left_out: LeftOut::default(),
            stated_roots: Vec::new(),
        }
    }

    /// Returns what was not read, with `left_out` as what the tree holds and the codebase leaves out.
    #[must_use]
    pub fn with_left_out(self, left_out: LeftOut) -> Self {
        Self { left_out, ..self }
    }

    /// Returns what was not read, with `stated_roots` as the paths of the `pyproject.toml` of the projects whose files state their layout in a form that is not read, each once and in the order of the paths.
    #[must_use]
    pub fn with_stated_roots(self, stated_roots: impl IntoIterator<Item = String>) -> Self {
        Self {
            stated_roots: ordered(stated_roots),
            ..self
        }
    }

    /// Returns the paths of the files that the grammar does not admit, in their order.
    #[must_use]
    pub fn not_admitted(&self) -> &[String] {
        &self.not_admitted
    }

    /// Returns the paths of the files with a statement left out at a cap, the rest of each read, in their order.
    #[must_use]
    pub fn capped(&self) -> &[String] {
        &self.capped
    }

    /// Returns how many missing imports the codebase as read keeps, one for each file, name and hop word (5.4 of `docs/spec/profile.md`).
    #[must_use]
    pub const fn missing_imports(&self) -> u64 {
        self.missing_imports
    }

    /// Returns what the tree holds and the codebase leaves out.
    #[must_use]
    pub const fn left_out(&self) -> &LeftOut {
        &self.left_out
    }

    /// Returns the paths of the `pyproject.toml` of the projects whose files state their layout in a form that is not read, in their order.
    #[must_use]
    pub fn stated_roots(&self) -> &[String] {
        &self.stated_roots
    }
}

/// Holds the profile of a graph: which state of the files it was read from, how many files of each kind it holds, its cycles, the largest first, and what was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    revision: Revision,
    files: Files,
    cycles: Vec<Cycle>,
    unread: Unread,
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
    pub(crate) fn of(
        revision: Revision,
        files: Files,
        mut cycles: Vec<Cycle>,
        unread: Unread,
    ) -> Self {
        cycles.sort_by(|left, right| {
            right
                .size()
                .cmp(&left.size())
                .then_with(|| left.files().cmp(right.files()))
        });
        cycles.dedup();
        Self {
            revision,
            files,
            cycles,
            unread,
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

    /// Returns what was not read.
    #[must_use]
    pub const fn unread(&self) -> &Unread {
        &self.unread
    }
}
