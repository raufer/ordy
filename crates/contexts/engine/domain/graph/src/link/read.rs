// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into a builder: each file with its kind and its module name, what each dotted name gives, the names that several files bear, and each import, read on every order of the roots that counts for its file, as its edges, an edge into an external package or a missing import (2.21 to 2.27, 2.36 and 2.53 to 2.59 of `docs/spec/graph.md`).

use std::fmt;

use std::collections::BTreeMap;

use std::rc::Rc;

use super::codebase::{Codebase, Written};
use super::fold::{Asks, Edges, Folded, folded};
use super::lazy::LazyModules;
use super::lookup::{Lookup, Stands};
use super::makes::Makes;
use super::names::Named;
use super::order::Group;
use super::statement::{Asked, Reader, Statement, asked};
use super::sure::{Asking, Sure};
use super::table::{Asker, given};
use super::walk::{Lookups, Way};
use crate::build::Builder;
use crate::edge::Loads;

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
/// namespace package bear; and, for each import, read on every order of
/// the roots that is allowed for its name and counts for its file, an
/// edge by an import statement to each file that one of those orders
/// names, an edge by a parent package to each file that one loads on the
/// way, an edge into an external package, or a missing import, each with
/// the line on which its statement starts, as the file's facts place it.
/// Each edge has the hop word of where its statement stands, read under
/// the codebase's lazy mode, and is certain where every such order loads
/// its file, and is sure of it: the edge of `from a.b import c` to the
/// file of `a.b.c` is not sure on an order on which the file of `a.b`
/// may make the name `c` and never load that file. A statement that
/// fails on every such order names each external package that one of
/// them names, or, where none names any, writes its missing import; one
/// that fails on some of them alone writes neither. No edge goes from a
/// file to itself.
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
/// ///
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
    let (index, orders) = Lookup::of(codebase);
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
    let mut builder = Builder::default();
    let mut linking = Linking::of(codebase, Lookups::new(&index, orders), &mut builder);
    linking.bind();
    let askers = linking.askers();
    for (name, files) in given(&mut linking.lookups, &askers) {
        if files.is_empty() {
            builder.package(&name);
        }
        for file in files.into_iter().filter_map(|file| linking.path(file)) {
            builder.gives(&name, file);
        }
    }
    linking.bear(&mut builder);
    linking.edges(&mut builder);
    Ok(builder)
}

/// A codebase while it is linked: its lookups, each file's module name
/// and the orders that count for it, its imports as they are written,
/// and what each file makes.
struct Linking<'index, 'given> {
    /// The codebase.
    codebase: &'index Codebase<'given>,
    /// The lookups of its names.
    lookups: Lookups<'index, 'given>,
    /// Each file's module name, by the file's place; none for a path
    /// given before, which is read once.
    named: Vec<Option<Named<'given>>>,
    /// For each file, the orders that count among those that have its
    /// own project first (2.56).
    own: Vec<Group>,
    /// For each file, the orders that count with the projects in any
    /// order, once a statement of it is read so (2.59).
    any: Vec<Option<Group>>,
    /// Each file's imports, as they are written; none for a path given
    /// before.
    statements: Vec<Vec<Statement<'given>>>,
    /// What each file makes at its top level (2.24).
    makes: Vec<Makes<'given>>,
    /// What each name read gives as an import, by the name as its orders
    /// take it and by whether a `from` statement imports its last part.
    folded: BTreeMap<(usize, bool), Rc<Folded>>,
    /// Which file loads which, as asked so far (2.24).
    sure: Sure,
}

impl<'index, 'given> Linking<'index, 'given> {
    /// Returns `codebase` with each file's kind and module name given to
    /// `builder`, the orders that count for each file found, and each
    /// file's imports read as they are written: none for a path given
    /// before, which says what its first file says and is read once.
    fn of(
        codebase: &'index Codebase<'given>,
        mut lookups: Lookups<'index, 'given>,
        builder: &mut Builder,
    ) -> Self {
        let files = codebase.files.len();
        let mut named = Vec::with_capacity(files);
        let mut own = Vec::with_capacity(files);
        let mut statements = Vec::with_capacity(files);
        for (place, file) in codebase.files.iter().enumerate() {
            builder.file(file.path, file.kind);
            let name = Named::of(file.path, place, &mut lookups);
            let module = name.as_ref().map(Named::module);
            if let Some(module) = &module {
                builder.module(file.path, module);
            }
            let first = lookups.index().stands_first(place);
            own.push(lookups.counted(first, place, module.as_deref()));
            let lazy = LazyModules::of(file.facts);
            let reader = Reader {
                facts: file.facts,
                named: name.as_ref(),
                lazy: &lazy,
                mode: codebase.lazy,
            };
            let read = |import| Statement::read(import, &reader);
            let once = lookups.index().first(file.path) == Some(place);
            let imports = file.facts.imports.iter().filter(|_| once);
            statements.push(imports.map(read).collect());
            named.push(name);
        }
        Self {
            codebase,
            lookups,
            named,
            own,
            any: vec![None; files],
            statements,
            makes: codebase
                .files
                .iter()
                .map(|file| Makes::defined(file.facts))
                .collect(),
            folded: BTreeMap::new(),
            sure: Sure::default(),
        }
    }

    /// Returns the path of the file at `file` in the codebase's list.
    fn path(&self, file: usize) -> Option<&'given str> {
        self.codebase.files.get(file).map(|file| file.path)
    }

    /// Returns each file that asks names, once for each path: with the
    /// project that stands first for it, its module name and the orders
    /// that count for it.
    fn askers(&self) -> Vec<Asker> {
        let index = self.lookups.index();
        let once = |(place, file): &(usize, &Written<'_>)| index.first(file.path) == Some(*place);
        let files = self.codebase.files.iter().enumerate().filter(once);
        let asker = |(place, _)| Asker {
            first: index.stands_first(place),
            file: place,
            module: self
                .named
                .get(place)
                .and_then(|named| named.as_ref().map(Named::module)),
            own: self.own.get(place).copied().unwrap_or_default(),
        };
        files.map(asker).collect()
    }

    /// Returns the dotted `name` as the orders that count for the file
    /// at `file` take it (2.56): those that have the file's own project
    /// first; or, where on one of them the name passes through a
    /// namespace package of which several roots hold an `__init__.py`,
    /// those that have the projects in any order (2.59).
    fn outcomes(&mut self, file: usize, name: &str) -> usize {
        let own = self.own.get(file).copied().unwrap_or_default();
        let Some(first) = self.lookups.index().stands_first(file) else {
            return self.lookups.look_up(None, own, name);
        };
        if let Some(read) = self.lookups.own_first(first, own, name) {
            return read;
        }
        let any = self.any.get(file).copied().flatten().unwrap_or_else(|| {
            let named = self.named.get(file).and_then(Option::as_ref);
            let module = named.map(Named::module);
            self.lookups.counted(None, file, module.as_deref())
        });
        if let Some(kept) = self.any.get_mut(file) {
            *kept = Some(any);
        }
        self.lookups.look_up(None, any, name)
    }

    /// Returns what the import of `asked`, read as the name `state`,
    /// gives over its ways (2.57, 2.58): folded once for each name and
    /// each of the two forms of statement, whichever file writes it.
    fn gives(&mut self, state: usize, asked: &Asked<'_>) -> Rc<Folded> {
        let key = (state, asked.from.is_some());
        if let Some(known) = self.folded.get(&key) {
            return Rc::clone(known);
        }
        let ways = self.lookups.ways(state);
        let makes = &self.makes;
        let may_make =
            |file: usize, name: &str| makes.get(file).is_some_and(|file| file.may_make(name));
        let sure = &mut self.sure;
        let mut asking = Asking {
            first: self.lookups.stands_first(state),
            lookups: &mut self.lookups,
            codebase: self.codebase,
            statements: &self.statements,
        };
        let mut loads = |binder: usize, target: usize, group: Group| {
            sure.loads(&mut asking, binder, target, group)
        };
        let mut asks = Asks {
            may_make: &may_make,
            loads: &mut loads,
        };
        let gives = Rc::new(folded(&ways, asked, &mut asks));
        self.folded.insert(key, Rc::clone(&gives));
        gives
    }

    /// Returns the files that the import `statement` of the file at
    /// `file` names on an order that counts, read alone in the codebase
    /// with its definitions: no import binds a name yet.
    fn names_alone(&mut self, file: usize, statement: &Statement<'given>) -> Vec<usize> {
        let named = self.named.get(file).and_then(Option::as_ref);
        let Ok(asked) = asked(&statement.import.imported, named) else {
            return Vec::new();
        };
        let state = self.outcomes(file, &asked.name);
        let ways = self.lookups.ways(state);
        let makes = &self.makes;
        let may_make =
            |file: usize, name: &str| makes.get(file).is_some_and(|file| file.may_make(name));
        let mut asks = Asks {
            may_make: &may_make,
            loads: &mut |_, _, _| true,
        };
        let edges = folded(&ways, &asked, &mut asks).edges.into_iter();
        let named = edges.filter(|edge| edge.1 == IMPORT_STATEMENT && edge.0 != file);
        named.map(|edge| edge.0).collect()
    }

    /// Returns the files that the module of the name `bound` in the own
    /// package of the file at `file` is on an order that counts; none
    /// for a file with no package.
    fn own_module(&mut self, file: usize, bound: &str) -> Vec<usize> {
        let named = self.named.get(file).and_then(Option::as_ref);
        let Some(package) = named.and_then(Named::package) else {
            return Vec::new();
        };
        let name = format!("{}.{bound}", package.join("."));
        let state = self.outcomes(file, &name);
        let ways = self.lookups.ways(state);
        ways.iter().filter_map(Way::gives).collect()
    }

    /// Adds to what each file makes at its top level what its imports
    /// make (2.24): each name that one binds there, unless, read alone
    /// in the codebase with its definitions, it names a file that the
    /// module of that name in the file's own package is; and whether a
    /// star import of the file stands at import.
    fn bind(&mut self) {
        let mut bound = Vec::with_capacity(self.statements.len());
        for file in 0..self.statements.len() {
            let own = self.statements.get(file).cloned().unwrap_or_default();
            let mut names = Vec::new();
            for statement in &own {
                let binds = !statement.in_a_body && statement.loads != Loads::ForTypes;
                let Some(name) = statement.binds.filter(|_| binds) else {
                    continue;
                };
                let module = self.own_module(file, name);
                let targets = self.names_alone(file, statement);
                if !targets.iter().any(|file| module.contains(file)) {
                    names.push(name);
                }
            }
            let star =
                |statement: &Statement<'_>| statement.star && statement.loads == Loads::AtImport;
            bound.push((names, own.iter().any(star)));
        }
        for (makes, bound) in self.makes.iter_mut().zip(bound) {
            makes.bind(bound);
        }
    }

    /// Says to `builder` which of the names that several files bear the
    /// `__init__.py` files of one namespace package bear (2.53): those
    /// that, on an order that counts for one of their files, give an
    /// `__init__.py` that extends its path, where two or more of the
    /// package's portions hold one.
    fn bear(&mut self, builder: &mut Builder) {
        let mut bearers: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
        let files = self.codebase.files.iter().enumerate();
        for ((place, file), named) in files.zip(&self.named) {
            if let Some(named) = named {
                let files = bearers.entry(named.module()).or_default();
                files.entry(file.path).or_insert(place);
            }
        }
        for (name, files) in bearers.iter().filter(|(_, files)| files.len() > 1) {
            let together = files.values().any(|place| {
                let state = self.outcomes(*place, name);
                let ways = self.lookups.ways(state);
                ways.iter().any(|way| {
                    let extends = matches!(way.part, Some(Stands::Extends(_)));
                    let inits = self.lookups.index().with_an_init(&way.path);
                    way.lacks.is_none() && extends && inits > 1
                })
            });
            if together {
                builder.namespace(name);
            }
        }
    }

    /// Gives `builder` what each import of each file gives: its edges,
    /// each once for its file, and the external packages and the missing
    /// imports of each statement.
    fn edges(&mut self, builder: &mut Builder) {
        for file in 0..self.statements.len() {
            let Some(from) = self.path(file) else {
                continue;
            };
            let mut edges = Edges::new();
            let own = self.statements.get(file).cloned().unwrap_or_default();
            for statement in &own {
                let named = self.named.get(file).and_then(Option::as_ref);
                let gives = match asked(&statement.import.imported, named) {
                    Ok(asked) => {
                        let state = self.outcomes(file, &asked.name);
                        self.gives(state, &asked)
                    }
                    Err(written) => Rc::new(Folded {
                        missing: vec![written],
                        ..Folded::default()
                    }),
                };
                gives.put(builder, &mut edges, (from, file), statement);
            }
            for ((target, loads, mechanism), (certainty, line)) in edges {
                if let Some(to) = self.path(target) {
                    builder.edge(from, to, certainty, loads, mechanism, line);
                }
            }
        }
    }
}
