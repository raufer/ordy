// SPDX-License-Identifier: MIT OR Apache-2.0
//! Linking held to Python's own answers: the recorded files of the reference model's `tests/python/`, each tree linked with its roots given in each order (2.40 of `docs/spec/graph.md`), so that linking is held by what Python loaded and not by the model's reading.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;

use facts::{
    Body, Clause, ContentId, Defined, Definition, Enclosure, Extractor, Facts, Guard, Header,
    ParseStatus, Place, Within,
};
use model::recorded::{Assigned, BOUNDS, Gives, Text, Tree, families, judge, read};
use model::{Imported, Origin};
use ordy_graph::{Certainty, Codebase, Found, Graph, Head, LazyMode, Written, kind, link};

/// The recorded files, in the order of the model's families.
const FILES: [&str; 7] = [
    include_str!("../../../../../../../tools/model/tests/python/first.txt"),
    include_str!("../../../../../../../tools/model/tests/python/under-0.txt"),
    include_str!("../../../../../../../tools/model/tests/python/under-1.txt"),
    include_str!("../../../../../../../tools/model/tests/python/under-2-held.txt"),
    include_str!("../../../../../../../tools/model/tests/python/under-2-bare.txt"),
    include_str!("../../../../../../../tools/model/tests/python/under-3.txt"),
    include_str!("../../../../../../../tools/model/tests/python/hand.txt"),
];

/// Where every statement of a recorded tree stands: on the first line.
const PLACE: Place = Place {
    line: NonZeroU32::MIN,
    column: NonZeroU32::MIN,
};

/// Returns the import statement `imported` as a file's facts hold it, at
/// the top level.
fn import(imported: &Imported) -> facts::Import {
    let origin = |origin: &Origin| match origin {
        Origin::Absolute { module } => facts::Origin::Absolute {
            module: module.clone(),
        },
        Origin::Relative { level, module } => facts::Origin::Relative {
            level: *level,
            module: module.clone(),
        },
    };
    let imported = match imported {
        Imported::Module { module } => facts::Imported::Module {
            module: module.clone(),
            alias: None,
        },
        Imported::Name { origin: from, name } => facts::Imported::Name {
            origin: origin(from),
            name: name.clone(),
            alias: None,
        },
        Imported::Star { origin: from } => facts::Imported::Star {
            origin: origin(from),
        },
    };
    facts::Import {
        imported,
        place: PLACE,
        within: None,
        lazy: false,
        used_while_loading: None,
    }
}

/// Returns what the assignment to `__path__` that stands as `assigned`
/// says stands in, as a file's facts hold it: nothing at the top level.
fn around(assigned: Assigned) -> Option<Within> {
    match assigned {
        Assigned::Plain | Assigned::Annotated | Assigned::Augmented | Assigned::Itself => None,
        Assigned::Try => Some(Within::Guard(Guard::Try(Clause::Try { finally: false }))),
        Assigned::Except => Some(Within::Guard(Guard::Try(Clause::Except { finally: false }))),
        Assigned::If => Some(Within::Guard(Guard::If)),
        Assigned::Function => Some(Within::Body(Body::Function {
            name: "extend".to_owned(),
        })),
        Assigned::Class => Some(Within::Body(Body::Class {
            name: "Extend".to_owned(),
        })),
        Assigned::TypeChecking => Some(Within::Guard(Guard::TypeChecking)),
    }
}

/// Returns the facts of a file that holds `text`, as the recorder writes
/// it in Python: its one import, or its definitions, an assignment to
/// `__path__` with what it stands in, and none for one in a function's
/// body, whose names a file's facts leave out.
fn facts_of(text: &Text) -> Facts {
    let define = |defined, name: &str, within| Definition {
        defined,
        name: name.to_owned(),
        place: PLACE,
        within,
    };
    let mut enclosures = Vec::new();
    let mut imports = Vec::new();
    let mut definitions = Vec::new();
    match text {
        Text::Nothing => {}
        Text::Import(imported) => imports.push(import(imported)),
        Text::Binds(name) => definitions.push(define(Defined::Assignment, name, None)),
        Text::Defines(name) => definitions.push(define(Defined::Function, name, None)),
        Text::Path(assigned) => {
            let beside = match assigned {
                Assigned::Function => Some(Defined::Function),
                Assigned::Class => Some(Defined::Class),
                Assigned::TypeChecking => Some(Defined::Assignment),
                Assigned::Plain
                | Assigned::Annotated
                | Assigned::Augmented
                | Assigned::Try
                | Assigned::Except
                | Assigned::If
                | Assigned::Itself => None,
            };
            let named = beside.zip(assigned.beside());
            definitions.extend(named.map(|(defined, name)| define(defined, name, None)));
            let within = around(*assigned).map(|within| {
                enclosures.push(Enclosure {
                    within,
                    inside: None,
                });
                0
            });
            if *assigned != Assigned::Function {
                definitions.push(define(Defined::Assignment, "__path__", within));
            }
        }
    }
    Facts {
        header: Header {
            extractor: Extractor::new(1),
            content: ContentId::of(b""),
            parse: ParseStatus::Valid,
            caps: Vec::new(),
        },
        enclosures,
        definitions,
        imports,
        lazy_modules: Vec::new(),
        all: Vec::new(),
    }
}

/// Returns what linking gives each file asked of `tree`, its roots given
/// in `order`, read from the frozen graph: its module name, the targets
/// of its certain edges and of the edges that are possible alone, the
/// external packages that it names and the missing imports that it
/// writes; nothing where the tree is not linked or does not freeze.
fn linked(tree: &Tree, order: &[String]) -> BTreeMap<String, Gives> {
    let facts: Vec<Facts> = tree.files.iter().map(|(_, text)| facts_of(text)).collect();
    let files = tree.files.iter().zip(&facts);
    let found = Found::Given(order.to_vec());
    let codebase = Codebase {
        files: files
            .map(|((path, _), facts)| Written {
                path,
                kind: kind(path),
                facts,
            })
            .collect(),
        found: &found,
        lazy: LazyMode::Normal,
    };
    let Some(snapshot) = link(&codebase)
        .ok()
        .and_then(|builder| builder.freeze().ok())
    else {
        return BTreeMap::new();
    };
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let gives = |path: &String| {
        let file = graph.file(path)?;
        let to = |certainty| -> BTreeSet<String> {
            let edges = graph
                .edges_from(file)
                .filter(|edge| edge.certainty == certainty);
            let paths = edges.filter_map(|edge| graph.path(edge.to));
            paths.map(str::to_owned).collect()
        };
        let certain = to(Certainty::Certain);
        let external = graph.externals_from(file);
        let missing = graph.missing_from(file);
        let gives = Gives {
            module: graph.module(file).map(str::to_owned),
            possible: to(Certainty::Possible)
                .difference(&certain)
                .cloned()
                .collect(),
            certain,
            external: external
                .filter_map(|edge| graph.external_name(edge.package))
                .map(str::to_owned)
                .collect(),
            missing: missing.map(|import| import.name.to_owned()).collect(),
        };
        Some((path.clone(), gives))
    };
    tree.asked.iter().filter_map(gives).collect()
}

/// Under roots given in each order, linking reads each recorded statement as Python answered it, or as a bound of the model's list says.
///
/// Scenario: The seven recorded files of the reference model's `tests/python/` are read: what Python 3.15 loaded for each file asked of the 254 trees of the grid and of the 8 trees made by hand, on each order of each tree's roots. Each tree is given to `link` as files with their facts, written from what the tree says each file holds, with its roots given in that order, and what the frozen graph gives each file asked is held to Python's answer and to the model's list of bounds.
///
/// Expected behavior:
/// - no statement of any file is at odds: its file's module name is the name that Python ran it as, or none; its certain edges go to the files that Python loaded, each package's file on the way among them, and to no other; no edge is possible; and it names the external package, or writes the missing import, that Python's error gives, or neither; save where the bound that names the statement says how it differs, and no bound names a statement that reads as Python answered;
/// - every statement of each family is judged: for each tree, each order of its roots and each file asked;
/// - every entry of the list of bounds is met.
#[test]
fn linking_reads_each_recorded_statement_as_python_answered_on_each_order_or_as_a_bound_says() {
    let mut met = BTreeSet::new();
    for (text, (family, trees)) in FILES.iter().zip(families()) {
        let recording = read(text).unwrap();

        let judged = judge(&recording, linked);

        assert_eq!(judged.odds, Vec::<String>::new(), "{family}");
        let asked = |tree: &Tree| tree.orders().len() * tree.asked.len();
        assert_eq!(
            judged.judged,
            trees.iter().map(asked).sum::<usize>(),
            "{family}"
        );
        met.extend(judged.met);
    }
    assert_eq!(met, (0..BOUNDS.len()).collect::<BTreeSet<usize>>());
}
