// SPDX-License-Identifier: MIT OR Apache-2.0
//! The content of a graph as it is given: files, module names, edges and units, in any order.

use super::intern::Interner;
use crate::edge::{Certainty, Loads};
use crate::kind::Kind;

/// What was given of the kind of a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Given {
    /// Nothing: the path is named by an edge, a unit or a module name
    /// alone, and is no file.
    Nothing,
    /// One kind: the path is a file of that kind.
    One(Kind),
    /// Both kinds.
    Both,
}

/// An edge as it is given: its two paths and its label by their numbers.
#[derive(Clone, Copy, Debug)]
pub(super) struct Drawn {
    /// The path that the edge goes from.
    pub(super) from: u32,
    /// The path that it goes to.
    pub(super) to: u32,
    /// The label of its mechanism.
    pub(super) label: u32,
    /// How sure the graph is of it.
    pub(super) certainty: Certainty,
    /// When its target loads.
    pub(super) loads: Loads,
}

/// Takes the content of a graph in any order, and freezes it.
///
/// The files, the module names, the edges and the units may arrive in any
/// order, an edge before its files and a file twice: only what was given
/// counts, never when. [`Builder::freeze`] gives the snapshot, the same
/// bytes for the same content.
///
/// # Examples
///
/// ```
/// use importa_graph::{Builder, Certainty, Graph, Head, Kind, Loads};
///
/// let mut builder = Builder::default();
/// builder.edge(
///     "app.py",
///     "billing/ledger.py",
///     Certainty::Certain,
///     Loads::AtImport,
///     "import statement",
/// );
/// builder.file("billing/ledger.py", Kind::Source);
/// builder.file("app.py", Kind::Source);
/// let snapshot = builder.freeze()?;
///
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
/// let paths: Vec<_> = graph.files().filter_map(|file| graph.path(file)).collect();
/// assert_eq!(paths, ["app.py", "billing/ledger.py"]);
/// # Ok::<(), importa_graph::BuildError>(())
/// ```
#[derive(Clone, Debug, Default)]
pub struct Builder {
    /// Every path that a file, an edge, a unit or a module name gave.
    pub(super) paths: Interner,
    /// What was given of the kind of each path, at the path's number.
    pub(super) kinds: Vec<Given>,
    /// Every label that an edge gave.
    pub(super) labels: Interner,
    /// The edges.
    pub(super) edges: Vec<Drawn>,
    /// The units: each name, and its paths.
    pub(super) units: Vec<(Box<str>, Vec<u32>)>,
    /// The module names: each path, and the name given to it.
    pub(super) modules: Vec<(u32, Box<str>)>,
    /// Whether more texts were given than a number of 4 bytes counts.
    pub(super) full: bool,
}

impl Builder {
    /// Gives the file at `path`, of `kind`. A file given twice is one file.
    pub fn file(&mut self, path: &str, kind: Kind) {
        let Some(at) = self.path(path).and_then(|path| usize::try_from(path).ok()) else {
            return;
        };
        if let Some(given) = self.kinds.get_mut(at) {
            *given = match *given {
                Given::Nothing => Given::One(kind),
                Given::One(before) if before == kind => Given::One(kind),
                Given::One(_) | Given::Both => Given::Both,
            };
        }
    }

    /// Gives the file at `path` its module name, `name`: the dotted name by
    /// which an import statement names the file, one or more parts joined
    /// by dots, none of them empty. The name is kept as it is given, and
    /// nothing is read from the path.
    pub fn module(&mut self, path: &str, name: &str) {
        if let Some(path) = self.path(path) {
            self.modules.push((path, name.into()));
        }
    }

    /// Gives an edge from the file at `from` to the file at `to`, of
    /// `certainty`, whose target `loads` so, known by the mechanism whose
    /// label is `mechanism`. An edge given twice is one edge, and one given
    /// as certain and as possible is certain.
    pub fn edge(
        &mut self,
        from: &str,
        to: &str,
        certainty: Certainty,
        loads: Loads,
        mechanism: &str,
    ) {
        let label = self.labels.number(mechanism);
        let (Some(from), Some(to), Some(label)) = (self.path(from), self.path(to), label) else {
            self.full = true;
            return;
        };
        self.edges.push(Drawn {
            from,
            to,
            label,
            certainty,
            loads,
        });
    }

    /// Gives the unit `name`, which holds the files at `files`.
    pub fn unit(&mut self, name: &str, files: &[&str]) {
        let files = files.iter().filter_map(|file| self.path(file)).collect();
        self.units.push((name.into(), files));
    }

    /// Returns the number of `path`, and notes where no number is left.
    fn path(&mut self, path: &str) -> Option<u32> {
        let number = self.paths.number(path);
        if number.is_none() {
            self.full = true;
        }
        if self.kinds.len() < self.paths.len() {
            self.kinds.push(Given::Nothing);
        }
        number
    }
}
