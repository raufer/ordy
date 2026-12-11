// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a change owes against one base, each with why, and the whole chain of one.

use graph::{Base, Certainty, Edge, FileId, Head, Hop, Loads, Node, Set};

use crate::change::{Change, tests};
use crate::walk::{Near, followed, nearest, of};

/// One hop of a chain: the edge that it shows, of the base's graph or of the
/// head's. Before the last hop of a chain no file's edges differ, so each
/// other hop is an edge of both, and is given as the base's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// An edge of the base's graph.
    Base(Edge<Base>),
    /// An edge of the head's graph that the base's does not hold.
    Head(Edge<Head>),
}

impl Step {
    /// Returns how sure the graph is of the edge.
    #[must_use]
    pub const fn certainty(&self) -> Certainty {
        match self {
            Self::Base(edge) => edge.certainty,
            Self::Head(edge) => edge.certainty,
        }
    }

    /// Returns the hop word of the edge.
    #[must_use]
    pub const fn loads(&self) -> Loads {
        match self {
            Self::Base(edge) => edge.loads,
            Self::Head(edge) => edge.loads,
        }
    }
}

/// The file that a test's chain ends at, by its path, and why it ends there.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Start {
    /// A file that the change touches.
    Touched(String),
    /// A file that the change leaves alone and whose edges differ, none of
    /// those that differ going to a file that the change touches.
    Differing(String),
    /// A file that may load any file, and so one that the change touches.
    LoadsAny(String),
}

impl Start {
    /// Returns the file's path.
    #[must_use]
    pub fn path(&self) -> &str {
        match self {
            Self::Touched(path) | Self::Differing(path) | Self::LoadsAny(path) => path,
        }
    }
}

/// Why a change owes a test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The change touches the test itself.
    Changed,
    /// The test reaches a start, by a chain.
    Reached {
        /// How sure the chain is: possible where a hop of it is, or where it
        /// ends at a file that may load any file.
        certainty: Certainty,
        /// How many hops the chain has.
        hops: usize,
        /// Where the chain ends.
        start: Start,
    },
}

impl Reason {
    /// Returns what two reasons of one test are compared by, the first
    /// before the other: that the change touches it; then a chain to a start
    /// before one to a file that may load any file; then, as of one base, a
    /// certain chain, the shorter; then one that ends at a file that the
    /// change touches before one that ends at a file that it leaves alone,
    /// as [`Start`]'s order has them; then the one whose end comes first by
    /// path (2.8 of `docs/spec/impact.md`).
    pub(crate) fn rank(&self) -> Option<(bool, Certainty, usize, &Start)> {
        match self {
            Self::Changed => None,
            Self::Reached {
                certainty,
                hops,
                start,
            } => {
                let any = matches!(start, Start::LoadsAny(_));
                Some((any, *certainty, *hops, start))
            }
        }
    }
}

/// A test that a change owes, with why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owed {
    /// The path of the test module.
    pub path: String,
    /// Why the change owes it.
    pub reason: Reason,
    /// The place, in the list that [`select`](crate::select) was given, of
    /// the change against the base that the reason is read against.
    pub against: usize,
}

/// The chain from a test to the start that it ends at.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chain {
    /// Its hops, from the test on: none where the test is the start.
    pub steps: Vec<Step>,
    /// Where it ends.
    pub start: Start,
}

impl Chain {
    /// Returns how sure the chain is: possible where a hop of it is, or
    /// where it ends at a file that may load any file.
    #[must_use]
    pub fn certainty(&self) -> Certainty {
        match self.start {
            Start::LoadsAny(_) => Certainty::Possible,
            Start::Touched(_) | Start::Differing(_) => self
                .steps
                .iter()
                .map(Step::certainty)
                .max()
                .unwrap_or(Certainty::Certain),
        }
    }
}

impl Change<'_, '_, '_> {
    /// Returns each test of the head that the change owes against this base,
    /// with why, in the order of their paths, from one walk on the base's
    /// graph: before the first start of a route no file's edges differ, so a
    /// route to a start on either graph is, up to there, on both (2.4 of
    /// `docs/spec/impact.md`).
    #[must_use]
    pub fn owed(&self) -> Vec<(String, Reason)> {
        let (base, head) = (self.aligned.base(), self.aligned.head());
        let asked: Vec<(FileId<Base>, &str)> = tests(&head)
            .filter(|(_, path)| !self.touched.contains(path))
            .filter_map(|(file, path)| Some((self.aligned.base_file(file)?, path)))
            .collect();
        let files: Vec<FileId<Base>> = asked.iter().map(|(file, _)| *file).collect();
        let to_start = nearest(&base, &self.starts(), &files);
        let to_any = if self.loads_any.is_empty() {
            Vec::new()
        } else {
            nearest(&base, &self.loads_any, &files)
        };
        let reached = asked.iter().filter_map(|(file, path)| {
            let reason = match (of(&to_start, *file), of(&to_any, *file)) {
                (Some(near), _) => self.reached(near),
                (None, Some(near)) => Reason::Reached {
                    certainty: Certainty::Possible,
                    hops: near.hops,
                    start: Start::LoadsAny(self.named(near.end)),
                },
                (None, None) => return None,
            };
            Some(((*path).to_owned(), reason))
        });
        let changed = tests(&head)
            .filter(|(_, path)| self.touched.contains(path))
            .map(|(_, path)| (path.to_owned(), Reason::Changed));
        let mut owed: Vec<(String, Reason)> = reached.chain(changed).collect();
        owed.sort_by(|(one, _), (other, _)| one.cmp(other));
        owed
    }

    /// Returns the whole chain of the test at `path`, whose ends, hops and
    /// certainty [`Change::owed`] gives; none for a test that the change
    /// touches, does not owe or that the base does not hold.
    #[must_use]
    pub fn chain(&self, path: &str) -> Option<Chain> {
        if self.touched.contains(path) {
            return None;
        }
        let base = self.aligned.base();
        let from = Set::of_files([base.file(path)?], []);
        let none = Set::of_files([], []);
        let to = |files: &mut dyn Iterator<Item = FileId<Base>>| {
            base.witness(&from, &Set::of_files(files, []), &followed(), &none)
        };
        let (witness, starts) = match to(&mut self.starts().into_iter()) {
            Some(witness) => (witness, true),
            None => (to(&mut self.loads_any.iter().copied())?, false),
        };
        let Node::File(end) = witness.end() else {
            return None;
        };
        let mut steps: Vec<Step> = witness
            .hops
            .iter()
            .filter_map(|hop| match hop {
                Hop::File(edge) => Some(Step::Base(*edge)),
                Hop::External(_) | Hop::Missing(_) => None,
            })
            .collect();
        let start = if starts {
            let (further, start) = self.ended(end);
            steps.extend(further);
            start
        } else {
            Start::LoadsAny(self.named(end))
        };
        Some(Chain { steps, start })
    }

    /// Returns why a test is owed whose chain to the nearest start is
    /// `near`, the hop that goes on from it told with it.
    fn reached(&self, near: Near) -> Reason {
        let (further, start) = self.ended(near.end);
        let further = further.map(|step| step.certainty());
        Reason::Reached {
            certainty: near.certainty.max(further.unwrap_or(near.certainty)),
            hops: near.hops + usize::from(further.is_some()),
            start,
        }
    }

    /// Returns where a chain that comes to the start `end` ends, with the
    /// hop that it goes on by: at `end` where the change touches it; else
    /// at the file that the change touches which an edge of `end` that
    /// differs goes to; and at `end` where none does (2.6 of
    /// `docs/spec/impact.md`).
    fn ended(&self, end: FileId<Base>) -> (Option<Step>, Start) {
        let Some(further) = self.differing.get(&end) else {
            return (None, Start::Touched(self.named(end)));
        };
        let Some(step) = further else {
            return (None, Start::Differing(self.named(end)));
        };
        let path = match step {
            Step::Base(edge) => self.aligned.base().path(edge.to),
            Step::Head(edge) => self.aligned.head().path(edge.to),
        };
        let path = path.unwrap_or_default().to_owned();
        (Some(*step), Start::Touched(path))
    }

    /// Returns the path of `file`, a file of the base.
    fn named(&self, file: FileId<Base>) -> String {
        let path = self.aligned.base().path(file);
        path.unwrap_or_default().to_owned()
    }
}
