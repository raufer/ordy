// SPDX-License-Identifier: MIT OR Apache-2.0
//! Edges given in groups, one file's edges of one manner and line into many files at once, held to the same edges given one by one.

use std::num::NonZeroU32;

use fastrand::Rng;

use crate::{Builder, Certainty, Graph, Head, Kind, Loads};

/// One edge as it is drawn: its two files, its certainty, its hop word, its mechanism and its line.
type Drawn = (
    usize,
    usize,
    Certainty,
    Loads,
    &'static str,
    Option<NonZeroU32>,
);

/// Returns the edges drawn from `rng` between `files` files: each file's edges into a few others, some given twice, with another certainty, hop word, mechanism or line.
fn drawn(rng: &mut Rng, files: usize) -> Vec<Drawn> {
    let certainties = [Certainty::Certain, Certainty::Possible];
    let loads = [Loads::AtImport, Loads::Later, Loads::ForTypes];
    let mechanisms = ["import statement", "parent package"];
    let mut edges = Vec::new();
    for _ in 0..rng.usize(0..=files * 4) {
        edges.push((
            rng.usize(0..files),
            rng.usize(0..files),
            certainties[rng.usize(0..2)],
            loads[rng.usize(0..3)],
            mechanisms[rng.usize(0..2)],
            NonZeroU32::new(rng.u32(0..4)),
        ));
    }
    edges
}

/// Returns a builder given `files` files, each a source file.
fn given(files: usize) -> Builder {
    let mut builder = Builder::default();
    for file in 0..files {
        builder.file(&path(file), Kind::Source);
    }
    builder
}

/// Returns the path of the file `file`.
fn path(file: usize) -> String {
    format!("f{file}.py")
}

/// Returns the bytes that `builder` freezes to; none where it does not freeze.
fn bytes(builder: Builder) -> Vec<u8> {
    builder
        .freeze()
        .map_or_else(|_| Vec::new(), |snapshot| snapshot.as_bytes().to_vec())
}

/// Returns the snapshot of `files` files and `edges`, given one by one in the order drawn.
fn one_by_one(files: usize, edges: &[Drawn]) -> Vec<u8> {
    let mut builder = given(files);
    for (from, to, certainty, loads, mechanism, line) in edges {
        builder.edge(
            &path(*from),
            &path(*to),
            *certainty,
            *loads,
            mechanism,
            *line,
        );
    }
    bytes(builder)
}

/// Returns the snapshot of `files` files and `edges`, given in groups of one file, manner and line, the groups in reverse order and each group's files shuffled.
fn grouped(rng: &mut Rng, files: usize, edges: &[Drawn]) -> Vec<u8> {
    let mut builder = given(files);
    let mut groups: Vec<(Drawn, Vec<String>)> = Vec::new();
    for edge in edges {
        let key = (edge.0, 0, edge.2, edge.3, edge.4, edge.5);
        match groups.iter_mut().find(|(other, _)| *other == key) {
            Some((_, to)) => to.push(path(edge.1)),
            None => groups.push((key, vec![path(edge.1)])),
        }
    }
    for ((from, _, certainty, loads, mechanism, line), mut to) in groups.into_iter().rev() {
        rng.shuffle(&mut to);
        let to: Vec<&str> = to.iter().map(String::as_str).collect();
        builder.edges(&path(from), &to, certainty, loads, mechanism, line);
    }
    bytes(builder)
}

/// A graph given its edges in groups freezes to the bytes of the same edges given one by one.
///
/// Scenario: 300 times, from the seeds 0 to 299, two to eight files and up to four edges for each file are drawn, each between two drawn files, of a drawn certainty, hop word, mechanism and line or none, so that one edge is often given twice, with another certainty or line, and a file is often given an edge to itself. The edges are given to one builder one by one, and to another in groups of one file, certainty, hop word, mechanism and line, in the reverse order, each group's files shuffled.
///
/// Expected behavior:
/// - both builders freeze, and to the same bytes, each time.
#[test]
fn a_graph_given_its_edges_in_groups_freezes_to_the_bytes_of_them_given_one_by_one() {
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let files = rng.usize(2..=8);
        let edges = drawn(&mut rng, files);

        let one_by_one = one_by_one(files, &edges);
        let grouped = grouped(&mut rng, files, &edges);

        assert!(!one_by_one.is_empty(), "seed {seed}");
        assert_eq!(one_by_one, grouped, "seed {seed}");
    }
}

/// A group of edges into no file gives nothing: no edge, no path and no label.
///
/// Scenario: a builder is given one file and, from another path, a group of edges into no file, by a mechanism that no other edge has; another builder is given the one file alone.
///
/// Expected behavior:
/// - both freeze, and to the same bytes: one file, no edge and no label.
#[test]
fn a_group_of_edges_into_no_file_gives_nothing() {
    let mut given = Builder::default();
    given.file("app.py", Kind::Source);
    given.edges(
        "other.py",
        &[],
        Certainty::Certain,
        Loads::AtImport,
        "lonely",
        None,
    );
    let mut alone = Builder::default();
    alone.file("app.py", Kind::Source);

    let given = given.freeze().expect("it freezes");
    let alone = alone.freeze().expect("it freezes");

    assert_eq!(given.as_bytes(), alone.as_bytes());
    let graph: Graph<'_, Head> = Graph::of(&given);
    assert_eq!(graph.files().count(), 1);
    assert_eq!(graph.mechanisms().count(), 0);
}

/// A group's files given in another order, or with a file twice, are kept as one target set.
///
/// Scenario: a builder of three files is given, from the first, a group of edges into the third, the second and the third again; and, from the second, a group into the second and the third, by another mechanism and on another line.
///
/// Expected behavior:
/// - the builder keeps two groups and one set of files.
#[test]
fn a_group_s_files_given_in_another_order_or_twice_are_kept_as_one_target_set() {
    let mut builder = given(3);

    builder.edges(
        &path(0),
        &[&path(2), &path(1), &path(2)],
        Certainty::Certain,
        Loads::AtImport,
        "import statement",
        None,
    );
    builder.edges(
        &path(1),
        &[&path(1), &path(2)],
        Certainty::Possible,
        Loads::Later,
        "parent package",
        NonZeroU32::new(3),
    );

    assert_eq!((builder.groups(), builder.sets()), (2, 1));
}
