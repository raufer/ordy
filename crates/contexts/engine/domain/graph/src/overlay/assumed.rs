// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller assumes of a frozen graph: imports cut, imports and files added, and a file's edges given whole.

use std::collections::{BTreeMap, BTreeSet};

use super::error::OverlayError;
use crate::link::{Entering, Row};

/// What a caller assumes of a frozen graph: imports cut away, imports
/// added, files added that the graph does not hold, and the edges and the
/// edges into external packages of a file given whole.
///
/// A cut from `a` to `b` takes away every edge from the file `a` to the
/// file `b`, whatever its mechanism, its hop word and its certainty. An
/// import added from `a` to `b` is an edge, certain, at import, by an import
/// statement and with no line; a path that it names where the graph holds
/// no file is a file added. A file added is of the kind that its path gives,
/// as [`kind`](crate::kind()) reads it, and has no module name and no unit;
/// a file added that the graph holds is the graph's, as it is. The cuts are
/// taken from the graph's edges before the imports are added, so that a pair
/// both cut and added holds the edge added alone. A file whose edges are
/// given whole keeps none of the graph's: it has the edges given, with the
/// imports added from it. The overlay keeps each
/// thing once, in order, so that what is assumed never depends on the
/// order in which it was said. [`Graph::overlaid`](crate::Graph::overlaid)
/// writes the graph that it assumes.
///
/// A path is refused as it is said, [`OverlayError::NoPath`], where it is
/// no path of a file of a codebase: empty; opening or ending with `/`; with
/// an empty name, or a name `.` or `..`, between two `/`; or holding the
/// byte 0. A file and a folder at one path are refused where the overlay
/// is written, [`OverlayError::Nested`].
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
/// overlay.cut("app.py", "billing/ledger.py")?;
/// overlay.add("app.py", "billing/refunds.py")?;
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
    /// The files whose edges are given whole, each with its edges.
    pub(super) edges: BTreeMap<Box<str>, BTreeSet<Row>>,
    /// The files whose edges into external packages are given whole, each
    /// with them.
    pub(super) entering: BTreeMap<Box<str>, BTreeSet<Entering>>,
}

impl Overlay {
    /// Assumes away every edge from the file at `from` to the file at `to`.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from` or `to`, the first of
    /// them that is no path of a file of a codebase; the overlay is then as
    /// it was.
    pub fn cut(&mut self, from: &str, to: &str) -> Result<(), OverlayError> {
        let pair = (path(from)?, path(to)?);
        self.cuts.insert(pair);
        Ok(())
    }

    /// Assumes an import from the file at `from` of the file at `to`:
    /// an edge, certain, at import, by an import statement and with no
    /// line; and each of the two files, where the graph holds none at its
    /// path.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from` or `to`, the first of
    /// them that is no path of a file of a codebase; the overlay is then as
    /// it was.
    pub fn add(&mut self, from: &str, to: &str) -> Result<(), OverlayError> {
        let pair = (path(from)?, path(to)?);
        self.adds.insert(pair);
        Ok(())
    }

    /// Assumes a file at `path`, where the graph holds none there.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `path` is no path of a file of
    /// a codebase; the overlay is then as it was.
    pub fn file(&mut self, path: &str) -> Result<(), OverlayError> {
        let path = self::path(path)?;
        self.files.insert(path);
        Ok(())
    }

    /// Assumes that the file at `from` has the edges `edges`, each its
    /// target's path, its certainty, its hop word, its mechanism's label and
    /// its line, in place of every edge that the graph gives it, as a freeze
    /// keeps them (2.3 and 2.32 of `docs/spec/graph.md`); the imports added
    /// from it are added to them, and a cut from it cuts nothing. A path of
    /// them where the graph holds no file is a file added. Its edges into
    /// external packages, its missing imports and its module name stay the
    /// graph's. Given twice, the edges given last are kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] for `from`, or else the first
    /// target of `edges`, that is no path of a file of a codebase; the
    /// overlay is then as it was.
    pub fn edges(&mut self, from: &str, edges: BTreeSet<Row>) -> Result<(), OverlayError> {
        let from = path(from)?;
        for (to, ..) in &edges {
            path(to)?;
        }
        self.edges.insert(from, edges);
        Ok(())
    }

    /// Assumes that the file at `from` has the edges into external packages
    /// `edges`, each the package's name, its hop word and its line, in place
    /// of every one that the graph gives it, as a freeze keeps them: of one
    /// package and hop word given more than once, the least line, a line
    /// before none. Where the graph holds no file at `from`, it is a file
    /// added. A package that only the edges given away went into is named no
    /// more. Given twice, the edges given last are kept.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::NoPath`] where `from` is no path of a file of
    /// a codebase; the overlay is then as it was. A package that names none
    /// is refused where the overlay is written.
    pub fn externals(&mut self, from: &str, edges: BTreeSet<Entering>) -> Result<(), OverlayError> {
        let from = path(from)?;
        self.entering.insert(from, edges);
        Ok(())
    }

    /// Returns whether the overlay assumes nothing: no cut, no import, no
    /// file, and no file's edges or edges into external packages.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        let given = self.edges.is_empty() && self.entering.is_empty();
        self.cuts.is_empty() && self.adds.is_empty() && self.files.is_empty() && given
    }
}

/// Returns `text` as a path of a file of a codebase: the names of the
/// folders from its top down to the file, and the file's own, joined by `/`
/// (1.1 of `docs/spec/graph.md`), none of them empty, `.` or `..`, and no
/// byte 0 in any.
///
/// # Errors
///
/// Returns [`OverlayError::NoPath`] with `text` where it is no such path.
fn path(text: &str) -> Result<Box<str>, OverlayError> {
    let named = |name: &str| !matches!(name, "" | "." | "..") && !name.contains('\0');
    if text.split('/').all(named) {
        Ok(text.into())
    } else {
        Err(OverlayError::NoPath {
            path: text.to_owned(),
        })
    }
}
