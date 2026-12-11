// SPDX-License-Identifier: MIT OR Apache-2.0
//! One change as the graph sees it, against one base: the two graphs aligned, the files that it touches, its starts, and the hop that joins a start that it leaves alone to a file that it touches.

use std::collections::{BTreeMap, BTreeSet};

use graph::{Alignment, Base, Certainty, FileId, Graph, Head, Loads};

use crate::owed::Step;

/// One change against one base: the base's graph aligned with the head's,
/// and what the change does to the files of the two.
#[derive(Clone, Debug)]
pub struct Change<'a, 'base, 'head> {
    /// The base's graph and the head's, their files paired by their paths.
    pub(crate) aligned: &'a Alignment<'base, 'head>,
    /// The path of each file of either graph that the change touches.
    pub(crate) touched: BTreeSet<&'a str>,
    /// The files of the base that may load any file.
    pub(crate) loads_any: BTreeSet<FileId<Base>>,
    /// The files that the change leaves alone and whose edges differ
    /// between the two graphs, each with the edge that differs and joins it
    /// to a file that the change touches, where one does.
    pub(crate) differing: BTreeMap<FileId<Base>, Option<Step>>,
}

/// The graph that alone holds an edge that differs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Holds {
    /// The head's: the change brought the edge.
    Head,
    /// The base's: the edge went away.
    Base,
}

/// What an edge that differs is chosen by, the least first: a certain one,
/// then the head's, then by the path of the file that it goes to, its hop
/// word and its mechanism's label (2.6 of `docs/spec/impact.md`).
type Rank<'g> = (Certainty, Holds, &'g str, Loads, &'g str);

impl<'a, 'base, 'head> Change<'a, 'base, 'head> {
    /// Returns the change of the two graphs of `aligned`, whose files are
    /// paired by their paths alone: `touched` the paths of the files that it
    /// adds, removes or edits, and `loads_any` those of the files that may
    /// load any file. Of `loads_any`, a file that the change touches, or
    /// that the base does not hold, is passed over.
    #[must_use]
    pub fn new(
        aligned: &'a Alignment<'base, 'head>,
        touched: impl IntoIterator<Item = &'a str>,
        loads_any: impl IntoIterator<Item = &'a str>,
    ) -> Self {
        let touched: BTreeSet<&str> = touched.into_iter().collect();
        let base = aligned.base();
        let loads_any = loads_any
            .into_iter()
            .filter(|path| !touched.contains(path))
            .filter_map(|path| base.file(path))
            .collect();
        let differing = differing(aligned, &touched);
        Self {
            aligned,
            touched,
            loads_any,
            differing,
        }
    }

    /// Returns the base's graph, whose edges a chain's steps are, save one
    /// that the change brought.
    #[must_use]
    pub const fn base(&self) -> Graph<'base, Base> {
        self.aligned.base()
    }

    /// Returns the starts that the base holds: the files that the change
    /// touches, and those that it leaves alone and whose edges differ.
    pub(crate) fn starts(&self) -> BTreeSet<FileId<Base>> {
        let base = self.aligned.base();
        self.touched
            .iter()
            .filter_map(|path| base.file(path))
            .chain(self.differing.keys().copied())
            .collect()
    }
}

/// Returns the files that both graphs of `aligned` hold, that are not in
/// `touched`, and whose edges, into files or into external packages, differ
/// between the two, each with the edge that joins it to a file of `touched`,
/// the least as [`Rank`] orders them, where one that differs does.
fn differing(
    aligned: &Alignment<'_, '_>,
    touched: &BTreeSet<&str>,
) -> BTreeMap<FileId<Base>, Option<Step>> {
    let (base, head) = (aligned.base(), aligned.head());
    let difference = aligned.difference();
    let added = difference.added.iter().map(|edge| {
        let label = head.label(edge.mechanism).unwrap_or_default();
        let to = head.path(edge.to).filter(|path| touched.contains(path));
        let rank = to.map(|to| (edge.certainty, Holds::Head, to, edge.loads, label));
        let further = rank.map(|rank| (rank, Step::Head(*edge)));
        (aligned.base_file(edge.from), further)
    });
    let removed = difference.removed.iter().map(|edge| {
        let label = base.label(edge.mechanism).unwrap_or_default();
        let to = base.path(edge.to).filter(|path| touched.contains(path));
        let rank = to.map(|to| (edge.certainty, Holds::Base, to, edge.loads, label));
        let further = rank.map(|rank| (rank, Step::Base(*edge)));
        (Some(edge.from), further)
    });
    let added_outside = difference.added_externals.iter();
    let added_outside = added_outside.map(|edge| (aligned.base_file(edge.from), None));
    let removed_outside = difference.removed_externals.iter();
    let removed_outside = removed_outside.map(|edge| (Some(edge.from), None));
    let outside = added_outside.chain(removed_outside);

    let mut found: BTreeMap<FileId<Base>, Option<(Rank<'_>, Step)>> = BTreeMap::new();
    for (file, further) in added.chain(removed).chain(outside) {
        let alone = |file: &FileId<Base>| {
            let touched = base.path(*file).is_none_or(|path| touched.contains(path));
            !touched && aligned.head_file(*file).is_some()
        };
        let Some(file) = file.filter(alone) else {
            continue;
        };
        let least = found.entry(file).or_default();
        if let Some(further) = further
            && least.as_ref().is_none_or(|(rank, _)| further.0 < *rank)
        {
            *least = Some(further);
        }
    }
    found
        .into_iter()
        .map(|(file, further)| (file, further.map(|(_, step)| step)))
        .collect()
}

/// Returns the test modules of `head`, each with its path, in the order of
/// their paths (2.63 of `docs/spec/graph.md`).
pub(crate) fn tests<'g>(
    head: &'g Graph<'_, Head>,
) -> impl Iterator<Item = (FileId<Head>, &'g str)> {
    head.files()
        .filter_map(|file| Some((file, head.path(file)?)))
        .filter(|(_, path)| graph::test_module(path))
}
