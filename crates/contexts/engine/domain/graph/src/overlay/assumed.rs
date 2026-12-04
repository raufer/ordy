// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller assumes of a frozen graph: imports cut, imports and files added.

use std::collections::BTreeSet;

/// What a caller assumes of a frozen graph: imports cut away, imports
/// added, and files added that the graph does not hold.
///
/// A cut from `a` to `b` takes away every edge from the file `a` to the
/// file `b`, whatever its mechanism, its hop word and its certainty. An
/// import added from `a` to `b` is an edge, certain, at import, by an import
/// statement and with no line; a path that it names where the graph holds
/// no file is a file added. A file added is of the kind that its path gives,
/// as [`kind`](crate::kind()) reads it, and has no module name and no unit;
/// a file added that the graph holds is the graph's, as it is. The cuts are
/// taken from the graph's edges before the imports are added, so that a pair
/// both cut and added holds the edge added alone. The overlay keeps each
/// thing once, in order, so that what is assumed never depends on the
/// order in which it was said. [`Graph::overlaid`](crate::Graph::overlaid)
/// writes the graph that it assumes.
///
/// # Examples
///
/// ```
/// use ordy_graph::{Builder, Certainty, Graph, Head, Kind, Loads, Overlay};
///
/// let mut builder = Builder::default();
/// builder.file("app.py", Kind::Source);
/// builder.file("billing/ledger.py", Kind::Source);
/// builder.edge(
///     "app.py",
///     "billing/ledger.py",
///     Certainty::Certain,
///     Loads::AtImport,
///     "import statement",
///     None,
/// );
/// let snapshot = builder.freeze()?;
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let mut overlay = Overlay::default();
/// overlay.cut("app.py", "billing/ledger.py");
/// overlay.add("app.py", "billing/refunds.py");
/// let overlaid = graph.overlaid(&overlay)?;
///
/// let assumed: Graph<'_, Head> = Graph::of(&overlaid);
/// let app = assumed.file("app.py").ok_or("the graph holds the file")?;
/// let loaded: Vec<_> = assumed
///     .edges_from(app)
///     .filter_map(|edge| assumed.path(edge.to))
///     .collect();
/// assert_eq!(loaded, ["billing/refunds.py"]);
/// assert_eq!(assumed.files().len(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Overlay {
    /// The pairs cut, each its two paths.
    pub(super) cuts: BTreeSet<(Box<str>, Box<str>)>,
    /// The imports added, each its two paths.
    pub(super) adds: BTreeSet<(Box<str>, Box<str>)>,
    /// The files added.
    pub(super) files: BTreeSet<Box<str>>,
}

impl Overlay {
    /// Assumes away every edge from the file at `from` to the file at `to`.
    pub fn cut(&mut self, from: &str, to: &str) {
        self.cuts.insert((from.into(), to.into()));
    }

    /// Assumes an import from the file at `from` of the file at `to`:
    /// an edge, certain, at import, by an import statement and with no
    /// line; and each of the two files, where the graph holds none at its
    /// path.
    pub fn add(&mut self, from: &str, to: &str) {
        self.adds.insert((from.into(), to.into()));
    }

    /// Assumes a file at `path`, where the graph holds none there.
    pub fn file(&mut self, path: &str) {
        self.files.insert(path.into());
    }

    /// Returns whether the overlay assumes nothing: no cut, no import and
    /// no file.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cuts.is_empty() && self.adds.is_empty() && self.files.is_empty()
    }
}
