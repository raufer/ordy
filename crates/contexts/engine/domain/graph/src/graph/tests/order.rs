// SPDX-License-Identifier: MIT OR Apache-2.0
//! No answer depends on the order in which a graph's edges are read: the law that lets the edge rows, and not their targets, order the edges at a file.

use std::fmt::Write;
use std::num::NonZeroU32;

use fastrand::Rng;

use crate::graph::edges::shuffled;
use crate::{Builder, Certainty, Followed, Graph, Head, Kind, Loads, Point};

/// The labels that drawn edges are given.
const LABELS: [&str; 3] = ["import statement", "parent package", "star import"];

/// Returns a graph drawn from `rng`, frozen: up to 12 files of both kinds,
/// and up to 6 edges from each of every certainty, hop word and label,
/// each on one of the lines 1 to 3 or on none; so that a file's edge rows of
/// one mechanism and one hop word often go to several target sets, and one target set is
/// often several files' edge rows'.
fn drawn(rng: &mut Rng) -> crate::Snapshot {
    let files = rng.usize(1..=12);
    let path = |file: usize| format!("f{file:02}.py");
    let mut builder = Builder::default();
    for file in 0..files {
        let kind = if rng.u8(0..4) == 0 {
            Kind::Test
        } else {
            Kind::Source
        };
        builder.file(&path(file), kind);
    }
    let certainties = [Certainty::Certain, Certainty::Possible];
    let loads = [Loads::AtImport, Loads::Later, Loads::ForTypes];
    for from in 0..files {
        for _ in 0..rng.usize(0..=6) {
            builder.edge(
                &path(from),
                &path(rng.usize(0..files)),
                certainties[rng.usize(0..2)],
                loads[rng.usize(0..3)],
                LABELS[rng.usize(0..3)],
                NonZeroU32::new(rng.u32(0..4)),
            );
        }
    }
    builder.freeze().unwrap()
}

/// Returns every answer of `graph` that is made of its edges, written out:
/// for each reading, at each certainty, up to each point, of every
/// mechanism or of the first label alone, among every file or the source
/// files alone, the components with their files' paths; and for each file
/// the edges that go from it and to it, each with the line that it keeps,
/// as target sets, in their own order.
fn answers(graph: &Graph<'_, Head>) -> String {
    let mut written = String::new();
    for certainty in [Certainty::Certain, Certainty::Possible] {
        for point in [Point::AtImport, Point::Loaded, Point::Mentioned] {
            for followed in [
                Followed::up_to(point),
                Followed::naming(point, &LABELS[..1]),
            ] {
                let view = graph.view(certainty, &followed);
                for view in [view.clone(), view.sources()] {
                    let components: Vec<Vec<&str>> = view
                        .components()
                        .iter()
                        .map(|files| files.iter().filter_map(|file| graph.path(*file)).collect())
                        .collect();
                    let _ = writeln!(written, "{components:?}");
                }
            }
        }
    }
    for file in graph.files() {
        let mut from: Vec<_> = graph
            .edges_from(file)
            .map(|edge| (edge, graph.line(edge)))
            .collect();
        let mut to: Vec<_> = graph
            .edges_to(file)
            .map(|edge| (edge, graph.line(edge)))
            .collect();
        from.sort_unstable_by_key(|(edge, _)| (edge.to, edge.mechanism, edge.loads));
        to.sort_unstable_by_key(|(edge, _)| (edge.from, edge.mechanism, edge.loads));
        let _ = writeln!(written, "{from:?}\n{to:?}");
    }
    written
}

/// Returns the edges at each file of `graph` in the order in which they
/// are read: from each file, then to each.
fn read(graph: &Graph<'_, Head>) -> Vec<String> {
    let files = || graph.files();
    let from = files().map(|file| format!("{:?}", graph.edges_from(file).collect::<Vec<_>>()));
    let to = files().map(|file| format!("{:?}", graph.edges_to(file).collect::<Vec<_>>()));
    from.chain(to).collect()
}

/// No answer of a graph depends on the order in which its edges are read.
///
/// Scenario: 300 graphs are drawn from the seeds 0 to 299, of up to 12 files and up to 6 edges from each, of every certainty, hop word and label, on drawn lines; and each is read as it is and then 5 times with the edges at each file read in an order drawn from the seeds 0 to 4: each next edge of an edge row, each next edge row, and each next target set that holds a file, taken from the front or the back of what is left.
///
/// Expected behavior:
/// - each shuffled reading gives every answer as the reading in order does, byte for byte: the components of every view, at both certainties, up to the three points, of every mechanism and of one, among every file and the source files, and each file's edges from it and to it, with their lines, as target sets;
/// - the edges at a file, as they are read, come in another order on some shuffled reading of some graph, so that the shuffle is seen to reach them;
/// - each edge at a file is read as many times as its list's length says, shuffled or not.
#[test]
fn no_answer_of_a_graph_depends_on_the_order_in_which_its_edges_are_read() {
    let mut reordered = 0;
    for seed in 0..300 {
        let mut rng = Rng::with_seed(seed);
        let snapshot = drawn(&mut rng);
        let graph: Graph<'_, Head> = Graph::of(&snapshot);
        let in_order = answers(&graph);
        let as_read = read(&graph);

        for draws in 0..5 {
            let (shuffled_answers, shuffled_read, lengths) = shuffled(draws, || {
                let lengths: Vec<bool> = graph
                    .files()
                    .map(|file| {
                        let edges = graph.edges_from(file);
                        let length = edges.len();
                        length == edges.count()
                    })
                    .collect();
                (answers(&graph), read(&graph), lengths)
            });
            assert_eq!(shuffled_answers, in_order, "seed {seed}, draws {draws}");
            assert!(
                lengths.iter().all(|same| *same),
                "seed {seed}, draws {draws}"
            );
            reordered += usize::from(shuffled_read != as_read);
        }
    }

    assert!(reordered > 0);
}
