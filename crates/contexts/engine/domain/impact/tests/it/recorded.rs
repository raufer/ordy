// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests that a recording owes: each use as a change touches it, each actor, a load followed as an edge, and what a recorded use explains, on graphs written by hand (section 6 of `docs/spec/impact.md`).

use graph::{Alignment, Builder, Certainty, Graph, Head, Kind, Loads, Snapshot};
use ordy_impact::{
    Actor, Chains, Change, Ran, Reason, Recorded, Recording, Selection, Start, Step, Touch,
    Touches, select,
};

/// Returns a graph of `paths` and `edges`, each certain, at import by an
/// import statement.
fn frozen(paths: &[&str], edges: &[(&str, &str)]) -> Snapshot {
    let edges: Vec<(&str, &str, Certainty)> = edges
        .iter()
        .map(|(from, to)| (*from, *to, Certainty::Certain))
        .collect();
    built(paths, &edges)
}

/// Returns a graph of `paths` and `edges`, each with how surely, at import
/// by an import statement.
#[expect(
    clippy::unwrap_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn built(paths: &[&str], edges: &[(&str, &str, Certainty)]) -> Snapshot {
    let mut builder = Builder::default();
    for path in paths {
        builder.file(path, Kind::Source);
    }
    for (from, to, certainty) in edges {
        let label = "import statement";
        builder.edge(from, to, *certainty, Loads::AtImport, label, None);
    }
    Snapshot::open(builder.freeze().unwrap().into_bytes()).unwrap()
}

/// Returns a whole recording of `actors`, each path of `used` with the places of the actors that opened, loaded, listed and checked it.
fn recording(actors: Vec<Actor>, used: &[(&str, [&[u32]; 4])]) -> Recording {
    let recorded = Recorded {
        name: "r1".to_owned(),
        revision: "c1".to_owned(),
        ran: Ran::Whole,
        actors,
    };
    let used = used
        .iter()
        .map(|(path, by)| ((*path).to_owned(), by.map(<[u32]>::to_vec)));
    Recording::new(recorded, used)
}

/// What a test asks of one change: the graph of both sides, the Python files that it touches, every path that it touches with how, and the folders that the side lacking a path holds.
struct Asked<'a> {
    /// The graph of the base and of the head.
    graph: &'a Snapshot,
    /// The Python files that the change touches.
    touched: &'a [&'a str],
    /// Every path that the change touches, with how.
    touches: &'a [(&'a str, Touch)],
    /// The folders that the side lacking a path holds.
    held: &'a [&'a str],
}

/// Returns what the change that `asked` names owes with `recording`, each test with its chain, and the change itself for the chain of one.
fn selected(asked: &Asked<'_>, recording: &Recording) -> Selection {
    let head: Graph<'_, Head> = Graph::of(asked.graph);
    let aligned = Alignment::of(Graph::of(asked.graph), head);
    let change = changed(asked, &aligned, recording);
    select(&head, &[change], Chains::Kept)
}

/// Returns the change that `asked` names, aligned as `aligned`, with what `recording` shows of it.
fn changed<'a>(
    asked: &'a Asked<'a>,
    aligned: &'a Alignment<'_, '_>,
    recording: &Recording,
) -> Change<'a, 'a, 'a> {
    let paths = asked
        .touches
        .iter()
        .map(|(path, touch)| ((*path).to_owned(), *touch));
    let touches = Touches::new(paths, |folder, _| asked.held.contains(&folder));
    Change::new(aligned, asked.touched.iter().copied(), []).recorded(touches, Some(recording))
}

/// Returns each test that `selection` owes, by its path, with its reason.
fn reasons(selection: &Selection) -> Vec<(&str, &Reason)> {
    let tests = selection.tests.iter();
    tests
        .map(|test| (test.path.as_str(), &test.reason))
        .collect()
}

/// Returns a reason by the recording, its chain of `hops` certain hops ending at `start`.
const fn recorded(hops: usize, start: Start) -> Reason {
    Reason::Recorded {
        certainty: Certainty::Certain,
        hops,
        start,
    }
}

/// Returns a touched path as a start.
fn touched(path: &str) -> Start {
    Start::Touched(path.to_owned())
}

/// Opening and loading are touched by a path's contents and its existence, and checking by its existence, and by its contents only where nobody opened or loaded it.
///
/// Scenario: five tests that nothing loads; a recording in which `test_a.py` opened `x.yaml`, which `test_b.py` checked; `test_c.py` checked `y.yaml`, which nobody opened; and `test_d.py` checked `z.yaml`, which `test_e.py` loaded; the change edits `x.yaml` and `y.yaml` and removes `z.yaml`.
///
/// Expected behavior:
/// - `test_a.py` is owed by the recording, its chain one hop to `x.yaml`, and `test_b.py` is not, since `x.yaml` was opened;
/// - `test_c.py` is owed by `y.yaml`, which nobody opened, and `test_d.py` and `test_e.py` by `z.yaml`, whose existence the change touches;
/// - every touched path is explained.
#[test]
fn each_use_is_touched_by_what_the_change_does_to_its_path() {
    let tests = [
        "test_a.py",
        "test_b.py",
        "test_c.py",
        "test_d.py",
        "test_e.py",
    ];
    let graph = frozen(&tests, &[]);
    let actors = tests
        .iter()
        .map(|test| Actor::Test((*test).to_owned()))
        .collect();
    let recording = recording(
        actors,
        &[
            ("x.yaml", [&[0], &[], &[], &[1]]),
            ("y.yaml", [&[], &[], &[], &[2]]),
            ("z.yaml", [&[], &[4], &[], &[3]]),
        ],
    );
    let touches = [
        ("x.yaml", Touch::Edited),
        ("y.yaml", Touch::Edited),
        ("z.yaml", Touch::Removed),
    ];
    let asked = Asked {
        graph: &graph,
        touched: &[],
        touches: &touches,
        held: &[],
    };

    let selection = selected(&asked, &recording);

    assert_eq!(
        reasons(&selection),
        [
            ("test_a.py", &recorded(1, touched("x.yaml"))),
            ("test_c.py", &recorded(1, touched("y.yaml"))),
            ("test_d.py", &recorded(1, touched("z.yaml"))),
            ("test_e.py", &recorded(1, touched("z.yaml"))),
        ]
    );
    let chain = selection.tests[0]
        .chain
        .as_ref()
        .map(|chain| chain.steps.clone());
    let hop = Step::Recorded {
        from: "test_a.py".to_owned(),
        to: "x.yaml".to_owned(),
    };
    assert_eq!(chain, Some(vec![hop]));
    assert_eq!(selection.unexplained, Vec::<String>::new());
}

/// A folder's list is touched by a path added in it, or beneath it where the base lacks the folders between, and the list of every path by any path added or removed, which it explains not.
///
/// Scenario: tests that nothing loads; a recording in which `test_a.py` listed `plugins`, `test_b.py` listed `plugins/new` and `test_d.py` listed every path, `**`; one change adds `plugins/new/rates.yaml` where the base holds `plugins` and not `plugins/new`; another edits `plugins/old.yaml`; a third adds `docs/new.txt`.
///
/// Expected behavior:
/// - the first owes `test_a.py` by `plugins` and `test_b.py` by `plugins/new`, each listed, and `test_d.py` by `**`, and the path is explained;
/// - the second owes no test, and `plugins/old.yaml`, which nothing explains, is left;
/// - the third owes `test_d.py` alone, and `docs/new.txt` is left, since a list of every path explains nothing.
#[test]
fn a_list_is_touched_by_its_folder_s_entries_and_every_path_s_list_explains_nothing() {
    let tests = ["test_a.py", "test_b.py", "test_d.py"];
    let graph = frozen(&tests, &[]);
    let actors = tests
        .iter()
        .map(|test| Actor::Test((*test).to_owned()))
        .collect();
    let recording = recording(
        actors,
        &[
            ("**", [&[], &[], &[2], &[]]),
            ("plugins", [&[], &[], &[0], &[]]),
            ("plugins/new", [&[], &[], &[1], &[]]),
        ],
    );
    let ask = |touches: &[(&str, Touch)]| {
        let asked = Asked {
            graph: &graph,
            touched: &[],
            touches,
            held: &["plugins", "docs"],
        };
        let selection = selected(&asked, &recording);
        let reasons: Vec<(String, Reason)> = selection
            .tests
            .iter()
            .map(|test| (test.path.clone(), test.reason.clone()))
            .collect();
        (reasons, selection.unexplained)
    };
    let listed = |hops, path: &str| recorded(hops, Start::Listed(path.to_owned()));

    let added = ask(&[("plugins/new/rates.yaml", Touch::Added)]);
    let edited = ask(&[("plugins/old.yaml", Touch::Edited)]);
    let beside = ask(&[("docs/new.txt", Touch::Added)]);

    assert_eq!(
        added,
        (
            vec![
                ("test_a.py".to_owned(), listed(1, "plugins")),
                ("test_b.py".to_owned(), listed(1, "plugins/new")),
                ("test_d.py".to_owned(), listed(1, "**")),
            ],
            Vec::new()
        )
    );
    assert_eq!(edited, (Vec::new(), vec!["plugins/old.yaml".to_owned()]));
    assert_eq!(
        beside,
        (
            vec![("test_d.py".to_owned(), listed(1, "**"))],
            vec!["docs/new.txt".to_owned()]
        )
    );
}

/// The top folder, `.`, is read wherever a folder is: its list is touched by a path added or removed at the top, or beneath it where the base lacks the folders between, and it owes every test.
///
/// Scenario: the tests `test_a.py` and `tests/test_b.py`, which nothing loads; a recording in which `test_a.py` listed `.` and the folder `.` opened `conf.yaml`; the changes add `new.txt`, remove `old.txt`, add `deep/x.yaml` where the base lacks `deep`, add `tests/new.txt` where the base holds `tests`, and edit `conf.yaml`.
///
/// Expected behavior:
/// - each of the first three owes `test_a.py` by `.`, listed, and the path is explained;
/// - the fourth owes no test, and `tests/new.txt` is left;
/// - the last owes both tests by one hop to `conf.yaml`.
#[test]
fn the_top_folder_is_read_wherever_a_folder_is() {
    let graph = frozen(&["test_a.py", "tests/test_b.py"], &[]);
    let actors = vec![
        Actor::Test("test_a.py".to_owned()),
        Actor::Folder(".".to_owned()),
    ];
    let recording = recording(
        actors,
        &[
            (".", [&[], &[], &[0], &[]]),
            ("conf.yaml", [&[1], &[], &[], &[]]),
        ],
    );
    let ask = |path: &str, touch: Touch| {
        let touches = [(path, touch)];
        let asked = Asked {
            graph: &graph,
            touched: &[],
            touches: &touches,
            held: &["tests"],
        };
        let selection = selected(&asked, &recording);
        let tests = selection.tests.iter();
        let owed: Vec<(String, Reason)> = tests
            .map(|test| (test.path.clone(), test.reason.clone()))
            .collect();
        (owed, selection.unexplained)
    };
    let top = || {
        vec![(
            "test_a.py".to_owned(),
            recorded(1, Start::Listed(".".to_owned())),
        )]
    };
    let conf = || recorded(1, touched("conf.yaml"));

    for (path, touch) in [
        ("new.txt", Touch::Added),
        ("old.txt", Touch::Removed),
        ("deep/x.yaml", Touch::Added),
    ] {
        assert_eq!(ask(path, touch), (top(), Vec::new()), "{path}");
    }
    assert_eq!(
        ask("tests/new.txt", Touch::Added),
        (Vec::new(), vec!["tests/new.txt".to_owned()])
    );
    assert_eq!(
        ask("conf.yaml", Touch::Edited),
        (
            vec![
                ("test_a.py".to_owned(), conf()),
                ("tests/test_b.py".to_owned(), conf())
            ],
            Vec::new()
        )
    );
}

/// A folder owes each test beneath it, a file each test that reaches it, and the run as a whole owes every test, which the selection says apart.
///
/// Scenario: the tests `tests/api/test_one.py`, `tests/api/test_two.py`, `tests/test_other.py` and `test_far.py`, which loads `shop/files.py`; a recording in which the folder `tests/api` and the file `shop/files.py` opened `shop/prices.yaml`, the folder alone opened `tests/api/data.json`, the folder `docs`, beneath which no test stands, opened `docs/data.json`, and the run as a whole opened `shop/rates.yaml`; the change edits all four.
///
/// Expected behavior:
/// - the two tests beneath `tests/api` are owed by one hop to `shop/prices.yaml`, and `tests/test_other.py` is not;
/// - `test_far.py` is owed by two hops, the edge to `shop/files.py` then the use;
/// - `shop/rates.yaml` is one that the run touched; every path is explained but `docs/data.json`, which no test's use explains.
#[test]
fn a_folder_owes_its_tests_a_file_those_that_reach_it_and_the_run_every_test() {
    let paths = [
        "shop/files.py",
        "test_far.py",
        "tests/api/test_one.py",
        "tests/api/test_two.py",
        "tests/test_other.py",
    ];
    let graph = frozen(&paths, &[("test_far.py", "shop/files.py")]);
    let actors = vec![
        Actor::Folder("tests/api".to_owned()),
        Actor::File("shop/files.py".to_owned()),
        Actor::Run,
        Actor::Folder("docs".to_owned()),
    ];
    let recording = recording(
        actors,
        &[
            ("docs/data.json", [&[3], &[], &[], &[]]),
            ("shop/prices.yaml", [&[0, 1], &[], &[], &[]]),
            ("shop/rates.yaml", [&[2], &[], &[], &[]]),
            ("tests/api/data.json", [&[0], &[], &[], &[]]),
        ],
    );
    let touches = [
        ("docs/data.json", Touch::Edited),
        ("shop/prices.yaml", Touch::Edited),
        ("shop/rates.yaml", Touch::Edited),
        ("tests/api/data.json", Touch::Edited),
    ];
    let asked = Asked {
        graph: &graph,
        touched: &[],
        touches: &touches,
        held: &[],
    };

    let selection = selected(&asked, &recording);

    let prices = || touched("shop/prices.yaml");
    assert_eq!(
        reasons(&selection),
        [
            ("test_far.py", &recorded(2, prices())),
            ("tests/api/test_one.py", &recorded(1, prices())),
            ("tests/api/test_two.py", &recorded(1, prices())),
        ]
    );
    assert_eq!(selection.ran, ["shop/rates.yaml"]);
    assert_eq!(selection.unexplained, ["docs/data.json"]);
}

/// A recorded load is followed as an edge, after the graph's own: a test that loaded a module owes what the module reaches, and the run's loads say what the run touched.
///
/// Scenario: `test_b.py` imports `app/core.py`, and `app/plugin.py` imports it too; a recording in which `test_a.py`, `test_b.py` and the run as a whole loaded `app/plugin.py`; the change edits `app/core.py`.
///
/// Expected behavior:
/// - `test_b.py` is owed by the graph, by its one edge, whatever the recording says;
/// - `test_a.py` is owed by the recording, by two hops: its recorded load of `app/plugin.py`, then that file's edge;
/// - `app/core.py` is one that the run touched, through the module that it loaded.
#[test]
fn a_recorded_load_is_walked_as_an_edge_after_the_graph_s() {
    let paths = ["app/core.py", "app/plugin.py", "test_a.py", "test_b.py"];
    let edges = [
        ("app/plugin.py", "app/core.py"),
        ("test_b.py", "app/core.py"),
    ];
    let graph = frozen(&paths, &edges);
    let actors = vec![
        Actor::Test("test_a.py".to_owned()),
        Actor::Test("test_b.py".to_owned()),
        Actor::Run,
    ];
    let recording = recording(actors, &[("app/plugin.py", [&[], &[0, 1, 2], &[], &[]])]);
    let asked = Asked {
        graph: &graph,
        touched: &["app/core.py"],
        touches: &[("app/core.py", Touch::Edited)],
        held: &[],
    };

    let selection = selected(&asked, &recording);

    let reached = Reason::Reached {
        certainty: Certainty::Certain,
        hops: 1,
        start: touched("app/core.py"),
    };
    assert_eq!(
        reasons(&selection),
        [
            ("test_a.py", &recorded(2, touched("app/core.py"))),
            ("test_b.py", &reached),
        ]
    );
    let first = selection.tests[0]
        .chain
        .as_ref()
        .and_then(|chain| chain.steps.first().cloned());
    let hop = Step::Recorded {
        from: "test_a.py".to_owned(),
        to: "app/plugin.py".to_owned(),
    };
    assert_eq!(first, Some(hop));
    assert_eq!(selection.ran, ["app/core.py"]);
}

/// A load of a file of the graph by a test or a folder that no static edge explains is counted, and the count widens nothing.
///
/// Scenario: `test_b.py` and `tests/api/test_one.py` import `app/core.py`, which imports `app/extra.py`, and `test_c.py` may import `app/util.py`; a recording in which `test_c.py` loaded `app/util.py`, `test_a.py` and `test_b.py` loaded `app/plugin.py`, which no edge joins to either, as did the run as a whole; `test_b.py`, the folder `tests/api` and the file `app/plugin.py` loaded `app/extra.py`; the folder `docs`, beneath which no test stands, loaded `app/core.py`; `test_a.py` loaded itself and `data.json`, which the graph does not hold; the change edits `app/extra.py`.
///
/// Expected behavior:
/// - three loads are unmodelled: the two of `app/plugin.py` by a test, and that of `docs`; a load that a chain of edges explains, a possible one among them, a load by a file or by the run, and a path that the graph does not hold are not counted;
/// - the tests owed are those that the walk gives, the recorded loads among its edges: `test_b.py` and `tests/api/test_one.py` by the graph's chains, and `test_a.py` by its load of `app/plugin.py` and that file's of `app/extra.py`; the count owes none.
#[test]
fn a_load_that_no_static_edge_explains_is_counted_and_widens_nothing() {
    let paths = [
        "app/core.py",
        "app/extra.py",
        "app/plugin.py",
        "app/util.py",
        "test_a.py",
        "test_b.py",
        "test_c.py",
        "tests/api/test_one.py",
    ];
    let certain = Certainty::Certain;
    let edges = [
        ("app/core.py", "app/extra.py", certain),
        ("test_b.py", "app/core.py", certain),
        ("test_c.py", "app/util.py", Certainty::Possible),
        ("tests/api/test_one.py", "app/core.py", certain),
    ];
    let graph = built(&paths, &edges);
    let actors = vec![
        Actor::Test("test_a.py".to_owned()),
        Actor::Test("test_b.py".to_owned()),
        Actor::Folder("tests/api".to_owned()),
        Actor::File("app/plugin.py".to_owned()),
        Actor::Run,
        Actor::Folder("docs".to_owned()),
        Actor::Test("test_c.py".to_owned()),
    ];
    let recording = recording(
        actors,
        &[
            ("app/core.py", [&[], &[5], &[], &[]]),
            ("app/extra.py", [&[], &[1, 2, 3], &[], &[]]),
            ("app/plugin.py", [&[], &[0, 1, 4], &[], &[]]),
            ("app/util.py", [&[], &[6], &[], &[]]),
            ("data.json", [&[], &[0], &[], &[]]),
            ("test_a.py", [&[], &[0], &[], &[]]),
        ],
    );
    let asked = Asked {
        graph: &graph,
        touched: &["app/extra.py"],
        touches: &[("app/extra.py", Touch::Edited)],
        held: &[],
    };

    let selection = selected(&asked, &recording);

    let reached = Reason::Reached {
        certainty: Certainty::Certain,
        hops: 2,
        start: touched("app/extra.py"),
    };
    assert_eq!(selection.unmodelled, 3);
    assert_eq!(
        reasons(&selection),
        [
            ("test_a.py", &recorded(2, touched("app/extra.py"))),
            ("test_b.py", &reached),
            ("tests/api/test_one.py", &reached),
        ]
    );
}
