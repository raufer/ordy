// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking by hand: `hop.rs` holds the hop word of each place where a statement stands; `lazy.rs` a file's list of lazy modules and a run's lazy mode; `names.rs` the module names and what the dotted names give under several roots; `statements.rs` what each form of statement names; `possible.rs` the one edge that is possible. This file holds what they share: facts written out, and a codebase linked, frozen and read.

use std::num::NonZeroU32;

use facts::{
    ContentId, Defined, Definition, Extractor, Facts, Header, Import, Imported, Origin,
    ParseStatus, Place, Within,
};

use super::{Codebase, LazyMode, TOP, Written, link};
use crate::{Certainty, Graph, Head, Kind, Loads, Snapshot};

mod hop;
mod lazy;
mod names;
mod possible;
mod statements;

/// The place of every statement written out here: nothing reads it.
const PLACE: Place = Place {
    line: NonZeroU32::MIN,
    column: NonZeroU32::MIN,
};

/// Returns an import of `imported` that stands at the top level.
fn imports(imported: Imported) -> Import {
    Import {
        imported,
        place: PLACE,
        within: Vec::new(),
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns `import a.b.c`, for the module `module`.
fn module(module: &str) -> Import {
    imports(Imported::Module {
        module: module.to_owned(),
        alias: None,
    })
}

/// Returns the origin that `module` writes: a name from the top, or, where
/// it opens with dots, that many dots and the name after them, if any.
fn origin(module: &str) -> Origin {
    let name = module.trim_start_matches('.');
    let dots = u32::try_from(module.len() - name.len()).unwrap();
    match NonZeroU32::new(dots) {
        None => Origin::Absolute {
            module: name.to_owned(),
        },
        Some(level) => Origin::Relative {
            level,
            module: (!name.is_empty()).then(|| name.to_owned()),
        },
    }
}

/// Returns `from a.b import c`, or `from ..a import c`, for `module` as
/// it is written and the name `name`.
fn from(module: &str, name: &str) -> Import {
    imports(Imported::Name {
        origin: origin(module),
        name: name.to_owned(),
        alias: None,
    })
}

/// Returns `from a.b import *`, for `module` as it is written.
fn star(module: &str) -> Import {
    imports(Imported::Star {
        origin: origin(module),
    })
}

/// Returns `import` standing in `within`, from the outside in.
fn standing(mut import: Import, within: &[Within]) -> Import {
    import.within = within.to_vec();
    import
}

/// Returns a definition of `name` by an assignment that stands in
/// `within`, from the outside in.
fn defines(name: &str, within: &[Within]) -> Definition {
    Definition {
        defined: Defined::Assignment,
        name: name.to_owned(),
        place: PLACE,
        within: within.to_vec(),
    }
}

/// Returns the facts of a file that holds `imports` and `definitions`.
fn says(imports: Vec<Import>, definitions: Vec<Definition>) -> Facts {
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        definitions,
        imports,
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// Returns the snapshot of the codebase of `files`, each a path and its
/// facts, every one a source file, under `roots`.
fn linked(files: &[(&str, Facts)], roots: &[&str]) -> Snapshot {
    linked_under(files, roots, LazyMode::Normal)
}

/// Returns the snapshot of the codebase of `files` under `roots`, whose
/// runs are of the lazy mode `lazy`.
fn linked_under(files: &[(&str, Facts)], roots: &[&str], lazy: LazyMode) -> Snapshot {
    let codebase = Codebase {
        files: files
            .iter()
            .map(|(path, facts)| Written {
                path,
                kind: Kind::Source,
                facts,
            })
            .collect(),
        roots: roots.to_vec(),
        lazy,
    };
    link(&codebase).freeze().unwrap()
}

/// Returns the edges that go from the file at `path` in `graph`, each as
/// the path that it goes to, its certainty, its hop word and its label,
/// in the graph's order.
fn loaded<'bytes>(
    graph: &Graph<'bytes, Head>,
    path: &str,
) -> Vec<(&'bytes str, Certainty, Loads, &'bytes str)> {
    let file = graph.file(path).unwrap();
    graph
        .edges_from(file)
        .map(|edge| {
            (
                graph.path(edge.to).unwrap(),
                edge.certainty,
                edge.loads,
                graph.label(edge.mechanism).unwrap(),
            )
        })
        .collect()
}

/// A path given twice is one file, which says what the first of the two says.
///
/// Scenario: a codebase under the top gives `app.py` twice, first with `import first` and then with `import second`, and gives `first.py` and `second.py`; it is linked and frozen. Then the second `app.py` is given as a test file, and the codebase is linked again.
///
/// Expected behavior:
/// - the graph holds three files, and `app.py` loads `first.py` alone;
/// - the codebase whose two `app.py` are of two kinds is refused at the freeze, as a file of both kinds.
#[test]
fn a_path_given_twice_is_one_file_that_says_what_the_first_says() {
    let (first, second) = (
        says(vec![module("first")], vec![]),
        says(vec![module("second")], vec![]),
    );
    let empty = says(vec![], vec![]);
    let file = |path, facts, kind| Written { path, kind, facts };
    let mut codebase = Codebase {
        files: vec![
            file("app.py", &first, Kind::Source),
            file("app.py", &second, Kind::Source),
            file("first.py", &empty, Kind::Source),
            file("second.py", &empty, Kind::Source),
        ],
        roots: vec![TOP],
        lazy: LazyMode::Normal,
    };

    let snapshot = link(&codebase).freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    codebase.files[1].kind = Kind::Test;
    let refused = link(&codebase).freeze().err();

    assert_eq!(graph.files().len(), 3);
    let statement = (
        "first.py",
        Certainty::Certain,
        Loads::AtImport,
        super::IMPORT_STATEMENT,
    );
    assert_eq!(loaded(&graph, "app.py"), [statement]);
    let kinds = crate::BuildError::Kinds {
        path: "app.py".to_owned(),
    };
    assert_eq!(refused, Some(kinds));
}
