// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the selector, each against a statement of `docs/spec/selector.md`.

use crate::graph::{Certainty, Edge, Files, Graph, Unit};

use super::{Binding, Reading, Selector, Unbound, evaluate};

/// Returns the graph of the files `a` to `e`: certain edges from `a` to `b`
/// and from `b` to `c`, a possible edge from `d` to `a`, and the unit `u`
/// holding `a` and `b`.
fn graph() -> Graph {
    let files = ["a", "b", "c", "d", "e"].map(str::to_owned).to_vec();
    let edges = vec![
        Edge::new("a", "b", Certainty::Certain),
        Edge::new("b", "c", Certainty::Certain),
        Edge::new("d", "a", Certainty::Possible),
    ];
    Graph::new(files, edges, vec![Unit::new("u", &["a", "b"])]).unwrap()
}

/// Returns the set of `files`.
fn set(files: &[&str]) -> Files {
    files.iter().map(|&file| file.to_owned()).collect()
}

/// Returns the set that `selector` names on `graph`, every position read on
/// its possible graph, with no member in hand.
fn named(graph: &Graph, selector: &Selector) -> Result<Files, Unbound> {
    let edges = graph.view(Certainty::Possible);
    evaluate(
        selector,
        graph,
        Reading {
            positive: &edges,
            negative: &edges,
        },
        None,
    )
}

/// A path names its file and a unit its files, and each names none that the graph lacks.
///
/// Scenario: on the graph of `graph`, the paths `a`, `c` and `z`, the unit `u` and the unit `w` are asked.
///
/// Expected behavior:
/// - the paths name `a` and `c`, and `z`, which the graph lacks, nothing;
/// - the unit `u` names `a` and `b`;
/// - the unit `w`, which the graph lacks, names no file.
#[test]
fn a_path_names_its_file_and_a_unit_its_files_and_each_names_none_that_the_graph_lacks() {
    let graph = graph();

    let paths = named(&graph, &Selector::paths(&["a", "c", "z"]));
    let unit = named(&graph, &Selector::unit("u"));
    let no_unit = named(&graph, &Selector::unit("w"));

    assert_eq!(paths, Ok(set(&["a", "c"])));
    assert_eq!(unit, Ok(set(&["a", "b"])));
    assert_eq!(no_unit, Ok(Files::new()));
}

/// The union, the intersection and the difference of two sets hold the files that the page gives each.
///
/// Scenario: on the graph of `graph`, the unit `u` (`a`, `b`) and the paths `b` and `c` are combined by each operator.
///
/// Expected behavior:
/// - the union is `a`, `b` and `c`;
/// - the intersection is `b`;
/// - the difference of the unit and the paths is `a`.
#[test]
fn the_union_the_intersection_and_the_difference_hold_the_files_that_the_page_gives() {
    let graph = graph();
    let (unit, paths) = (Selector::unit("u"), Selector::paths(&["b", "c"]));

    let union = named(&graph, &Selector::union(unit.clone(), paths.clone()));
    let intersection = named(&graph, &Selector::intersection(unit.clone(), paths.clone()));
    let difference = named(&graph, &Selector::difference(unit, paths));

    assert_eq!(union, Ok(set(&["a", "b", "c"])));
    assert_eq!(intersection, Ok(set(&["b"])));
    assert_eq!(difference, Ok(set(&["a"])));
}

/// Reach and dependents name the reach and the dependents of the graph page, on the edges that the reading gives a positive position.
///
/// Scenario: on the graph of `graph`, reach and dependents of the path `a` are asked on its possible graph, and dependents of `a` again with the certain graph at positive positions.
///
/// Expected behavior:
/// - the reach of `a` is `a`, `b` and `c`;
/// - its dependents are `a` and `d`, through the possible edge;
/// - with the certain graph at positive positions its dependents are `a` alone.
#[test]
fn reach_and_dependents_name_what_the_graph_page_gives_on_the_reading_s_positive_edges() {
    let graph = graph();
    let (certain, possible) = (
        graph.view(Certainty::Certain),
        graph.view(Certainty::Possible),
    );

    let reached = named(&graph, &Selector::reach(Selector::paths(&["a"])));
    let depending = named(&graph, &Selector::dependents(Selector::paths(&["a"])));
    let on_certain = evaluate(
        &Selector::dependents(Selector::paths(&["a"])),
        &graph,
        Reading {
            positive: &certain,
            negative: &possible,
        },
        None,
    );

    assert_eq!(reached, Ok(set(&["a", "b", "c"])));
    assert_eq!(depending, Ok(set(&["a", "d"])));
    assert_eq!(on_certain, Ok(set(&["a"])));
}

/// The second part of a difference is read on the flipped reading, its member in hand flipped with it.
///
/// Scenario: on the graph of `graph`, the paths `a` and `d` less the dependents of `a` are asked with the possible graph at positive positions and the certain one at negative positions; then `self` less `siblings(self)`, with a member in hand whose files and siblings differ on the two readings.
///
/// Expected behavior:
/// - the difference keeps `d`: its second part reads the certain graph, on which `d` is no dependent of `a`;
/// - `self` names the member's files on the reading, `a` and `b`, and `siblings(self)`, in the second part, the siblings on the flipped reading, `b`: the difference is `a`.
#[test]
fn the_second_part_of_a_difference_is_read_on_the_flipped_reading() {
    let graph = graph();
    let (certain, possible) = (
        graph.view(Certainty::Certain),
        graph.view(Certainty::Possible),
    );
    let strict = Reading {
        positive: &possible,
        negative: &certain,
    };
    let (member, siblings, member_flipped, siblings_flipped) =
        (set(&["a", "b"]), set(&["c"]), set(&["a"]), set(&["b"]));
    let binding = Binding {
        member: &member,
        siblings: &siblings,
        member_flipped: &member_flipped,
        siblings_flipped: &siblings_flipped,
    };

    let less_dependents = evaluate(
        &Selector::difference(
            Selector::paths(&["a", "d"]),
            Selector::dependents(Selector::paths(&["a"])),
        ),
        &graph,
        strict,
        None,
    );
    let less_siblings = evaluate(
        &Selector::difference(Selector::Member, Selector::Siblings),
        &graph,
        strict,
        Some(binding),
    );

    assert_eq!(less_dependents, Ok(set(&["d"])));
    assert_eq!(less_siblings, Ok(set(&["a"])));
}

/// `self` and `siblings(self)` name the member in hand's files and the others', and name nothing where no member is in hand.
///
/// Scenario: on the graph of `graph`, `self` and `siblings(self)` are asked with the member in hand holding `a` and its siblings `c`, and then with no member in hand, alone and inside a union.
///
/// Expected behavior:
/// - `self` names `a`, and `siblings(self)` names `c`;
/// - with no member in hand, `self`, `siblings(self)` and a union that holds `self` are each unbound.
#[test]
fn self_and_siblings_name_the_member_in_hand_and_the_others_and_nothing_with_none_in_hand() {
    let graph = graph();
    let edges = graph.view(Certainty::Possible);
    let reading = Reading {
        positive: &edges,
        negative: &edges,
    };
    let (member, siblings) = (set(&["a"]), set(&["c"]));
    let binding = Binding {
        member: &member,
        siblings: &siblings,
        member_flipped: &member,
        siblings_flipped: &siblings,
    };

    let named_self = evaluate(&Selector::Member, &graph, reading, Some(binding));
    let named_siblings = evaluate(&Selector::Siblings, &graph, reading, Some(binding));
    let unbound = [
        Selector::Member,
        Selector::Siblings,
        Selector::union(Selector::paths(&["a"]), Selector::Member),
    ]
    .map(|selector| named(&graph, &selector));

    assert_eq!(
        (named_self, named_siblings),
        (Ok(set(&["a"])), Ok(set(&["c"])))
    );
    assert_eq!(unbound, [Err(Unbound), Err(Unbound), Err(Unbound)]);
}
