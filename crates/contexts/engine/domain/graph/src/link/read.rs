// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into a builder: each file with its kind and its module name, what each dotted name gives, the names that several files bear, and each import as its edges, an edge into an external package or a missing import (2.21 to 2.27 and 2.36 to 2.53 of `docs/spec/graph.md`).

use std::fmt;
use std::num::NonZeroU32;

use std::collections::{BTreeMap, BTreeSet};

use super::codebase::{Codebase, Written};
use super::lazy::LazyModules;
use super::lookup::Lookup;
use super::makes::Makes;
use super::names::Named;
use super::statement::{Reader, Statement};
use super::walk::{Given, Looked, Lookups};
use crate::build::Builder;
use crate::edge::{Certainty, Loads};
use crate::name::first_part;

/// The label of an edge that an import statement gives to the file that
/// it names.
pub const IMPORT_STATEMENT: &str = "import statement";

/// The label of an edge to a package that Python loads on the way to the
/// module that a statement names.
pub const PARENT_PACKAGE: &str = "parent package";

/// Why a codebase is not linked: one path is given twice, and its two
/// files are of two kinds or say two things, so that the graph would
/// depend on which of them came first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Twice {
    /// The path: the first such, in the order of the paths.
    pub path: String,
}

impl fmt::Display for Twice {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = &self.path;
        write!(
            formatter,
            "The file `{path}` is given twice, of two kinds or with facts that differ. Give each file of the codebase once."
        )
    }
}

impl std::error::Error for Twice {}

/// Returns whether `first` and `second`, two files given for one path,
/// are of one kind and say the same.
fn same(first: &Written<'_>, second: &Written<'_>) -> bool {
    first.kind == second.kind
        && (std::ptr::eq(first.facts, second.facts) || first.facts == second.facts)
}

/// Returns the content of the graph of `codebase`, in a builder that is
/// ready to freeze: each file with its kind; each file's module name, and
/// every file that each dotted name that a statement can write gives a
/// file of the codebase; which names the `__init__.py` files of one
/// namespace package bear; and, for each import, read in its file's own
/// search order, an edge by an import statement to each file that it
/// names, an edge by a parent package to each file on the way, an edge
/// into an external package, or a missing import, each with the line on
/// which its statement starts, as the file's facts place it. Each edge
/// has the hop word of where its statement stands, read under the
/// codebase's lazy mode, and is certain, save three: the edge of `from
/// a.b import c` to the file of `a.b.c` where a file of `a.b` may make
/// the name `c` and never load that file; each edge to one of the
/// several `__init__.py` that bear a namespace package's name; and every
/// edge of an import that is read once in each of several projects,
/// which writes a missing import only where each reading writes one. No
/// edge goes from a file to itself, nor from one `__init__.py` of a
/// namespace package to another of it.
/// A path given twice, of one kind and with the same facts, is one file.
///
/// # Errors
///
/// Returns the first path, in the order of the paths, that is given twice
/// with two kinds or with facts that differ.
///
/// # Examples
///
/// ```
/// use std::num::NonZeroU32;
///
/// use facts::{ContentId, Extractor, Facts, Header, Import, Imported, ParseStatus, Place};
/// use ordy_graph::{Codebase, Found, Graph, Head, Kind, LazyMode, TOP, Written, link};
///
/// let says = |imports| Facts {
///     header: Header {
///         extractor: Extractor::new(1),
///         content: ContentId::of(b""),
///         parse: ParseStatus::Valid,
///         caps: Vec::new(),
///     },
///     enclosures: Vec::new(),
///     definitions: Vec::new(),
///     imports,
///     lazy_modules: Vec::new(),
///     all: Vec::new(),
/// };
/// let import = Import {
///     imported: Imported::Module { module: "billing.ledger".to_owned(), alias: None },
///     place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
///     within: None,
///     lazy: false,
///     used_while_loading: None,
/// };
/// let (app, ledger) = (says(vec![import]), says(Vec::new()));
/// let found = Found::Given(vec![TOP.to_owned()]);
/// let codebase = Codebase {
///     files: vec![
///         Written { path: "app.py", kind: Kind::Source, facts: &app },
///         Written { path: "billing/ledger.py", kind: Kind::Source, facts: &ledger },
///     ],
///     found: &found,
///     lazy: LazyMode::Normal,
/// };
///
/// let snapshot = link(&codebase)?.freeze()?;
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let app = graph.file("app.py").ok_or("no such file")?;
/// let loaded: Vec<_> = graph.edges_from(app).filter_map(|edge| graph.path(edge.to)).collect();
/// assert_eq!(loaded, ["billing/ledger.py"]);
/// assert_eq!(graph.module(app), Some("app"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn link(codebase: &Codebase<'_>) -> Result<Builder, Twice> {
    let index = Lookup::of(codebase);
    let first = |file: &Written<'_>| index.first(file.path).and_then(|at| codebase.files.get(at));
    let twice = codebase
        .files
        .iter()
        .filter(|file| first(file).is_some_and(|first| !same(first, file)))
        .map(|file| file.path)
        .min();
    if let Some(path) = twice {
        return Err(Twice {
            path: path.to_owned(),
        });
    }
    let mut lookups = Lookups::new(&index);
    let mut builder = Builder::default();
    let mut named = Vec::with_capacity(codebase.files.len());
    for (place, file) in codebase.files.iter().enumerate() {
        builder.file(file.path, file.kind);
        let name = Named::of(file.path, place, &mut lookups);
        if let Some(name) = &name {
            builder.module(file.path, &name.module());
        }
        named.push(name);
    }
    let read = read(codebase, &named, &mut lookups);
    let makes = makes(codebase, &named, &read, &mut lookups);
    let path = |file: usize| codebase.files.get(file).map(|file| file.path);
    for (name, files) in lookups.names() {
        if files.is_empty() {
            builder.package(&name);
        }
        for file in files.into_iter().filter_map(path) {
            builder.gives(&name, file);
        }
    }
    borne(codebase, &named, &mut lookups, &mut builder);
    let may_make =
        |file: usize, name: &str| makes.get(file).is_some_and(|file| file.may_make(name));
    let without = |file: usize, name: &str, module: usize| {
        let makes = makes.get(file);
        makes.is_some_and(|file| file.may_make_without(name, module))
    };
    for (place, statements) in read.iter().enumerate() {
        let mut edges = Edges::new();
        for statement in statements {
            let gives = Gives::of(place, statement, &may_make, &without);
            gives.put(&mut builder, &mut edges, &path, place, statement);
        }
        let from = path(place).unwrap_or_default();
        for ((target, loads, mechanism), (certainty, line)) in edges {
            if let Some(to) = path(target) {
                builder.edge(from, to, certainty, loads, mechanism, line);
            }
        }
    }
    Ok(builder)
}

/// The edges that go from one file, each once: by the file that it goes
/// to, its hop word and its label, with how it is kept, as certain where
/// a statement gives it as certain, and with the least line of the
/// statements that give it as it is kept (2.3, 2.32).
type Edges = BTreeMap<(usize, Loads, &'static str), Kept>;

/// How an edge is kept while its file is read: how sure, and the line of
/// the first statement that gives it so.
type Kept = (Certainty, Option<NonZeroU32>);

/// Returns each file's imports, read in the file's own search order; none
/// for a path given before, which says what its first file says and is
/// read once, with that file's module name.
fn read<'given>(
    codebase: &Codebase<'given>,
    named: &[Option<Named<'given>>],
    lookups: &mut Lookups<'_, '_>,
) -> Vec<Vec<Statement<'given>>> {
    let mut read = Vec::with_capacity(codebase.files.len());
    for (place, file) in codebase.files.iter().enumerate() {
        if lookups.index().first(file.path) != Some(place) {
            read.push(Vec::new());
            continue;
        }
        let lazy = LazyModules::of(file.facts);
        let reader = Reader {
            facts: file.facts,
            named: named.get(place).and_then(Option::as_ref),
            order: lookups.index().order_of(place),
            lazy: &lazy,
            mode: codebase.lazy,
        };
        let imports = file.facts.imports.iter();
        read.push(
            imports
                .map(|import| Statement::read(import, &reader, lookups))
                .collect(),
        );
    }
    read
}

/// Returns what each file makes at its top level and loads at import
/// (2.24): the names that it binds, an import binding one unless, read
/// alone in the codebase with its definitions, it names a file that the
/// module of that name in the file's own package gives; and the files
/// that its statements that stand at import name or load on the way, as
/// they are read at last.
fn makes<'given>(
    codebase: &Codebase<'given>,
    named: &[Option<Named<'given>>],
    read: &[Vec<Statement<'given>>],
    lookups: &mut Lookups<'_, '_>,
) -> Vec<Makes<'given>> {
    let defined = |file: &Written<'given>| Makes::defined(file.facts);
    let mut makes: Vec<Makes<'given>> = codebase.files.iter().map(defined).collect();
    let by_a_definition =
        |file: usize, name: &str| makes.get(file).is_some_and(|file| file.may_make(name));
    let mut bound = Vec::with_capacity(read.len());
    for (place, statements) in read.iter().enumerate() {
        let alone = |statement| {
            let gives = Gives::of(place, statement, &by_a_definition, &|_, _, _| false);
            let named = gives
                .edges
                .into_iter()
                .filter(|edge| edge.1 == IMPORT_STATEMENT);
            (statement, named.map(|edge| edge.0).collect::<Vec<usize>>())
        };
        let statements: Vec<(&Statement<'_>, Vec<usize>)> = statements.iter().map(alone).collect();
        let package = named.get(place).and_then(Option::as_ref);
        let package = package.and_then(Named::package);
        let order = lookups.index().order_of(place);
        let mut own = |bound: &str| {
            let Some(package) = package else {
                return Vec::new();
            };
            let looked = lookups.look_up(order, &format!("{}.{bound}", package.join(".")));
            let given = |looked: &Looked| looked.given().to_vec();
            looked.iter().flat_map(given).collect()
        };
        bound.push(Makes::bound(&statements, &mut own));
    }
    for (makes, bound) in makes.iter_mut().zip(bound) {
        makes.bind(bound);
    }
    let may_make = |file: usize, name: &str| {
        let makes: Option<&Makes<'_>> = makes.get(file);
        makes.is_some_and(|file| file.may_make(name))
    };
    let loaded = |statements: &Vec<Statement<'_>>| -> BTreeSet<usize> {
        let at_import = statements
            .iter()
            .filter(|statement| statement.loads == Loads::AtImport);
        let read = at_import.flat_map(|statement| statement.read_at_last(&may_make));
        read.flat_map(|(_, looked)| {
            let on_the_way = looked.on_the_way.iter().flat_map(|files| files.iter());
            on_the_way
                .chain(looked.given())
                .copied()
                .collect::<Vec<usize>>()
        })
        .collect()
    };
    let loaded: Vec<BTreeSet<usize>> = read.iter().map(loaded).collect();
    for (makes, loaded) in makes.iter_mut().zip(loaded) {
        makes.load(loaded);
    }
    makes
}

/// Says to `builder` which of the names that several files bear the
/// `__init__.py` files of one namespace package bear: those that the
/// lookup gives one of their files together (2.41, 2.53).
fn borne(
    codebase: &Codebase<'_>,
    named: &[Option<Named<'_>>],
    lookups: &mut Lookups<'_, '_>,
    builder: &mut Builder,
) {
    let mut bearers: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
    for ((place, file), named) in codebase.files.iter().enumerate().zip(named) {
        if let Some(named) = named {
            let files = bearers.entry(named.module()).or_default();
            files.entry(file.path).or_insert(place);
        }
    }
    for (name, files) in bearers.iter().filter(|(_, files)| files.len() > 1) {
        let together = files.values().any(|place| {
            let looked = lookups.look_up(lookups.index().order_of(*place), name);
            looked
                .iter()
                .any(|looked| matches!(looked.gives, Given::Several(_)))
        });
        if together {
            builder.namespace(name);
        }
    }
}

/// What one import gives, read: each edge by the file that it goes to,
/// its label and its certainty; each external package that it names; and
/// each missing import that it writes.
#[derive(Debug, Default)]
struct Gives {
    /// The edges, each by its target's place in the codebase's list.
    edges: Vec<(usize, &'static str, Certainty)>,
    /// The external packages, each by its dotted name.
    external: Vec<String>,
    /// The missing imports, each by its name.
    missing: Vec<String>,
}

impl Gives {
    /// Returns what `statement`, written in the file at `place`, gives
    /// (2.21 to 2.27, 2.41, 2.49): for each of its readings, an edge by an
    /// import statement to each file that it names, and an edge by a
    /// parent package to each file on the way. An edge to one of several
    /// files that bear one name is possible, and so is every edge where
    /// the statement has several readings, which writes a missing import
    /// only where each reading writes one. No edge goes to the file
    /// itself, nor from one of several `__init__.py` of one name to
    /// another (2.25). `may_make` says whether a file may make a name at
    /// its top level, and `without` whether it may without loading a
    /// file (2.24).
    fn of(
        place: usize,
        statement: &Statement<'_>,
        may_make: &dyn Fn(usize, &str) -> bool,
        without: &dyn Fn(usize, &str, usize) -> bool,
    ) -> Self {
        let mut gives = Self::default();
        if let Some(written) = &statement.written {
            gives.missing.push(written.clone());
            return gives;
        }
        let readings = statement.read_at_last(may_make);
        let apart = readings.len() > 1;
        let unsure = |sure| if apart { Certainty::Possible } else { sure };
        let missing = readings.iter().all(|(_, looked)| looked.lacks());
        for (name, looked) in readings {
            let mut loaded: Vec<(usize, &'static str, Certainty)> = Vec::new();
            let mut on_the_way: Vec<&[usize]> =
                looked.on_the_way.iter().map(|files| &**files).collect();
            match (&looked.gives, &looked.outside) {
                (Given::File(target), _) => {
                    let made = statement.from.as_ref().is_some_and(|from| {
                        let binds = |binder: &usize| without(*binder, from.name, *target);
                        from.modules.contains(target) && from.binders.iter().any(binds)
                    });
                    let sure = if made {
                        Certainty::Possible
                    } else {
                        Certainty::Certain
                    };
                    loaded.push((*target, IMPORT_STATEMENT, unsure(sure)));
                }
                (Given::Several(targets), _) => on_the_way.push(targets),
                (Given::Package, _) => {}
                (Given::Nothing, Some(package)) => gives.external.push(package.to_string()),
                (Given::Nothing, None) if looked.first => {
                    if missing {
                        gives.missing.push(name.to_owned());
                    }
                    let last = on_the_way.pop().unwrap_or_default().iter();
                    loaded.extend(
                        last.map(|named| (*named, IMPORT_STATEMENT, unsure(Certainty::Certain))),
                    );
                }
                (Given::Nothing, None) => gives.external.push(first_part(name).to_owned()),
            }
            let named = matches!(looked.gives, Given::Several(_)).then(|| on_the_way.len() - 1);
            for (at, files) in on_the_way.into_iter().enumerate() {
                let several = files.len() > 1;
                if several && files.contains(&place) {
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
                loaded.extend(files.iter().map(|target| (*target, mechanism, sure)));
            }
            gives
                .edges
                .extend(loaded.into_iter().filter(|edge| edge.0 != place));
        }
        gives
    }

    /// Gives `builder` what `statement`, written in the file at `place`,
    /// was read into beside its edges, each with the line on which the
    /// statement starts (2.30 and 2.31 of `docs/spec/graph.md`), and each
    /// statement that names an external package or writes a missing
    /// import, to be counted; and keeps its edges among `edges`, those of
    /// its file. `path` gives a file's path by its place.
    fn put<'given>(
        self,
        builder: &mut Builder,
        edges: &mut Edges,
        path: &dyn Fn(usize) -> Option<&'given str>,
        place: usize,
        statement: &Statement<'_>,
    ) {
        let Some(from) = path(place) else {
            return;
        };
        let line = NonZeroU32::new(statement.at.0);
        for package in &self.external {
            builder.external(from, package, statement.loads, line);
            builder.statement_entering(from, package, statement.at);
        }
        for name in &self.missing {
            builder.missing(from, name, statement.loads, line);
            builder.statement_missing(from, statement.at);
        }
        for (target, mechanism, certainty) in self.edges {
            let given = (certainty, line);
            let kept = edges
                .entry((target, statement.loads, mechanism))
                .or_insert(given);
            // A certain giving stands before a possible one, and of one
            // certainty the least line, a line before none.
            let rank =
                |(certainty, line): Kept| (certainty, crate::line::rank(crate::line::word(line)));
            if rank(given) < rank(*kept) {
                *kept = given;
            }
        }
    }
}
