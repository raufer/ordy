// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the names, what a dotted name gives and a file's module name among them, and of the edges into external packages and the missing imports.

use crate::Fails;
use crate::{
    Builder, Certainty, ExternalId, Followed, Given, Graph, Head, Kind, Loads, Point, Snapshot,
};

/// A dotted name resolves to the longest of its prefixes that gives something, and says how many parts it dropped.
///
/// Scenario: a graph is told that `app` gives `app.py`, `billing` gives `billing/__init__.py`, `billing.ledger` gives `billing/ledger.py`, `ns` gives a package with no file, and `ns.tool` gives `ns/tool.py`; nine names that hold one of them are resolved, then four that hold none, then five that are empty or have an empty part; and four names are asked what they give.
///
/// Expected behavior:
/// - `billing.ledger` resolves to itself, with no part dropped, and gives `billing/ledger.py`; `billing.ledger.Entry.new` to the same, with 2 parts dropped;
/// - `billing` resolves to itself and gives `billing/__init__.py`; `billing.invoice` and `billing.ledgers` to the same, each with 1 part dropped, the last since `billing.ledger` is no prefix of it that ends at a dot;
/// - `ns` resolves to itself and gives a package with no file; `ns.gone.deep` to the same, with 2 parts dropped; and `ns.tool` to itself, which gives `ns/tool.py`;
/// - `billin`, `apps`, `ledger` and `Billing.ledger` resolve to nothing;
/// - the empty name, `.`, `.billing`, `billing.` and `billing..ledger` resolve to nothing, though `billing` is what is left of the last two once a part is dropped;
/// - asked alone, `billing.ledger` gives its file, `ns` a package with no file, and `billing.invoice` and the empty name nothing.
#[test]
fn a_dotted_name_resolves_to_the_longest_of_its_prefixes_that_gives_something() {
    let given = [
        ("billing.ledger", "billing/ledger.py"),
        ("app", "app.py"),
        ("ns.tool", "ns/tool.py"),
        ("billing", "billing/__init__.py"),
    ];
    let mut builder = Builder::default();
    for (name, path) in given {
        builder.file(path, Kind::Source);
        builder.gives(name, path);
    }
    builder.package("ns");
    let snapshot = builder.freeze().unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let file = |path| Given::File(graph.file(path).unwrap());

    let resolved = |name| {
        let resolved = graph.resolve(name)?;
        Some((resolved.module(), resolved.dropped(), resolved.given()))
    };

    let ledger = |dropped| Some(("billing.ledger", dropped, file("billing/ledger.py")));
    let billing = |dropped| Some(("billing", dropped, file("billing/__init__.py")));
    assert_eq!(resolved("billing.ledger"), ledger(0));
    assert_eq!(resolved("billing.ledger.Entry.new"), ledger(2));
    assert_eq!(resolved("billing"), billing(0));
    assert_eq!(resolved("billing.invoice"), billing(1));
    assert_eq!(resolved("billing.ledgers"), billing(1));
    assert_eq!(resolved("ns"), Some(("ns", 0, Given::Package)));
    assert_eq!(resolved("ns.gone.deep"), Some(("ns", 2, Given::Package)));
    assert_eq!(
        resolved("ns.tool"),
        Some(("ns.tool", 0, file("ns/tool.py")))
    );
    for name in ["billin", "apps", "ledger", "Billing.ledger"] {
        assert_eq!(resolved(name), None, "{name}");
    }
    for name in ["", ".", ".billing", "billing.", "billing..ledger"] {
        assert_eq!(resolved(name), None, "{name}");
    }
    assert_eq!(graph.gives("billing.ledger"), file("billing/ledger.py"));
    assert_eq!(graph.gives("ns"), Given::Package);
    assert_eq!(graph.gives("billing.invoice"), Given::Nothing);
    assert_eq!(graph.gives(""), Given::Nothing);
}

/// A file's module name is one of the names that give it, and a file that no name gives has none.
///
/// Scenario: a package `a/__init__.py` is given the module name `a`; `a.py`, a module beside it that the package hides, and `late/a/b.py`, under a root that the package hides, are given none. `kit/tool.py` is given the module name `tool`, its name under the deepest root, and the graph is told that `kit` is a package with no file and that `kit.tool`, the file's name under the top, gives it too. The bytes are opened.
///
/// Expected behavior:
/// - each file gives its module name: `a` for `a/__init__.py`, `tool` for `kit/tool.py`, and none for `a.py` and `late/a/b.py`;
/// - `a` gives `a/__init__.py`, and `a.b` gives nothing: it resolves to `a`, with 1 part dropped;
/// - `tool` and `kit.tool` both give `kit/tool.py`;
/// - the dotted names that give something are listed as `a`, `kit`, `kit.tool` and `tool`, in that order, and `kit` gives a package with no file.
#[test]
fn a_file_s_module_name_is_one_of_the_names_that_give_it_and_a_file_that_no_name_gives_has_none() {
    let mut builder = Builder::default();
    for path in ["kit/tool.py", "late/a/b.py", "a.py", "a/__init__.py"] {
        builder.file(path, Kind::Source);
    }
    builder.gives("kit.tool", "kit/tool.py");
    builder.package("kit");
    builder.module("a/__init__.py", "a");
    builder.module("kit/tool.py", "tool");
    let snapshot = builder.freeze().unwrap();

    let snapshot = Snapshot::open(snapshot.into_bytes()).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let file = |path| graph.file(path).unwrap();
    let own = |path| graph.module(file(path));
    assert_eq!(
        (own("a/__init__.py"), own("kit/tool.py")),
        (Some("a"), Some("tool"))
    );
    assert_eq!((own("a.py"), own("late/a/b.py")), (None, None));
    let package = Given::File(file("a/__init__.py"));
    assert_eq!(
        (graph.gives("a"), graph.gives("a.b")),
        (package, Given::Nothing)
    );
    let resolved = graph.resolve("a.b").unwrap();
    assert_eq!(
        (resolved.module(), resolved.dropped(), resolved.given()),
        ("a", 1, package)
    );
    let tool = Given::File(file("kit/tool.py"));
    assert_eq!((graph.gives("tool"), graph.gives("kit.tool")), (tool, tool));
    let listed: Vec<_> = graph.given().map(|(name, _)| name).collect();
    assert_eq!(listed, ["a", "kit", "kit.tool", "tool"]);
    assert_eq!(graph.gives("kit"), Given::Package);
}

/// The edges into external packages and the missing imports stand in their order, each once, and no view follows an edge into a package.
///
/// Scenario: two source files are given, out of their order and some twice: edges from `a.py` into `requests` at import and later and into `attrs` for types only, and from `b.py` into `requests` later; and four missing imports of `a.py`: `pkg.zzz` later, `pkg.aaa` at import and later, and `..rel`, a name as it is written, at import; `pkg` is given as a package with no file. The bytes are opened.
///
/// Expected behavior:
/// - the external packages are `attrs` and `requests`, each found by its import root, and `django` by none;
/// - the edges from `a.py` go into `attrs` for types only, then into `requests` at import and later; the one from `b.py` into `requests` later;
/// - the missing imports of `a.py` are `..rel` at import, `pkg.aaa` at import and later, and `pkg.zzz` later; `b.py` has none, and the graph keeps 4;
/// - the possible graph up to `mentioned` follows no edge from `a.py`, and its components are the two files, each alone.
#[test]
fn the_edges_into_external_packages_and_the_missing_imports_stand_in_their_order() {
    let mut builder = Builder::default();
    builder.external("b.py", "requests", Loads::Later, None);
    builder.missing("a.py", "pkg.zzz", Loads::Later, None, Fails::default());
    builder.package("pkg");
    builder.external("a.py", "requests", Loads::Later, None);
    builder.file("b.py", Kind::Source);
    builder.missing("a.py", "pkg.aaa", Loads::Later, None, Fails::default());
    builder.external("a.py", "attrs", Loads::ForTypes, None);
    builder.missing("a.py", "..rel", Loads::AtImport, None, Fails::default());
    builder.external("a.py", "requests", Loads::AtImport, None);
    builder.file("a.py", Kind::Source);
    builder.missing("a.py", "pkg.aaa", Loads::AtImport, None, Fails::default());
    builder.external("a.py", "requests", Loads::Later, None);
    builder.missing("a.py", "pkg.zzz", Loads::Later, None, Fails::default());
    let snapshot = builder.freeze().unwrap();

    let snapshot = Snapshot::open(snapshot.into_bytes()).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let [a, b] = ["a.py", "b.py"].map(|path| graph.file(path).unwrap());

    let roots: Vec<_> = graph
        .externals()
        .map(|id| graph.import_root(id).unwrap())
        .collect();
    assert_eq!(roots, ["attrs", "requests"]);
    let found = |root| graph.external(root).map(ExternalId::index);
    assert_eq!(
        (found("attrs"), found("requests"), found("django")),
        (Some(0), Some(1), None)
    );
    let entering = |file| -> Vec<_> {
        let edges = graph.externals_from(file);
        edges
            .map(|edge| {
                (
                    edge.from,
                    graph.import_root(edge.package).unwrap(),
                    edge.loads,
                )
            })
            .collect()
    };
    assert_eq!(
        entering(a),
        [
            (a, "attrs", Loads::ForTypes),
            (a, "requests", Loads::AtImport),
            (a, "requests", Loads::Later)
        ]
    );
    assert_eq!(entering(b), [(b, "requests", Loads::Later)]);
    let missing: Vec<_> = graph
        .missing_from(a)
        .map(|missing| (missing.from, missing.name, missing.loads))
        .collect();
    assert_eq!(
        missing,
        [
            (a, "..rel", Loads::AtImport),
            (a, "pkg.aaa", Loads::AtImport),
            (a, "pkg.aaa", Loads::Later),
            (a, "pkg.zzz", Loads::Later)
        ]
    );
    assert_eq!(
        (graph.missing_from(b).count(), graph.missing_count()),
        (0, 4)
    );
    let view = graph.view(Certainty::Possible, &Followed::up_to(Point::Mentioned));
    assert_eq!(view.edges_from(a).count(), 0);
    let alone: Vec<_> = view.components().iter().map(<[_]>::len).collect();
    assert_eq!(alone, [1, 1]);
}

/// A file and an external package of a larger graph have nothing of the outside in a smaller one.
///
/// Scenario: a graph of two files, the second with an edge into the second of two external packages and with a missing import, gives its last file and its last package; they are given to a graph of one file with one edge into one package and one missing import, of the same role.
///
/// Expected behavior:
/// - in the smaller graph, no edge goes from that file into an external package, and it has no missing import;
/// - the package has no import root there.
#[test]
fn a_file_and_an_external_package_of_a_larger_graph_have_nothing_of_the_outside_in_a_smaller_one() {
    let built = |paths: &[&str], roots: &[&str]| {
        let mut builder = Builder::default();
        for path in paths {
            builder.file(path, Kind::Source);
            builder.missing(path, ".gone", Loads::AtImport, None, Fails::default());
            for root in roots {
                builder.external(path, root, Loads::AtImport, None);
            }
        }
        builder.freeze().unwrap()
    };
    let larger = built(&["a.py", "b.py"], &["one", "two"]);
    let larger: Graph<'_, Head> = Graph::of(&larger);
    let (file, package) = (
        larger.files().last().unwrap(),
        larger.externals().last().unwrap(),
    );
    let smaller = built(&["a.py"], &["one"]);

    let smaller: Graph<'_, Head> = Graph::of(&smaller);

    assert_eq!(smaller.externals_from(file).count(), 0);
    assert_eq!(smaller.missing_from(file).count(), 0);
    assert_eq!(smaller.import_root(package), None);
}

/// A dotted name that several files bear answers with each of them, in the order of their paths, and a name said to give a file gives no package with no file.
///
/// Scenario: a builder is given the files `one/ns/__init__.py`, `two/ns/__init__.py` and `two/ns/m.py`; the two `__init__.py` are each given the module name `ns`, the second first; `two/ns/m.py` is given `ns.m`, which is also said to give a package with no file; and the name `ns` is said to be a namespace package's. The builder is asked the names that several files bear, frozen, and its bytes opened.
///
/// Expected behavior:
/// - the builder freezes, and its bytes open;
/// - `ns` gives several files, the two `__init__.py` in the order of their paths, and each of them has `ns` as its module name;
/// - `ns.m` gives its one file, and `ns.m.Entry` resolves to it with one part dropped;
/// - the names that give something are `ns` and `ns.m`, each once;
/// - the builder's names that several files bear are `ns` alone, a namespace package's, with its two files.
#[test]
fn a_name_that_several_files_bear_answers_with_each_in_the_order_of_their_paths() {
    let (first, second, module) = ("one/ns/__init__.py", "two/ns/__init__.py", "two/ns/m.py");
    let mut builder = Builder::default();
    for path in [module, second, first] {
        builder.file(path, Kind::Source);
    }
    builder.module(second, "ns");
    builder.module(first, "ns");
    builder.module(module, "ns.m");
    builder.package("ns.m");
    builder.namespace("ns");

    let borne = builder.borne();
    let snapshot = builder.freeze().unwrap();
    let snapshot = Snapshot::open(snapshot.into_bytes()).unwrap();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);

    let paths = |given| -> Vec<&str> {
        let files = graph.files_of(given).into_iter();
        files.filter_map(|file| graph.path(file)).collect()
    };
    assert!(matches!(graph.gives("ns"), Given::Several(_)));
    assert_eq!(paths(graph.gives("ns")), [first, second]);
    let named = |path: &str| graph.file(path).and_then(|file| graph.module(file));
    assert_eq!((named(first), named(second)), (Some("ns"), Some("ns")));
    assert_eq!(
        Some(graph.gives("ns.m")),
        graph.file(module).map(Given::File)
    );
    let resolved = graph.resolve("ns.m.Entry").unwrap();
    assert_eq!((resolved.module(), resolved.dropped()), ("ns.m", 1));
    assert_eq!(paths(resolved.given()), [module]);
    let listed: Vec<&str> = graph.given().map(|(name, _)| name).collect();
    assert_eq!(listed, ["ns", "ns.m"]);
    let namespace = crate::Borne {
        way: crate::Way::NamespacePackage,
        files: vec![first.to_owned(), second.to_owned()],
    };
    assert_eq!(
        borne.into_iter().collect::<Vec<_>>(),
        [("ns".to_owned(), namespace)]
    );
}
