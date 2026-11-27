// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written read into its edges, the edges into its external packages, and each file's missing imports, each with the line that it keeps (2.21 to 2.27 and 2.29 to 2.35 of `docs/spec/graph.md`).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, File, IMPORT_STATEMENT, Loads};

use super::codebase::{Codebase, Import, Imported, Origin};
use super::lookup::{Given, Looked, look_up};
use super::names::package;

/// The label of an edge to a package that Python loads on the way to the
/// module that a statement names (2.13, 2.22).
pub const PARENT_PACKAGE: &str = "parent package";

/// An edge into an external package, a node that is no file: certain, by an
/// import statement (2.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct External {
    /// The file whose statement names the package.
    pub file: File,
    /// The package's import root: the first part of the name.
    pub package: String,
    /// The hop word of where the statement stands.
    pub loads: Loads,
}

/// A statement of a file that names an external package: one for each
/// statement and each package that it names, kept so that the
/// statements that name a package can be counted (2.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entering {
    /// The file whose statement names the package.
    pub file: File,
    /// The package's import root.
    pub package: String,
    /// The statement's number in its file, where the caller gives one
    /// (2.18).
    pub statement: Option<NonZeroU32>,
}

/// A missing import of a file: a name that a statement looks up, which
/// the codebase holds in part and no further, or a relative name that
/// names nothing; one for each file, name and hop word, however many
/// statements write it (2.27).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Missing {
    /// The file whose statements write it.
    pub file: File,
    /// The dotted name that was looked up, or, for a relative name that
    /// names nothing, its dots, the module named after them and the name
    /// imported, joined by a dot: `.a.x` for `from .a import x`, `.x` for
    /// `from . import x`, and the dots and the module for a star.
    pub name: String,
    /// The hop word of where its statements stand.
    pub loads: Loads,
}

/// A statement of a file that writes a missing import: one for each
/// statement and each missing import that it writes, kept beside the
/// missing imports so that the statements that write them can be counted
/// (2.18, 2.27).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Writing {
    /// The file whose statement writes the missing import.
    pub file: File,
    /// The missing import's name, as [`Missing`] keeps it.
    pub name: String,
    /// The statement's number in its file, where the caller gives one
    /// (2.18).
    pub statement: Option<NonZeroU32>,
}

/// A codebase as read: what a codebase as written is read into (2.21 to
/// 2.27), and the line that each thing read keeps (2.29 to 2.35).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AsRead {
    /// The edges between files, each once, in their order: each certain,
    /// save the one that 2.24 gives as possible.
    pub edges: Vec<Edge>,
    /// The edges into external packages.
    pub external: BTreeSet<External>,
    /// The statements that name an external package, each with the
    /// package.
    pub entering: BTreeSet<Entering>,
    /// Each file's missing imports.
    pub missing: BTreeSet<Missing>,
    /// The statements that write a missing import, each with its name.
    pub writing: BTreeSet<Writing>,
    /// The line that each edge between files keeps, by the edge as it is
    /// kept: the line of the first statement that gives it so (2.32). An
    /// edge has no entry where no import that gives it so has a line,
    /// which is this model's own rule for an import that it is given with
    /// no line, and no statement of the page.
    pub lines: BTreeMap<Edge, NonZeroU32>,
    /// The line that each edge into an external package keeps: the least
    /// line of the statements that give it (2.32).
    pub external_lines: BTreeMap<External, NonZeroU32>,
    /// The line that each missing import keeps: the least line of the
    /// statements that write it (2.35).
    pub missing_lines: BTreeMap<Missing, NonZeroU32>,
}

/// How an edge between files is kept while a codebase is read: how sure,
/// and the line of the first statement that gives it so (2.3, 2.32); no
/// line where every import that gives it so was given with none.
type Kept = (Certainty, Option<NonZeroU32>);

/// Returns the earlier of two lines, a line before none.
fn earlier(one: Option<NonZeroU32>, other: Option<NonZeroU32>) -> Option<NonZeroU32> {
    match (one, other) {
        (Some(one), Some(other)) => Some(one.min(other)),
        (line, None) | (None, line) => line,
    }
}

/// Returns how an edge that is `kept` so, and `given` once more, is kept
/// (2.3, 2.32): as certain where either gives it as certain, with the
/// earliest line of the statements that give it as it is kept. So the line
/// of a statement that gives the edge as possible is never the line of an
/// edge kept as certain.
fn first(kept: Kept, given: Kept) -> Kept {
    match kept.0.cmp(&given.0) {
        Ordering::Less => kept,
        Ordering::Greater => given,
        Ordering::Equal => (kept.0, earlier(kept.1, given.1)),
    }
}

/// Keeps `line` as the line of `kept` in `lines`, unless an earlier one is
/// kept there or the line is none.
fn keep_line<K: Ord>(lines: &mut BTreeMap<K, NonZeroU32>, kept: K, line: Option<NonZeroU32>) {
    if let Some(line) = line {
        lines
            .entry(kept)
            .and_modify(|held| *held = (*held).min(line))
            .or_insert(line);
    }
}

/// Returns the dotted name that `origin` names, written in `file`: the
/// name itself where it is written from the top; and for a relative name
/// the file's package, less one part fewer than the level's count, and
/// then what follows the dots (2.23). `Err` holds the dots and the module
/// named after them, where the file has no package or the level drops
/// every part.
fn from_the_top(origin: &Origin, file: &str, codebase: &Codebase) -> Result<String, String> {
    match origin {
        Origin::Absolute { module } => Ok(module.clone()),
        Origin::Relative { level, module } => {
            let dots = usize::try_from(level.get()).unwrap_or(usize::MAX);
            let written = || format!("{}{}", ".".repeat(dots), module.as_deref().unwrap_or(""));
            let package = package(file, codebase).ok_or_else(written)?;
            let parts: Vec<&str> = package.split('.').collect();
            let kept = parts.len().checked_sub(dots - 1).filter(|kept| *kept > 0);
            let mut name: Vec<&str> = parts
                .get(..kept.ok_or_else(written)?)
                .ok_or_else(written)?
                .to_vec();
            name.extend(module.as_deref());
            Ok(name.join("."))
        }
    }
}

/// Returns the name that `imported`, written in `file`, is looked up by,
/// and what it gives: the whole name of `import a.b.c`; for `from a.b
/// import c`, `a.b.c` where it gives a file or a package with no file, and
/// `a.b` where that one gives a file (2.17, 2.21); for a star, `a.b`.
/// `Err` holds a relative name that names nothing, by its dots, the module
/// named after them and the name imported (2.23, 2.27).
fn target(
    imported: &Imported,
    file: &str,
    codebase: &Codebase,
) -> Result<(String, Looked), String> {
    match imported {
        Imported::Module { module } => Ok((module.clone(), look_up(module, codebase))),
        Imported::Star { origin } => {
            let name = from_the_top(origin, file, codebase)?;
            let looked = look_up(&name, codebase);
            Ok((name, looked))
        }
        Imported::Name { origin, name } => {
            let module = from_the_top(origin, file, codebase)
                .map_err(|written| format!("{written}{}{name}", dot(&written)))?;
            let whole = format!("{module}.{name}");
            let looked = look_up(&whole, codebase);
            if looked.gives == Given::Nothing {
                let of_module = look_up(&module, codebase);
                if matches!(of_module.gives, Given::File(_)) {
                    return Ok((module, of_module));
                }
            }
            Ok((whole, looked))
        }
    }
}

/// Returns the certainty of the edge by which `imported`, written in
/// `file`, names the file `named` (2.24): possible where it is `from a.b
/// import c` that names the file of `a.b.c`, and the file of `a.b` makes
/// the name `c` at its top level without loading `a.b.c`; and certain
/// otherwise. A file makes the name so where the codebase gives it as
/// bound, where the file holds a star import that stands at import, and
/// where it binds `__getattr__`;
/// and it loads `a.b.c` where a statement of its own that stands at import
/// names that file or loads it on the way.
fn certainty(imported: &Imported, file: &str, named: &File, codebase: &Codebase) -> Certainty {
    let Imported::Name { origin, name } = imported else {
        return Certainty::Certain;
    };
    let Ok(module) = from_the_top(origin, file, codebase) else {
        return Certainty::Certain;
    };
    let whole = look_up(&format!("{module}.{name}"), codebase).gives;
    let Given::File(binder) = look_up(&module, codebase).gives else {
        return Certainty::Certain;
    };
    if whole != Given::File(named.clone()) {
        return Certainty::Certain;
    }
    let own = || {
        codebase
            .imports
            .iter()
            .filter(|(holder, import)| *holder == binder && import.loads == Loads::AtImport)
    };
    let loads = own().any(|(holder, import)| {
        target(&import.imported, holder, codebase).is_ok_and(|(_, looked)| {
            looked.gives == Given::File(named.clone()) || looked.on_the_way.contains(named)
        })
    });
    let binds = |bound: &str| codebase.binds.contains(&(binder.clone(), bound.to_owned()));
    let star = own().any(|(_, import)| matches!(import.imported, Imported::Star { .. }));
    if !loads && (binds(name) || binds("__getattr__") || star) {
        Certainty::Possible
    } else {
        Certainty::Certain
    }
}

/// Returns the dot that joins a name to `written`, a relative name as
/// written: none after its dots alone.
fn dot(written: &str) -> &'static str {
    if written.ends_with('.') { "" } else { "." }
}

impl AsRead {
    /// Keeps the missing import `name` that `import`, written in `file`,
    /// writes (2.27): once for its file, its name and its hop word, with
    /// the least line of the statements that write it (2.35), and the
    /// statement beside it.
    fn write(&mut self, file: &File, import: &Import, name: String) {
        self.writing.insert(Writing {
            file: file.clone(),
            name: name.clone(),
            statement: import.statement,
        });
        let missing = Missing {
            file: file.clone(),
            name,
            loads: import.loads,
        };
        keep_line(&mut self.missing_lines, missing.clone(), import.line);
        self.missing.insert(missing);
    }

    /// Keeps the edge from `file` into the external package `package`,
    /// which `import` names (2.26): once for its hop word, with the least
    /// line of the statements that give it (2.31, 2.32), and the statement
    /// beside it.
    fn enter(&mut self, file: &File, import: &Import, package: String) {
        self.entering.insert(Entering {
            file: file.clone(),
            package: package.clone(),
            statement: import.statement,
        });
        let external = External {
            file: file.clone(),
            package,
            loads: import.loads,
        };
        keep_line(&mut self.external_lines, external.clone(), import.line);
        self.external.insert(external);
    }

    /// Returns the external packages of the reading, each a node named by
    /// its import root (2.26).
    #[must_use]
    pub fn packages(&self) -> BTreeSet<String> {
        self.external
            .iter()
            .map(|edge| edge.package.clone())
            .collect()
    }
}

/// The edges between files in their order, and the line that each keeps.
type Listed = (Vec<Edge>, BTreeMap<Edge, NonZeroU32>);

/// Returns the edges that `read` keeps, each with its certainty, as a list
/// in their order, and beside them the line of each edge that keeps one.
fn listed(edges: BTreeMap<(&File, File, Loads, &str), Kept>) -> Listed {
    let mut lines = BTreeMap::new();
    let mut edges: Vec<Edge> = edges
        .into_iter()
        .map(|((from, to, loads, mechanism), (certainty, line))| {
            let edge = Edge::known(from, &to, certainty, loads, mechanism);
            keep_line(&mut lines, edge.clone(), line);
            edge
        })
        .collect();
    edges.sort();
    (edges, lines)
}

/// Returns `codebase` read into its edges (2.21 to 2.25), the edges into
/// its external packages (2.26) and each file's missing imports (2.27),
/// each with the line that it keeps (2.29 to 2.35).
/// Each import gives an edge by an import statement to the file that it
/// names, and an edge by a parent package to each file on the way; a
/// missing import names the last file that its name gives on the way; no
/// edge goes from a file to itself; and an edge read once as certain and
/// once as possible is certain (2.3). Each edge keeps the line of the
/// first statement that gives it as it is kept (2.32).
///
/// An import that the caller gives with no line is read by a rule of the
/// model's own, since no statement of the page speaks of one: it gives its
/// edges, with their certainty, and lends them no line. So an edge keeps
/// the least line among the imports that give it as it is kept and have
/// one, and none where none of them has.
#[must_use]
pub fn read(codebase: &Codebase) -> AsRead {
    let mut edges: BTreeMap<(&File, File, Loads, &str), Kept> = BTreeMap::new();
    let mut read = AsRead::default();
    for (file, import) in &codebase.imports {
        let (name, looked) = match target(&import.imported, file, codebase) {
            Ok(found) => found,
            Err(written) => {
                read.write(file, import, written);
                continue;
            }
        };
        let mut on_the_way = looked.on_the_way.iter();
        let names = match &looked.gives {
            Given::File(target) => Some(target),
            Given::Package => None,
            Given::Nothing if looked.first => {
                read.write(file, import, name);
                on_the_way.next_back()
            }
            Given::Nothing => {
                let package = name.split('.').next().unwrap_or_default().to_owned();
                read.enter(file, import, package);
                None
            }
        };
        let loaded = on_the_way
            .map(|parent| (parent, PARENT_PACKAGE, Certainty::Certain))
            .chain(names.map(|named| {
                let sure = certainty(&import.imported, file, named, codebase);
                (named, IMPORT_STATEMENT, sure)
            }));
        for (target, mechanism, certainty) in loaded {
            if target != file {
                let given = (certainty, import.line);
                edges
                    .entry((file, target.clone(), import.loads, mechanism))
                    .and_modify(|kept| *kept = first(*kept, given))
                    .or_insert(given);
            }
        }
    }
    (read.edges, read.lines) = listed(edges);
    read
}
