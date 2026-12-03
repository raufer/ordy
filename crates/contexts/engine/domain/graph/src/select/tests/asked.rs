// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sets that selectors name on one small graph, asked at each sign, with and without a member in hand (sections 1, 3, 4 and 7 of `docs/spec/selector.md`).

use crate::{
    Binding, Builder, Certainty, FileId, Followed, Graph, Head, Kind, Loads, Point, Selector,
    Signs, Snapshot, Unbound,
};

/// What a selector follows where nothing else is said: every edge, up to
/// `mentioned`.
static EVERY: Followed = Followed::up_to(Point::Mentioned);

/// Returns a graph of five files: `app/a.py` imports `app/b.py`, which
/// imports `lib/d.py`, at import and certainly; `lib/d.py` may import
/// `app/web/c.py`; `app/a.py` loads `lib/d.py` later, as its parent
/// package; and the test file `tests/test_a.py` imports `app/a.py` for
/// types alone. `lib/d.py` imports the external package `google.cloud` at
/// import, and `app/b.py` imports `httpx` later. The unit `src/app` holds
/// the three files under `app`, `src/lib` holds `lib/d.py`, and `src/docs`
/// holds none.
fn snapshot() -> Snapshot {
    let mut builder = Builder::default();
    for path in ["app/a.py", "app/b.py", "app/web/c.py", "lib/d.py"] {
        builder.file(path, Kind::Source);
    }
    builder.file("tests/test_a.py", Kind::Test);
    let statement = "import statement";
    let at_import = Loads::AtImport;
    builder.edge(
        "app/a.py",
        "app/b.py",
        Certainty::Certain,
        at_import,
        statement,
        None,
    );
    builder.edge(
        "app/b.py",
        "lib/d.py",
        Certainty::Certain,
        at_import,
        statement,
        None,
    );
    builder.edge(
        "lib/d.py",
        "app/web/c.py",
        Certainty::Possible,
        at_import,
        statement,
        None,
    );
    let parent = "parent package";
    builder.edge(
        "app/a.py",
        "lib/d.py",
        Certainty::Certain,
        Loads::Later,
        parent,
        None,
    );
    let types = Loads::ForTypes;
    builder.edge(
        "tests/test_a.py",
        "app/a.py",
        Certainty::Certain,
        types,
        statement,
        None,
    );
    builder.package("google");
    builder.external("lib/d.py", "google.cloud", at_import, None);
    builder.external("app/b.py", "httpx", Loads::Later, None);
    builder.unit("src/app", &["app/a.py", "app/b.py", "app/web/c.py"]);
    builder.unit("src/lib", &["lib/d.py"]);
    builder.unit("src/docs", &[]);
    builder.freeze().unwrap()
}

/// Returns the signs that read the certain graph at both, following
/// `followed`.
const fn certain(followed: &Followed) -> Signs<'_> {
    Signs {
        positive: Certainty::Certain,
        negative: Certainty::Certain,
        followed,
    }
}

/// Returns what the set that `text` writes names on `graph`, read as
/// `signs` give, with `binding` in hand: its files and its external
/// packages, or its units, each by its name.
fn asked<'graph>(
    graph: &Graph<'graph, Head>,
    text: &str,
    signs: Signs<'_>,
    binding: Option<Binding<'_, Head>>,
) -> Result<Vec<&'graph str>, Unbound> {
    let set = Selector::read(text, "")
        .unwrap()
        .set(graph, signs, binding)?;
    if set.is_of_units() {
        return Ok(set
            .units(graph)
            .filter_map(|unit| graph.unit_name(unit))
            .collect());
    }
    let paths = set.files(graph).filter_map(|file| graph.path(file));
    let packages = set
        .externals()
        .filter_map(|package| graph.external_name(package));
    Ok(paths.chain(packages).collect())
}

/// A route's steps are what it avoids, never its ends, so a file of the set to avoid is reached, and one that the walk starts at goes on.
///
/// Scenario: on the certain graph, every edge followed, the reach of `app/a.py` and of `app/b.py`, and the dependents of `google.cloud` and of `lib/d.py`, are asked with sets to avoid and without.
///
/// Expected behavior:
/// - the reach of `app/a.py` holds what its routes reach, the external packages among them, and no possible edge's target;
/// - avoiding `app/b.py`, it holds `app/b.py` and what another route reaches, and not `httpx`, which only `app/b.py` imports;
/// - the reach of `app/b.py` avoiding `app/b.py` goes on from it;
/// - the dependents of `google.cloud` hold it and every file that reaches it, and avoiding `lib`, they stop at `lib/d.py`;
/// - the dependents of `lib/d.py` up to `at-import` follow no later edge and no edge for types.
#[test]
fn a_walk_avoids_the_steps_of_its_routes_and_never_their_ends() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ask = |text| asked(&graph, text, certain(&EVERY), None).unwrap();

    let whole = ask("reach(//app/a.py)");
    let around = ask("reach(//app/a.py, avoiding=//app/b.py)");
    let itself = ask("reach(//app/b.py, avoiding=//app/b.py)");
    let back = ask("dependents(ext:google)");
    let stopped = ask("dependents(ext:google, avoiding=//lib)");
    let early = ask("dependents(//lib/d.py, when=at-import)");

    let reached = ["app/a.py", "app/b.py", "lib/d.py", "google.cloud", "httpx"];
    assert_eq!(whole, reached);
    assert_eq!(around, ["app/a.py", "app/b.py", "lib/d.py", "google.cloud"]);
    assert_eq!(itself, ["app/b.py", "lib/d.py", "google.cloud", "httpx"]);
    let dependents = [
        "app/a.py",
        "app/b.py",
        "lib/d.py",
        "tests/test_a.py",
        "google.cloud",
    ];
    assert_eq!(back, dependents);
    assert_eq!(stopped, ["lib/d.py", "google.cloud"]);
    assert_eq!(early, ["app/a.py", "app/b.py", "lib/d.py"]);
}

/// The second part of a difference is read at the other sign, and so is a set to avoid.
///
/// Scenario: the reach of `app/b.py`, and `app/web/c.py` except that reach, are asked with the possible graph at a positive place and the certain one at a negative place, and the other way round; and a reach avoids a set whose dependents are read on the graph of the other sign.
///
/// Expected behavior:
/// - at a positive place on the possible graph, the reach of `app/b.py` holds `app/web/c.py`;
/// - `app/web/c.py` except that reach keeps it where the reach is read on the certain graph, and drops it where on the possible one;
/// - a set to avoid, the dependents of `app/web/c.py` but itself, holds nothing on the certain graph, so the reach of `app/b.py` on the possible graph avoids nothing; read the other way round, it holds `lib/d.py`, and the reach stops there.
#[test]
fn a_negative_place_is_read_on_the_graph_of_the_other_sign() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let strict = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &EVERY,
    };
    let ask = |text, signs| asked(&graph, text, signs, None).unwrap();
    let except = "//app/web/c.py except reach(//app/b.py)";
    let avoiding = "reach(//app/b.py, avoiding=dependents(//app/web/c.py) except //app/web/c.py)";

    let reached = ask("reach(//app/b.py)", strict);
    let kept = ask(except, strict);
    let dropped = ask(except, strict.flipped());
    let on = ask(avoiding, strict);
    let stopped = ask(avoiding, strict.flipped());

    let all = [
        "app/b.py",
        "app/web/c.py",
        "lib/d.py",
        "google.cloud",
        "httpx",
    ];
    assert_eq!(reached, all);
    assert_eq!(kept, ["app/web/c.py"]);
    assert_eq!(dropped, Vec::<&str>::new());
    assert_eq!(on, all);
    assert_eq!(stopped, ["app/b.py", "lib/d.py", "httpx"]);
}

/// Imports and importers are one hop, by import statements alone, up to their own point or that of their signs.
///
/// Scenario: on the certain graph, the imports and the importers of some files and of an external package are asked, with points and without, every edge followed and then the edges of the parent package alone.
///
/// Expected behavior:
/// - the imports of `app/a.py` are `app/b.py` alone, not the file that it loads as its parent package, nor what `app/b.py` imports;
/// - the imports of `app/b.py` hold `httpx`, and up to `at-import` do not;
/// - the importers of `httpx` are `app/b.py`, and those of `app/a.py` the test file whose edge is for types, which up to `loaded` is not;
/// - where the signs follow the parent package's edges alone, the imports are the same, and the reach of `app/a.py` holds `lib/d.py` and no external package.
#[test]
fn imports_and_importers_are_one_hop_by_import_statements_alone() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let parent = Followed::naming(Point::Mentioned, &["parent package"]);
    let ask = |text, followed| asked(&graph, text, certain(followed), None).unwrap();

    let imports = ask("imports(//app/a.py)", &EVERY);
    let further = ask("imports(//app/b.py)", &EVERY);
    let early = ask("imports(//app/b.py, when=at-import)", &EVERY);
    let outside = ask("importers(ext:httpx)", &EVERY);
    let tests = ask("importers(//app/a.py)", &EVERY);
    let loaded = ask("importers(//app/a.py, when=loaded)", &EVERY);
    let by_parent = ask("imports(//app/a.py)", &parent);
    let routes = ask("reach(//app/a.py)", &parent);

    assert_eq!(imports, ["app/b.py"]);
    assert_eq!(further, ["lib/d.py", "httpx"]);
    assert_eq!(early, ["lib/d.py"]);
    assert_eq!(outside, ["app/b.py"]);
    assert_eq!(tests, ["tests/test_a.py"]);
    assert_eq!(loaded, Vec::<&str>::new());
    assert_eq!(by_parent, ["app/b.py"]);
    assert_eq!(routes, ["app/a.py", "lib/d.py"]);
}

/// A reach follows its own point, or that of its signs where it is given none, and an edge into an external package by its hop word.
///
/// Scenario: on the certain graph, followed up to `at-import`, the reach of `app/a.py` is asked with no point and with `mentioned`.
///
/// Expected behavior:
/// - with no point it follows the edges at import alone: not the later edge to `lib/d.py`, nor the later one into `httpx`;
/// - with its own point `mentioned` it follows both.
#[test]
fn a_reach_follows_its_own_point_or_that_of_its_signs() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let early = Followed::up_to(Point::AtImport);
    let ask = |text| asked(&graph, text, certain(&early), None).unwrap();

    let own = ask("reach(//app/a.py)");
    let wider = ask("reach(//app/a.py, when=mentioned)");

    assert_eq!(own, ["app/a.py", "app/b.py", "lib/d.py", "google.cloud"]);
    let all = ["app/a.py", "app/b.py", "lib/d.py", "google.cloud", "httpx"];
    assert_eq!(wider, all);
}

/// `self` and `siblings(self)` name the member in hand as the place's sign reads it, and nothing where none is in hand.
///
/// Scenario: on the certain graph, `self`, `siblings(self)` and `//app except self` are asked with a member in hand whose files differ at the two signs, and `self` with none.
///
/// Expected behavior:
/// - `self` names the member's files, and `siblings(self)` the others';
/// - in the second part of a difference, `self` names the member's files as the flipped reading gives them;
/// - with no member in hand, `self` names no set, and the error says what to do.
#[test]
fn self_names_the_member_in_hand_as_its_place_reads_it() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let files = |paths: &[&str]| -> Vec<FileId<Head>> {
        paths.iter().filter_map(|path| graph.file(path)).collect()
    };
    let (member, siblings) = (files(&["app/a.py"]), files(&["app/b.py"]));
    let (member_flipped, siblings_flipped) = (files(&["app/web/c.py"]), files(&[]));
    let binding = Binding {
        member: &member,
        siblings: &siblings,
        member_flipped: &member_flipped,
        siblings_flipped: &siblings_flipped,
    };
    let ask = |text, binding| asked(&graph, text, certain(&EVERY), binding);

    let itself = ask("self", Some(binding));
    let others = ask("siblings(self)", Some(binding));
    let flipped = ask("//app except self", Some(binding));
    let unbound = ask("self", None);

    assert_eq!(itself, Ok(vec!["app/a.py"]));
    assert_eq!(others, Ok(vec!["app/b.py"]));
    assert_eq!(flipped, Ok(vec!["app/a.py", "app/b.py"]));
    assert_eq!(unbound, Err(Unbound));
    assert!(Unbound.to_string().contains("Ask it with a member in hand"));
}

/// Paths, globs, units, kinds and external packages name what they stand for, and units and files move between the two sorts.
///
/// Scenario: on the certain graph, atoms of each sort and the calls units and files are asked.
///
/// Expected behavior:
/// - a folder names the files under it, `**/a.py` each `a.py` at any depth, and `app/*` the files under each part of `app`;
/// - a unit's glob names each unit whose whole name it stands for, and a kind the files of that kind;
/// - `ext:google` names the packages under it, and `ext:goog` none;
/// - the files of a unit are its files, the units of a set of units that set, a unit of no file among them, the units of a folder those that hold a file of it, and the files of a reach hold no external package.
#[test]
fn each_atom_names_what_it_stands_for() {
    let snapshot = snapshot();
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let ask = |text| asked(&graph, text, certain(&EVERY), None).unwrap();

    let folder = ask("//app/web");
    let deep = ask("**/a.py");
    let under = ask("app/*");
    let units = ask("unit:src/*");
    let empty = ask("units(unit:src/docs)");
    let tests = ask("kind:test");
    let google = ask("ext:google");
    let part = ask("ext:goog");
    let files = ask("files(unit:src/lib)");
    let held = ask("units(//app/web)");
    let reached = ask("files(reach(//lib/d.py))");

    assert_eq!(folder, ["app/web/c.py"]);
    assert_eq!(deep, ["app/a.py"]);
    assert_eq!(under, ["app/a.py", "app/b.py", "app/web/c.py"]);
    assert_eq!(units, ["src/app", "src/docs", "src/lib"]);
    assert_eq!(empty, ["src/docs"]);
    assert_eq!(tests, ["tests/test_a.py"]);
    assert_eq!(google, ["google.cloud"]);
    assert_eq!(part, Vec::<&str>::new());
    assert_eq!(files, ["lib/d.py"]);
    assert_eq!(held, ["src/app"]);
    assert_eq!(reached, ["lib/d.py"]);
}
