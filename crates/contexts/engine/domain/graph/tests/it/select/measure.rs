// SPDX-License-Identifier: MIT OR Apache-2.0
//! The times of a selector asked of a snapshot read from a file: a measure run by hand, which judges nothing.
//!
//! It is ignored, so that a plain run never starts it. Run it on a release
//! build, with the snapshot's path in `ORDY_MEASURE_SNAPSHOT` and the
//! selector in `ORDY_MEASURE_SELECTOR`:
//!
//! ```text
//! ORDY_MEASURE_SNAPSHOT=<snapshot> ORDY_MEASURE_SELECTOR='<selector>' \
//!   cargo nextest run --cargo-profile release -p ordy-graph --run-ignored only --no-capture -E 'test(measure)'
//! ```
//!
//! It reads the snapshot's bytes, opens them, and reads the selector from
//! the codebase's top; then it asks the selector 101 times, each with the
//! possible graph at a positive place and the certain one at a negative
//! place, every edge followed, and prints one line: the graph's files, edges
//! and bytes, the time that opening took, the least and the middle time of
//! reading and asking the selector, and the files and the external packages
//! of its set. It asserts only that the snapshot opens and the selector is
//! read and names a set; the times are for a person to read.

use std::io::Write as _;
use std::time::{Duration, Instant};

use ordy_graph::{Certainty, Followed, Graph, Head, Point, Selector, Signs, Snapshot};

/// How many times the selector is read and asked.
const TIMES: usize = 101;

/// A selector asked of a snapshot read from a file is read and names a set, and the times of opening the snapshot and of asking are printed.
///
/// Scenario: run by hand, as the module says, on the snapshot at `ORDY_MEASURE_SNAPSHOT` and the selector `ORDY_MEASURE_SELECTOR`; the selector is read and asked 101 times.
///
/// Expected behavior:
/// - the snapshot opens, and the selector is read and names a set each time;
/// - one line of the times and the set's sizes is printed, and nothing is judged of the times.
#[test]
#[ignore = "a measure run by hand on a snapshot and a selector that its two variables name, on a release build"]
#[expect(
    clippy::disallowed_methods,
    reason = "the times measured are read from the clock, and the one line that they make is this measure's output"
)]
fn a_selector_asked_of_a_snapshot_names_a_set_and_its_times_are_printed() {
    let path = std::env::var("ORDY_MEASURE_SNAPSHOT").expect("the snapshot's path is given");
    let text = std::env::var("ORDY_MEASURE_SELECTOR").expect("the selector is given");
    let bytes = std::fs::read(&path).expect("the snapshot is read");
    let length = bytes.len();
    let started = Instant::now();
    let snapshot = Snapshot::open(bytes).expect("the snapshot opens");
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let opening = started.elapsed();
    let every = Followed::up_to(Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &every,
    };

    let mut times: Vec<Duration> = Vec::with_capacity(TIMES);
    let mut named = Vec::with_capacity(TIMES);
    for _ in 0..TIMES {
        let started = Instant::now();
        let set = Selector::read(&text, "")
            .expect("the selector is read")
            .set(&graph, signs, None)
            .expect("the selector names a set with no member in hand");
        times.push(started.elapsed());
        named.push(set);
    }
    times.sort_unstable();

    let set = named.last().expect("the selector was asked");
    assert_eq!(named.len(), TIMES);
    let line = format!(
        "graph: {} files, {} edges, {} bytes; opened in {opening:?}; read and asked in {:?} at least, {:?} in the middle of {TIMES}; set: {} files, {} external packages",
        graph.files().len(),
        graph.edge_count(),
        length,
        times.first().copied().unwrap_or_default(),
        times.get(TIMES / 2).copied().unwrap_or_default(),
        set.files(&graph).count(),
        set.externals().count(),
    );
    writeln!(std::io::stdout().lock(), "{line}").expect("the line is printed");
}
