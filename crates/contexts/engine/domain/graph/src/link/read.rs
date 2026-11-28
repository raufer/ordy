// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into a builder: each file with its kind and its module name, what each dotted name gives, and each import as its edges, an edge into an external package or a missing import.

use std::fmt;
use std::num::NonZeroU32;

use super::codebase::{Codebase, Written};
use super::lazy::LazyModules;
use super::lookup::{Given, Lookup};
use super::makes::Makes;
use super::names::Named;
use super::statement::{Reading, Statement};
use crate::build::Builder;
use crate::edge::Certainty;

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

/// One file of a codebase, read: its place in the list, its module name,
/// and its imports.
struct Read<'given> {
    /// The file's path.
    path: &'given str,
    /// Each import of the file, read; none for a path given before.
    statements: Vec<Statement<'given>>,
    /// What the file makes at its top level.
    makes: Makes<'given>,
}

/// Returns the content of the graph of `codebase`, in a builder that is
/// ready to freeze: each file with its kind; each file's module name, and
/// what each dotted name that a statement can write gives; and, for each
/// import, an edge by an import statement to the file that it names, an
/// edge by a parent package to each file on the way, an edge into an
/// external package, or a missing import, each with the line on which
/// its statement starts, as the file's facts place it. Each edge has the
/// hop word of where its statement stands, read under the codebase's
/// lazy mode, and is certain, save the edge of `from a.b import c` to
/// the file of `a.b.c` where the file of `a.b` may make the name `c` and
/// never load that file. No edge goes from a file to itself.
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
/// use ordy_graph::{Codebase, Graph, Head, Kind, TOP, Written, link};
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
/// let codebase = Codebase {
///     files: vec![
///         Written { path: "app.py", kind: Kind::Source, facts: &app },
///         Written { path: "billing/ledger.py", kind: Kind::Source, facts: &ledger },
///     ],
///     roots: vec![TOP],
///     ..Codebase::default()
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
    let lookup = Lookup::of(codebase);
    let first = |file: &Written<'_>| {
        lookup
            .first(file.path)
            .and_then(|at| codebase.files.get(at))
    };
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
    let mut builder = Builder::default();
    let mut files = Vec::with_capacity(codebase.files.len());
    for (place, file) in codebase.files.iter().enumerate() {
        builder.file(file.path, file.kind);
        let named = Named::of(file.path, place, &lookup);
        if let Some(named) = &named {
            builder.module(file.path, &named.module());
        }
        let lazy = LazyModules::of(file.facts);
        let reading = Reading {
            facts: file.facts,
            named: named.as_ref(),
            lazy: &lazy,
            lookup: &lookup,
            mode: codebase.lazy,
        };
        // A path given again says what its first file says, which is read
        // once, with that file's module name.
        let statements: Vec<Statement<'_>> = if lookup.first(file.path) == Some(place) {
            let read = |import| Statement::read(import, &reading);
            file.facts.imports.iter().map(read).collect()
        } else {
            Vec::new()
        };
        let makes = Makes::of(file.facts, &statements);
        files.push(Read {
            path: file.path,
            statements,
            makes,
        });
    }
    for (name, given) in lookup.names() {
        match given {
            Given::File(file) => {
                if let Some(file) = files.get(file) {
                    builder.gives(&name, file.path);
                }
            }
            Given::Package => builder.package(&name),
            Given::Nothing => {}
        }
    }
    for (place, file) in files.iter().enumerate() {
        for statement in &file.statements {
            edges(&mut builder, &files, place, file.path, statement);
        }
    }
    Ok(builder)
}

/// Gives `builder` what `statement`, written in the file `from` at
/// `place`, is read into, each with the line on which the statement
/// starts (2.30 and 2.31 of `docs/spec/graph.md`).
fn edges(
    builder: &mut Builder,
    files: &[Read<'_>],
    place: usize,
    from: &str,
    statement: &Statement<'_>,
) {
    let line = NonZeroU32::new(statement.at.0);
    if let Some(root) = &statement.external {
        builder.external(from, root, statement.loads, line);
        builder.statement_entering(from, root, statement.at);
    }
    if let Some(name) = &statement.missing {
        builder.missing(from, name, statement.loads, line);
        builder.statement_missing(from, statement.at);
    }
    let path = |file: usize| files.get(file).map(|read| read.path);
    let parents = statement.on_the_way.iter().filter(|file| **file != place);
    for parent in parents.filter_map(|file| path(*file)) {
        builder.edge(
            from,
            parent,
            Certainty::Certain,
            statement.loads,
            PARENT_PACKAGE,
            line,
        );
    }
    let Some(names) = statement.names.filter(|file| *file != place) else {
        return;
    };
    let may_not_load = statement.from.is_some_and(|(binder, name)| {
        files
            .get(binder)
            .is_some_and(|read| read.makes.may_make(name, names))
    });
    let certainty = if may_not_load {
        Certainty::Possible
    } else {
        Certainty::Certain
    };
    if let Some(to) = path(names) {
        builder.edge(from, to, certainty, statement.loads, IMPORT_STATEMENT, line);
    }
}
