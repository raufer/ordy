// SPDX-License-Identifier: MIT OR Apache-2.0
//! A codebase as written, read into a builder: each file with its kind and its module name, what each dotted name gives, the names that several files bear, and each import, read on every order of the roots that counts for its file, as its edges, an edge into an external package or a missing import (2.21 to 2.27, 2.36 and 2.53 to 2.59 of `docs/spec/graph.md`).

use std::fmt;

use std::collections::{BTreeMap, BTreeSet};

use facts::Raised;

use super::codebase::{Codebase, Written};
use super::fold::{Asks, Edges, Folded, folded, put_edges};
use super::lazy::LazyModules;
use super::lookup::{Lookup, Path, Stands};
use super::makes::Makes;
use super::names::{KEYWORDS, Named};
use super::order::Group;
use super::pytest;
use super::statement::{Asked, Reader, Statement, asked};
use super::sure::{Asking, Sure, may_make};
use super::table::{Asker, given};
use super::walk::{Lookups, Outcomes};
use crate::build::Builder;
use crate::edge::Loads;
use crate::graph::Fails;
use crate::kind::TEST_NAMES;
use crate::stdlib::{NAMES, READ};

/// The number of what linking gives: raised with every change to what
/// [`link`], [`roots`](crate::roots), [`kind`](crate::kind) and a freeze
/// of what `link` builds give for the same input, so that what a cache
/// keeps under it is never read for what another linking gives. The pin
/// of `tests/it/link/pinned.rs` fails where what they give over its inputs
/// moves and this number does not.
pub const LINKER: u32 = 6;

/// What linking reads that no codebase gives, each list whole and in its
/// order, so that the pin beside [`LINKER`] holds them: the names of the
/// standard library that [`standard_library`](crate::standard_library)
/// answers by, and the newest final version read of each minor version of
/// Python whose lists they join; the keywords of Python, which no import
/// writes as a part of a name; and the names that [`kind`](crate::kind)
/// reads a test file by.
pub const LINKER_READS: [&[&str]; 4] = [&NAMES, &READ, &KEYWORDS, &TEST_NAMES];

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
/// the line on which its statement starts, as the file's facts place it;
/// and the edges of pytest's loading, each certain, at import and with no
/// line: from each file to each conftest whose folder holds it, and from
/// a test module or a conftest to the `__init__.py` of each folder whose
/// package pytest loads on the way to it.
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
///     strings: Vec::new(),
///     chains: Vec::new(),
///     fixtures: Vec::new(),
///     requests: Vec::new(),
///     pytest_plugins: Vec::new(),
///     pragmas: Vec::new(),
///     folded: Vec::new(),
///     catching: Vec::new(),
///     installs: false,
///     main_guards: Vec::new(),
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
    link_ignoring(codebase, &|_| false)
}

/// Returns the content of the graph of `codebase`, as [`link`] gives it,
/// where `ignored` says whether the repository's own ignore rules ignore a
/// path of the tree: each missing import whose missing part's file would
/// stand at such a path, in a place where the part is looked up on an
/// order that counts, is kept as ignored there (2.68 of
/// `docs/spec/graph.md`), with the least such path given to the builder
/// beside the content. `ignored` is asked only of such paths, each once.
///
/// # Errors
///
/// As [`link`] says.
pub fn link_ignoring(
    codebase: &Codebase<'_>,
    ignored: &dyn Fn(&str) -> bool,
) -> Result<Builder, Twice> {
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
    linking.edges(&mut builder, ignored);
    let paths: BTreeSet<&str> = codebase.files.iter().map(|file| file.path).collect();
    pytest::give(&paths, &mut builder);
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
    /// What each file makes at its top level whatever the order (2.24).
    makes: Vec<Makes<'given>>,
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
        let mut statements: Vec<Vec<Statement<'given>>> = Vec::with_capacity(files);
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
        let made = codebase.files.iter().zip(&statements);
        let makes = made.map(|(file, own)| Makes::of(file.facts, own)).collect();
        Self {
            codebase,
            lookups,
            named,
            own,
            any: vec![None; files],
            statements,
            makes,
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

    /// Returns the import of `asked` as the orders that count for the
    /// file at `file` take the name that it is looked up by (2.56): those
    /// that have the file's own project first; or, where on one of them
    /// the name passes through a namespace package of which several
    /// roots hold an `__init__.py`, those that have the projects in any
    /// order (2.59).
    fn outcomes(&mut self, file: usize, asked: &Asked<'_>) -> Outcomes {
        let own = self.own.get(file).copied().unwrap_or_default();
        let (name, from) = (asked.name.as_str(), asked.from);
        let Some(first) = self.lookups.index().stands_first(file) else {
            return self.lookups.imported(None, own, name, from);
        };
        if let Some(read) = self.lookups.imported_own_first(first, own, name, from) {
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
        self.lookups.imported(None, any, name, from)
    }

    /// Returns what the import of `asked` gives over `outcomes`, its
    /// ways on the orders that count (2.57, 2.58).
    fn gives(&mut self, outcomes: &Outcomes, asked: &Asked<'_>) -> Folded {
        let (makes, statements) = (&self.makes, &self.statements);
        let may_make = |file: usize, name: &str| may_make(makes, statements, file, name);
        let index = self.lookups.index();
        let own = outcomes.first;
        let would_be = |path: &Path, part: (&str, bool)| index.would_be(path, part, own);
        let sure = &mut self.sure;
        let mut asking = Asking {
            first: outcomes.first,
            lookups: &mut self.lookups,
            codebase: self.codebase,
            statements,
            makes,
        };
        let mut unsure = |binder: usize, name: &str, target: usize, group: Group| {
            sure.unsure(&mut asking, binder, name, target, group)
        };
        let mut asks = Asks {
            may_make: &may_make,
            unsure: &mut unsure,
            would_be: &would_be,
        };
        folded(outcomes.ways(), asked, &mut asks)
    }

    /// Returns the dotted `name` as the orders that count for the file
    /// at `file` take it.
    fn named(&mut self, file: usize, name: &str) -> Outcomes {
        let asked = Asked {
            name: name.to_owned(),
            from: None,
        };
        self.outcomes(file, &asked)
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
                let outcomes = self.named(*place, name);
                outcomes.ways().any(|(_, way)| {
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
    /// each once for its file and in groups of one manner and one line,
    /// and the external packages and the missing imports of each statement,
    /// each missing import ignored where `ignored` ignores a path at which
    /// its file would stand.
    fn edges(&mut self, builder: &mut Builder, ignored: &dyn Fn(&str) -> bool) {
        let mut pending = Vec::new();
        let mut at_import = Vec::new();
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
                        let outcomes = self.outcomes(file, &asked);
                        self.gives(&outcomes, &asked)
                    }
                    Err(written) => Folded {
                        missing: vec![written],
                        raised: Raised::ImportError,
                        ..Folded::default()
                    },
                };
                gives.put(builder, (&mut edges, &mut pending), (from, file), statement);
            }
            let loaded = edges
                .keys()
                .filter(|(_, loads, _)| *loads == Loads::AtImport);
            at_import.extend(loaded.map(|(target, ..)| (file, *target)));
            put_edges(builder, from, edges, &|target| self.path(target));
        }
        let installs = self.codebase.files.iter().map(|file| file.facts.installs);
        let tainted = tainted(installs.collect(), &at_import);
        // Each path is asked once, whichever missing imports would have
        // their file there.
        let mut answers: BTreeMap<String, bool> = BTreeMap::new();
        for missing in pending {
            let Some(path) = self.path(missing.file) else {
                continue;
            };
            let installed = missing
                .on_the_way
                .iter()
                .any(|file| tainted.get(*file).copied().unwrap_or(false));
            let mut asked = |at: &String| {
                *answers
                    .entry(at.clone())
                    .or_insert_with(|| ignored(at.as_str()))
            };
            let at = missing.would_be.iter().filter(|at| asked(at)).min();
            if let Some(at) = at {
                builder.ignored_at(path, &missing.name, missing.loads, at);
            }
            let fails = Fails {
                installed,
                ignored: at.is_some(),
                ..missing.fails
            };
            builder.missing(path, &missing.name, missing.loads, missing.line, fails);
        }
    }
}

/// Returns, for each file by its place, whether it reaches at import a
/// file that installs names, itself among them (2.62): one walk back from
/// the installers, `installs` saying which files are, over the edges at
/// import `at_import`, each a file's place and its target's.
fn tainted(installs: Vec<bool>, at_import: &[(usize, usize)]) -> Vec<bool> {
    let mut back: Vec<Vec<usize>> = vec![Vec::new(); installs.len()];
    for (from, to) in at_import {
        if let Some(sources) = back.get_mut(*to) {
            sources.push(*from);
        }
    }
    let mut waiting: Vec<usize> = (0..installs.len())
        .filter(|file| installs.get(*file).copied().unwrap_or(false))
        .collect();
    let mut tainted = installs;
    while let Some(file) = waiting.pop() {
        for source in back.get(file).into_iter().flatten() {
            if let Some(slot) = tainted.get_mut(*source)
                && !*slot
            {
                *slot = true;
                waiting.push(*source);
            }
        }
    }
    tainted
}
