// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the graph, each against a statement of `docs/spec/graph.md`.

use super::{Certainty, Edge, Files, Graph, Malformed, Unit, chain, dependents, reach, unit_graph};

use Certainty::{Certain, Possible};

/// Returns the graph of `files`, the edges `edges` and `units`, which the
/// test knows to make one.
fn given(files: &[&str], edges: &[(&str, &str, Certainty)], units: &[(&str, &[&str])]) -> Graph {
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges
            .iter()
            .map(|&(from, to, certainty)| Edge::new(from, to, certainty))
            .collect(),
        units
            .iter()
            .map(|&(name, files)| Unit::new(name, files))
            .collect(),
    )
    .unwrap()
}

/// Returns the set of `files`.
fn set(files: &[&str]) -> Files {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// Files and units that make no graph are refused, the first fault named; files and units that make one are a graph.
///
/// Scenario: four graphs of the files `a.py` and `b.py` are given: one with an edge to `c.py`, one with a unit that holds `c.py`, one whose units `u` and `v` both hold `a.py`, and one with an edge from `a.py` to `b.py` and the unit `u` holding `a.py` twice.
///
/// Expected behavior:
/// - the edge to `c.py` makes no graph, and `c.py` is named;
/// - the unit `u` holding `c.py` makes no graph, and both are named;
/// - `a.py` in `u` and in `v` makes no graph, and `a.py` and `v` are named;
/// - the last is a graph, which holds the files, the edge and the unit as given.
#[test]
fn files_and_units_that_make_no_graph_are_refused_and_the_rest_are_a_graph() {
    let files = || vec!["a.py".to_owned(), "b.py".to_owned()];
    let edge = |to: &str| vec![Edge::new("a.py", to, Certain)];

    let to_nothing = Graph::new(files(), edge("c.py"), Vec::new());
    let unit_of_nothing = Graph::new(files(), Vec::new(), vec![Unit::new("u", &["c.py"])]);
    let shared = Graph::new(
        files(),
        Vec::new(),
        vec![Unit::new("u", &["a.py"]), Unit::new("v", &["a.py"])],
    );
    let made = Graph::new(
        files(),
        edge("b.py"),
        vec![Unit::new("u", &["a.py", "a.py"])],
    )
    .unwrap();

    assert_eq!(to_nothing, Err(Malformed::Edge("c.py".to_owned())));
    assert_eq!(
        unit_of_nothing,
        Err(Malformed::Unit("u".to_owned(), "c.py".to_owned()))
    );
    assert_eq!(
        shared,
        Err(Malformed::Shared("a.py".to_owned(), "v".to_owned()))
    );
    assert_eq!(
        (made.files(), made.edges(), made.units()),
        (
            &files()[..],
            &edge("b.py")[..],
            &[Unit::new("u", &["a.py", "a.py"])][..]
        )
    );
}

/// An edge given as certain and as possible is certain, the certain graph holds the certain edges and the possible graph every edge.
///
/// Scenario: a graph of `a.py`, `b.py` and `c.py` with a possible edge from `a.py` to `b.py`, the same edge given again as certain, and a possible edge from `b.py` to `c.py`, is read at each certainty.
///
/// Expected behavior:
/// - the certain graph holds the edge from `a.py` to `b.py` alone;
/// - the possible graph holds it and the edge from `b.py` to `c.py`.
#[test]
fn an_edge_given_as_certain_and_as_possible_is_certain_and_each_graph_holds_its_edges() {
    let graph = given(
        &["a.py", "b.py", "c.py"],
        &[
            ("a.py", "b.py", Possible),
            ("a.py", "b.py", Certain),
            ("b.py", "c.py", Possible),
        ],
        &[],
    );

    let certain = graph.view(Certain);
    let possible = graph.view(Possible);

    let pair = |from: &str, to: &str| (from.to_owned(), to.to_owned());
    assert_eq!(
        certain.into_iter().collect::<Vec<_>>(),
        [pair("a.py", "b.py")]
    );
    assert_eq!(
        possible.into_iter().collect::<Vec<_>>(),
        [pair("a.py", "b.py"), pair("b.py", "c.py")]
    );
}

/// Reach and dependents hold their own set and follow every route, a route that passes a file twice among them.
///
/// Scenario: on the edges `a` to `b`, `b` to `c`, `c` to `b` and `d` to `a`, in a graph that also holds `e`, the reach and the dependents of `{a}` and of `{e}` are asked.
///
/// Expected behavior:
/// - the reach of `{a}` is `a`, `b` and `c`;
/// - the dependents of `{a}` are `a` and `d`;
/// - the dependents of `{c}` are `a`, `b`, `c` and `d`, through the cycle of `b` and `c`;
/// - the reach and the dependents of `{e}`, which no edge touches, are `{e}`.
#[test]
fn reach_and_dependents_hold_their_own_set_and_follow_every_route() {
    let graph = given(
        &["a", "b", "c", "d", "e"],
        &[
            ("a", "b", Certain),
            ("b", "c", Certain),
            ("c", "b", Certain),
            ("d", "a", Certain),
        ],
        &[],
    );
    let edges = graph.view(Possible);

    let reach_a = reach(&set(&["a"]), &edges);
    let dependents_a = dependents(&set(&["a"]), &edges);
    let dependents_c = dependents(&set(&["c"]), &edges);

    assert_eq!(reach_a, set(&["a", "b", "c"]));
    assert_eq!(dependents_a, set(&["a", "d"]));
    assert_eq!(dependents_c, set(&["a", "b", "c", "d"]));
    assert_eq!(
        (
            reach(&set(&["e"]), &edges),
            dependents(&set(&["e"]), &edges)
        ),
        (set(&["e"]), set(&["e"]))
    );
}

/// The chain is the shortest route from a file of the first set to a file of the second, and of the shortest the first by its paths.
///
/// Scenario: on the edges `s` to `x`, `s` to `b`, `x` to `t`, `b` to `t`, `s` to `t2` and `t2` to `u` to `t`, chains are asked from `{s}` to `{t}`, from `{s, t}` to `{t}`, from `{x, b}` to `{t}`, and from `{t}` to `{s}`.
///
/// Expected behavior:
/// - from `{s}` to `{t}` the chain is `s`, `b`, `t`: two routes of two edges tie, and `b` comes before `x`; the route through `t2` is longer;
/// - from `{s, t}` to `{t}` it is `t` alone, a route of no edge;
/// - from `{x, b}` to `{t}` it is `b`, `t`, which starts at the first of the two equally near files;
/// - from `{t}` to `{s}` there is none.
#[test]
fn the_chain_is_the_shortest_route_and_of_the_shortest_the_first_by_its_paths() {
    let edges = [
        ("s", "x"),
        ("s", "b"),
        ("x", "t"),
        ("b", "t"),
        ("s", "t2"),
        ("t2", "u"),
        ("u", "t"),
    ];
    let graph = given(
        &["b", "s", "t", "t2", "u", "x"],
        &edges.map(|(from, to)| (from, to, Certain)),
        &[],
    );
    let edges = graph.view(Certain);
    let route = |files: &[&str]| {
        Some(
            files
                .iter()
                .map(|&file| file.to_owned())
                .collect::<Vec<_>>(),
        )
    };

    let from_s = chain(&set(&["s"]), &set(&["t"]), &edges);
    let from_t = chain(&set(&["s", "t"]), &set(&["t"]), &edges);
    let from_two = chain(&set(&["x", "b"]), &set(&["t"]), &edges);
    let back = chain(&set(&["t"]), &set(&["s"]), &edges);

    assert_eq!(from_s, route(&["s", "b", "t"]));
    assert_eq!(from_t, route(&["t"]));
    assert_eq!(from_two, route(&["b", "t"]));
    assert_eq!(back, None);
}

/// The unit graph joins each file to its own unit's files, stands each unit for its files, and keeps each edge's certainty.
///
/// Scenario: the unit `u` holds `a` and `b`, the unit `v` holds `c`, and `d` is in none; the edges are a certain one from `b` to `c` and a possible one from `c` to `d`. The unit graph is read at each certainty.
///
/// Expected behavior:
/// - it holds the same files and units;
/// - its certain graph joins `a` and `b` each to both, and `a` and `b` each to `c`, and holds nothing else;
/// - its possible graph adds `c` to `d`, and holds nothing else;
/// - what `d`'s dependents are on the graph they are on the unit graph too, and more: `a`, `b`, `c` and `d`, where the graph gives `b`, `c` and `d`.
#[test]
fn the_unit_graph_joins_a_unit_s_files_and_stands_each_unit_for_its_files() {
    let graph = given(
        &["a", "b", "c", "d"],
        &[("b", "c", Certain), ("c", "d", Possible)],
        &[("u", &["a", "b"]), ("v", &["c"])],
    );

    let units = unit_graph(&graph);

    let pairs = |pairs: &[(&str, &str)]| {
        pairs
            .iter()
            .map(|&(from, to)| (from.to_owned(), to.to_owned()))
            .collect::<super::Edges>()
    };
    let certain = [
        ("a", "a"),
        ("a", "b"),
        ("a", "c"),
        ("b", "a"),
        ("b", "b"),
        ("b", "c"),
        ("c", "c"),
    ];
    assert_eq!(
        (units.files(), units.units()),
        (graph.files(), graph.units())
    );
    assert_eq!(units.view(Certain), pairs(&certain));
    assert_eq!(
        units.view(Possible),
        pairs(&[&certain[..], &[("c", "d")]].concat())
    );
    assert_eq!(
        (
            dependents(&set(&["d"]), &graph.view(Possible)),
            dependents(&set(&["d"]), &units.view(Possible))
        ),
        (set(&["b", "c", "d"]), set(&["a", "b", "c", "d"]))
    );
}

/// Two units of one name make no graph, so that a unit's name names one set of files.
///
/// Scenario: a graph of `a` and `b` is given two units named `u`, one holding `a` and one `b`; then two units named `u` that both hold `a`.
///
/// Expected behavior:
/// - each is refused, with the name `u`.
#[test]
fn two_units_of_one_name_make_no_graph() {
    let files = || vec!["a".to_owned(), "b".to_owned()];

    let apart = Graph::new(
        files(),
        Vec::new(),
        vec![Unit::new("u", &["a"]), Unit::new("u", &["b"])],
    );
    let sharing = Graph::new(
        files(),
        Vec::new(),
        vec![Unit::new("u", &["a"]), Unit::new("u", &["a"])],
    );

    assert_eq!(
        [apart, sharing],
        [
            Err(Malformed::Named("u".to_owned())),
            Err(Malformed::Named("u".to_owned()))
        ]
    );
}
