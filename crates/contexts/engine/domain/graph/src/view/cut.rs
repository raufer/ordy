// SPDX-License-Identifier: MIT OR Apache-2.0
//! A cut: edges that a view does not follow, each from a file to a file or into an external package, given by its two ends (1.35 of `docs/spec/rules.md`).

use std::collections::BTreeSet;

use crate::algo::Node;
use crate::id::{ExternalId, FileId, Role};

/// Edges that a view does not follow, each given by its two ends: a file,
/// and the file or the external package that it goes to. Every edge
/// between the two is cut, whatever its mechanism, its hop word and its
/// certainty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cut<R: Role> {
    /// The edges between two files.
    files: BTreeSet<(FileId<R>, FileId<R>)>,
    /// The edges into external packages.
    packages: BTreeSet<(FileId<R>, ExternalId<R>)>,
    /// The files that an edge cut leaves.
    leaving: BTreeSet<FileId<R>>,
    /// The files that an edge cut between two files goes to.
    entering: BTreeSet<FileId<R>>,
}

impl<R: Role> Cut<R> {
    /// Returns the cut of each edge from the file of each pair to its
    /// node, a file or an external package.
    #[must_use]
    pub fn of(edges: impl IntoIterator<Item = (FileId<R>, Node<R>)>) -> Self {
        let mut cut = Self {
            files: BTreeSet::new(),
            packages: BTreeSet::new(),
            leaving: BTreeSet::new(),
            entering: BTreeSet::new(),
        };
        for (from, to) in edges {
            cut.leaving.insert(from);
            match to {
                Node::File(file) => {
                    cut.files.insert((from, file));
                    cut.entering.insert(file);
                }
                Node::External(package) => {
                    cut.packages.insert((from, package));
                }
            }
        }
        cut
    }

    /// Returns whether the cut holds no edge.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.leaving.is_empty()
    }

    /// Returns the edges that the cut holds, each by its two ends: those
    /// between two files, then those into external packages, each in the
    /// order of their ends' ids.
    pub fn edges(&self) -> impl Iterator<Item = (FileId<R>, Node<R>)> + use<'_, R> {
        let files = self.files.iter().map(|(from, to)| (*from, Node::File(*to)));
        let packages = self
            .packages
            .iter()
            .map(|(from, to)| (*from, Node::External(*to)));
        files.chain(packages)
    }

    /// Returns whether the edges from `from` to the file `to` are cut.
    pub(crate) fn cuts(&self, from: FileId<R>, to: FileId<R>) -> bool {
        self.files.contains(&(from, to))
    }

    /// Returns whether the edges from `from` into `package` are cut.
    pub(crate) fn cuts_out(&self, from: FileId<R>, package: ExternalId<R>) -> bool {
        self.packages.contains(&(from, package))
    }

    /// Returns whether an edge from `file` is cut.
    pub(crate) fn leaves(&self, file: FileId<R>) -> bool {
        self.leaving.contains(&file)
    }

    /// Returns whether an edge between two files that goes to `file` is
    /// cut.
    pub(crate) fn enters(&self, file: FileId<R>) -> bool {
        self.entering.contains(&file)
    }
}
