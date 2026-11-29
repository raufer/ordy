// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written read into its edges, the edges into its external packages, and each file's missing imports, each with the line that it keeps, and the names that several files bear (2.21 to 2.27, 2.29 to 2.35, 2.41, 2.49 and 2.53 of `docs/spec/graph.md`).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use crate::graph::{Certainty, Edge, File, IMPORT_STATEMENT, Loads};

use super::borne::{Borne, borne};
use super::certainty::{certainty, makes};
use super::codebase::{Codebase, Import, Imported, Origin};
use super::lookup::{Given, Looked, look_up};
use super::names::package;

/// The label of an edge to a package that Python loads on the way to the
/// module that a statement names (2.13, 2.22).
pub const PARENT_PACKAGE: &str = "parent package";

/// Which statement of its file writes an import, as a reading tells the
/// statements of one file apart (2.18).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Statement {
    /// The statement that the caller numbered so: the imports of one file
    /// that share a number are one statement's.
    Numbered(NonZeroU32),
    /// A statement of its own, which the caller did not number: the
    /// import's place among those of its file that have no number, in the
    /// order of the imports themselves, counted from 0.
    Alone(usize),
}

/// An edge into an external package, a node that is no file: certain, by an
/// import statement (2.26).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct External {
    /// The file whose statement names the package.
    pub file: File,
    /// The package's name: one part, its import root, or the dotted name
    /// down to the part that a namespace package lacks.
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
    /// The package's name, as [`External`] keeps it.
    pub package: String,
    /// The statement's number in its file, where the caller gives one
    /// (2.18).
    pub statement: Statement,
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
    pub statement: Statement,
}

/// A codebase as read: what a codebase as written is read into (2.21 to
/// 2.27), and the line that each thing read keeps (2.29 to 2.35).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AsRead {
    /// The edges between files, each once, in their order: each certain,
    /// save the one that 2.24 gives as possible and those that 2.41 and 2.49 read
    /// as possible.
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
    /// kept: the line of the first statement that gives it so (2.32).
    /// Every edge of the reading has an entry (2.33).
    pub lines: BTreeMap<Edge, NonZeroU32>,
    /// The line that each edge into an external package keeps: the least
    /// line of the statements that give it (2.32).
    pub external_lines: BTreeMap<External, NonZeroU32>,
    /// The line that each missing import keeps: the least line of the
    /// statements that write it (2.35).
    pub missing_lines: BTreeMap<Missing, NonZeroU32>,
    /// Each dotted name that several files bear, with those files and
    /// with which way it is (2.53).
    pub borne: BTreeMap<String, Borne>,
}

/// How an edge between files is kept while a codebase is read: how sure,
/// and the line of the first statement that gives it so (2.3, 2.32).
type Kept = (Certainty, NonZeroU32);

/// Returns how an edge that is `kept` so, and `given` once more, is kept
/// (2.3, 2.32): as certain where either gives it as certain, with the
/// earliest line of the statements that give it as it is kept. So the line
/// of a statement that gives the edge as possible is never the line of an
/// edge kept as certain.
fn first(kept: Kept, given: Kept) -> Kept {
    match kept.0.cmp(&given.0) {
        Ordering::Less => kept,
        Ordering::Greater => given,
        Ordering::Equal => (kept.0, kept.1.min(given.1)),
    }
}

/// Keeps `line` as the line of `kept` in `lines`, unless an earlier one is
/// kept there.
fn keep_line<K: Ord>(lines: &mut BTreeMap<K, NonZeroU32>, kept: K, line: NonZeroU32) {
    lines
        .entry(kept)
        .and_modify(|held| *held = (*held).min(line))
        .or_insert(line);
}

/// Returns the dotted name that `origin` names, written in `file`: the
/// name itself where it is written from the top; and for a relative name
/// the file's package, less one part fewer than the level's count, and
/// then what follows the dots (2.23). `Err` holds the dots and the module
/// named after them, where the file has no package or the level drops
/// every part.
pub(super) fn from_the_top(
    origin: &Origin,
    file: &str,
    codebase: &Codebase,
) -> Result<String, String> {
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

/// One reading of an import: the name that is looked up, and what it gives.
pub(super) type Reading = (String, Looked);

/// Returns the files that `looked` gives: one, the several that bear a
/// namespace package's name, or none.
pub(super) fn given(looked: &Looked) -> &[File] {
    match &looked.gives {
        Given::File(file) => std::slice::from_ref(file),
        Given::Several(files) => files,
        Given::Package | Given::Nothing => &[],
    }
}

/// Returns whether `from a.b import c`, whose name `whole` is looked up
/// into `looked`, names what `package`, the lookup of `a.b`, gives (2.17,
/// 2.21): where `whole` gives nothing and `a.b` gives a file or several,
/// save where `a.b` is a namespace package that lacks `c`, every package
/// above it being a namespace package too, and none of its
/// `__init__.py` may make the name, which is then an external package's
/// (2.26).
fn names_its_package(
    looked: &Looked,
    package: &Looked,
    whole: &str,
    name: &str,
    codebase: &Codebase,
) -> bool {
    let files = given(package);
    if looked.gives != Given::Nothing || files.is_empty() {
        return false;
    }
    match &looked.outside {
        None => true,
        Some(lacking) => lacking == whole && files.iter().any(|file| makes(file, name, codebase)),
    }
}

/// Returns each reading of `imported`, written in `file`: the name that it
/// is looked up by, and what that gives: the whole name of `import a.b.c`;
/// for `from a.b import c`, `a.b.c`, or `a.b` where the first gives
/// nothing and the statement names what `a.b` gives (2.17, 2.21); for a
/// star, `a.b`. There is one reading, or one for each of the several
/// places in which the statement is read once (2.44, 2.45, 2.48), under
/// 2.44 also for a file whose own project holds one. `Err` holds a
/// relative name that names nothing, by its dots, the module named after
/// them and the name imported (2.23, 2.27).
pub(super) fn targets(
    imported: &Imported,
    file: &str,
    codebase: &Codebase,
) -> Result<Vec<Reading>, String> {
    let read = |name: String| -> Vec<Reading> {
        look_up(&name, file, codebase)
            .into_iter()
            .map(|looked| (name.clone(), looked))
            .collect()
    };
    match imported {
        Imported::Module { module } => Ok(read(module.clone())),
        Imported::Star { origin } => Ok(read(from_the_top(origin, file, codebase)?)),
        Imported::Name { origin, name } => {
            let module = from_the_top(origin, file, codebase)
                .map_err(|written| format!("{written}{}{name}", dot(&written)))?;
            let whole = format!("{module}.{name}");
            let of_whole = look_up(&whole, file, codebase);
            let of_module = look_up(&module, file, codebase);
            let alike = of_module.len() == of_whole.len();
            let readings = of_whole.into_iter().enumerate().map(|(at, looked)| {
                let package = if alike {
                    of_module.get(at)
                } else {
                    of_module.first()
                };
                match package {
                    Some(package)
                        if names_its_package(&looked, package, &whole, name, codebase) =>
                    {
                        (module.clone(), package.clone())
                    }
                    _ => (whole.clone(), looked),
                }
            });
            Ok(readings.collect())
        }
    }
}

/// Returns the dot that joins a name to `written`, a relative name as
/// written: none after its dots alone.
fn dot(written: &str) -> &'static str {
    if written.ends_with('.') { "" } else { "." }
}

impl AsRead {
    /// Keeps the missing import `name` that `import`, written in `file` as
    /// `statement`, writes (2.27): once for its file, its name and its hop
    /// word, with the least line of the statements that write it (2.35),
    /// and the statement beside it.
    fn write(&mut self, file: &File, import: &Import, statement: Statement, name: String) {
        self.writing.insert(Writing {
            file: file.clone(),
            name: name.clone(),
            statement,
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
    /// which `import`, written as `statement`, names (2.26): once for its
    /// hop word, with the least line of the statements that give it (2.31,
    /// 2.32), and the statement beside it.
    fn enter(&mut self, file: &File, import: &Import, statement: Statement, package: String) {
        self.entering.insert(Entering {
            file: file.clone(),
            package: package.clone(),
            statement,
        });
        let external = External {
            file: file.clone(),
            package,
            loads: import.loads,
        };
        keep_line(&mut self.external_lines, external.clone(), import.line);
        self.external.insert(external);
    }

    /// Returns the external packages of the reading, each a node, by its
    /// name (2.26).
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
/// in their order, and beside them the line that each keeps.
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

/// Returns which statement of its file writes each import of `codebase`,
/// in the order of its imports (2.18): the one that the caller numbered,
/// or a statement of its own, told by the import's place among those of
/// its file that have no number, in the order of the imports themselves.
/// So two imports that no caller numbered are two statements, in whatever
/// order they are given.
fn statements(codebase: &Codebase) -> Vec<Statement> {
    let mut told: Vec<Statement> = codebase
        .imports
        .iter()
        .map(|(_, import)| {
            import
                .statement
                .map_or(Statement::Alone(0), Statement::Numbered)
        })
        .collect();
    let mut alone: Vec<(&File, &Import, usize)> = codebase
        .imports
        .iter()
        .enumerate()
        .filter(|(_, (_, import))| import.statement.is_none())
        .map(|(at, (file, import))| (file, import, at))
        .collect();
    alone.sort();
    let mut last: Option<(&File, usize)> = None;
    for (file, _, at) in alone {
        let place = match last {
            Some((held, place)) if held == file => place + 1,
            _ => 0,
        };
        last = Some((file, place));
        if let Some(statement) = told.get_mut(at) {
            *statement = Statement::Alone(place);
        }
    }
    told
}

/// Returns `codebase` read into its edges (2.21 to 2.25), the edges into
/// its external packages (2.26) and each file's missing imports (2.27),
/// each with the line that it keeps (2.29 to 2.35), and the names that
/// several files bear (2.53).
/// Each import gives an edge by an import statement to each file that it
/// names, and an edge by a parent package to each file on the way; a
/// missing import names the last file that its name gives on the way; no
/// edge goes from a file to itself, nor from one of the several
/// `__init__.py` that bear a name to another of them (2.25); and an edge
/// read once as certain and once as possible is certain (2.3). An edge to
/// one of several files that bear one name is possible, and so is every
/// edge of an import that is read once in each of several projects, which
/// writes a missing import only where each reading writes one (2.49).
/// Each edge keeps the line of the first statement that gives it as it is
/// kept (2.32), and every import has a line, so every edge read keeps one
/// (2.33).
#[must_use]
pub fn read(codebase: &Codebase) -> AsRead {
    let mut edges: BTreeMap<(&File, File, Loads, &str), Kept> = BTreeMap::new();
    let mut read = AsRead::default();
    let statements = statements(codebase);
    for ((file, import), statement) in codebase.imports.iter().zip(statements) {
        let readings = match targets(&import.imported, file, codebase) {
            Ok(readings) => readings,
            Err(written) => {
                read.write(file, import, statement, written);
                continue;
            }
        };
        let apart = readings.len() > 1;
        let unsure = |sure: Certainty| if apart { Certainty::Possible } else { sure };
        let lacks = |looked: &Looked| {
            looked.gives == Given::Nothing && looked.first && looked.outside.is_none()
        };
        let missing = readings.iter().all(|(_, looked)| lacks(looked));
        for (name, looked) in &readings {
            let mut loaded: Vec<(&File, &str, Certainty)> = Vec::new();
            let mut on_the_way: Vec<&Vec<File>> = looked.on_the_way.iter().collect();
            match (&looked.gives, &looked.outside) {
                (Given::File(target), _) => {
                    let sure = certainty(&import.imported, file, target, codebase);
                    loaded.push((target, IMPORT_STATEMENT, unsure(sure)));
                }
                (Given::Several(targets), _) => on_the_way.push(targets),
                (Given::Package, _) => {}
                (Given::Nothing, Some(package)) => {
                    read.enter(file, import, statement, package.clone());
                }
                (Given::Nothing, None) if looked.first => {
                    if missing {
                        read.write(file, import, statement, name.clone());
                    }
                    let last = on_the_way.pop().into_iter().flatten();
                    loaded.extend(
                        last.map(|named| (named, IMPORT_STATEMENT, unsure(Certainty::Certain))),
                    );
                }
                (Given::Nothing, None) => {
                    let package = name.split('.').next().unwrap_or_default().to_owned();
                    read.enter(file, import, statement, package);
                }
            }
            let named = matches!(looked.gives, Given::Several(_)).then(|| on_the_way.len() - 1);
            for (at, files) in on_the_way.into_iter().enumerate() {
                let several = files.len() > 1;
                if several && files.contains(file) {
                    continue;
                }
                let mechanism = if named == Some(at) {
                    IMPORT_STATEMENT
                } else {
                    PARENT_PACKAGE
                };
                let sure = if several {
                    Certainty::Possible
                } else {
                    unsure(Certainty::Certain)
                };
                loaded.extend(files.iter().map(|target| (target, mechanism, sure)));
            }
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
    }
    (read.edges, read.lines) = listed(edges);
    read.borne = borne(codebase);
    read
}
