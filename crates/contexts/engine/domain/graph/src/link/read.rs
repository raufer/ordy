// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into a builder: each file with its kind and its module name, what each dotted name gives, and each import as its edges, an edge into an external package or a missing import.

use super::codebase::Codebase;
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
/// external package, or a missing import. Each edge has the hop word of
/// where its statement stands, read under the codebase's lazy mode, and
/// is certain, save the edge of `from a.b
/// import c` to the file of `a.b.c` where the file of `a.b` may make the
/// name `c` and never load that file. No edge goes from a file to itself.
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
///     definitions: Vec::new(),
///     imports,
///     lazy_modules: Vec::new(),
///     all: Vec::new(),
/// };
/// let import = Import {
///     imported: Imported::Module { module: "billing.ledger".to_owned(), alias: None },
///     place: Place { line: NonZeroU32::MIN, column: NonZeroU32::MIN },
///     within: Vec::new(),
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
/// let snapshot = link(&codebase).freeze()?;
/// let graph: Graph<'_, Head> = Graph::of(&snapshot);
///
/// let app = graph.file("app.py").ok_or("no such file")?;
/// let loaded: Vec<_> = graph.edges_from(app).filter_map(|edge| graph.path(edge.to)).collect();
/// assert_eq!(loaded, ["billing/ledger.py"]);
/// assert_eq!(graph.module(app), Some("app"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn link(codebase: &Codebase<'_>) -> Builder {
    let lookup = Lookup::of(codebase);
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
            named: named.as_ref(),
            lazy: &lazy,
            lookup: &lookup,
            mode: codebase.lazy,
        };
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
    builder
}

/// Gives `builder` what `statement`, written in the file `from` at
/// `place`, is read into.
fn edges(
    builder: &mut Builder,
    files: &[Read<'_>],
    place: usize,
    from: &str,
    statement: &Statement<'_>,
) {
    if let Some(root) = &statement.external {
        builder.external(from, root, statement.loads);
    }
    if let Some(name) = &statement.missing {
        builder.missing(from, name, statement.loads);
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
        builder.edge(from, to, certainty, statement.loads, IMPORT_STATEMENT);
    }
}
