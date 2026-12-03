// SPDX-License-Identifier: MIT OR Apache-2.0
//! The times of a question asked of a frozen graph: measures run by hand, which judge nothing.
//!
//! They are ignored, so that a plain run never starts them. Run them on a
//! release build:
//!
//! ```text
//! ORDY_MEASURE_SNAPSHOT=<snapshot> \
//!   cargo nextest run --cargo-profile release -p ordy-graph --run-ignored only --no-capture -E 'test(/asking::/)'
//! ```
//!
//! The first reads the snapshot at `ORDY_MEASURE_SNAPSHOT`, opens it, and
//! asks the witness between 2,000 pairs of its files, each drawn from a
//! fixed seed, every edge followed and nothing avoided; each pair is asked
//! three times and its least time kept, and one line prints the middle, the
//! 99th hundredth and the largest of those times, and how many pairs had a
//! certain witness, a possible one, and none. The second freezes a chain of
//! 131,072 files, each importing the next, and asks the witness from the
//! first to the last, and the reach of the first, and prints their times.
//! Each asserts only what makes its times mean something; the times are for
//! a person to read.

use std::io::Write as _;
use std::time::{Duration, Instant};

use ordy_graph::{
    Builder, Certainty, Direction, FileId, Followed, Graph, Head, Kind, Loads, Point, Set, Snapshot,
};

/// How many pairs of files the first measure asks of.
const PAIRS: usize = 2000;

/// How many files the chain of the second measure holds.
const DEEP: usize = 131_072;

/// Returns the least of three times of `asked`, and what it gave the
/// last time.
#[expect(
    clippy::disallowed_methods,
    reason = "the times measured are read from the clock, and the line that they make is the measure's output"
)]
fn least_of_three<T>(mut asked: impl FnMut() -> T) -> (Duration, Option<T>) {
    let mut least = Duration::MAX;
    let mut given = None;
    for _ in 0..3 {
        let started = Instant::now();
        given = Some(asked());
        least = least.min(started.elapsed());
    }
    (least, given)
}

/// Returns the time at `share` of the sorted `times`, the largest for `1`.
fn at(times: &[Duration], share: f64) -> Duration {
    let last = times.len().saturating_sub(1);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_precision_loss,
        reason = "a place among at most a few thousand times, read from a share between 0 and 1"
    )]
    let place = (last as f64 * share) as usize;
    times.get(place).copied().unwrap_or_default()
}

/// Prints `line` as the measure's output.
///
/// # Errors
///
/// Where standard output cannot be written.
#[expect(
    clippy::disallowed_methods,
    reason = "the one line of times that a measure makes is its output, read by the person who runs it"
)]
fn printed(line: &str) -> std::io::Result<()> {
    writeln!(std::io::stdout().lock(), "{line}")
}

/// The witness between pairs of files of a snapshot read from a file is asked, and the spread of its times is printed.
///
/// Scenario: run by hand, as the module says, on the snapshot at `ORDY_MEASURE_SNAPSHOT`; 2,000 pairs of its files are drawn from a fixed seed, and each witness is asked three times.
///
/// Expected behavior:
/// - the snapshot opens and holds a file;
/// - every pair is asked, and one line of the times and of the witnesses found is printed; nothing is judged of the times.
#[test]
#[ignore = "a measure run by hand on the snapshot that its variable names, on a release build"]
fn the_witness_between_pairs_of_files_of_a_snapshot_is_timed() {
    let path = std::env::var("ORDY_MEASURE_SNAPSHOT").expect("the snapshot's path is given");
    let bytes = std::fs::read(&path).expect("the snapshot is read");
    let snapshot = Snapshot::open(bytes).expect("the snapshot opens");
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let files: Vec<FileId<Head>> = graph.files().collect();
    let every = Followed::up_to(Point::Mentioned);
    let none = Set::of_files([], []);
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut drawn = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        let place = usize::try_from(seed % u64::try_from(files.len()).unwrap_or(1)).unwrap_or(0);
        files.get(place).copied()
    };

    let mut times = Vec::with_capacity(PAIRS);
    let mut found = [0_usize; 3];
    for _ in 0..PAIRS {
        let (Some(from), Some(to)) = (drawn(), drawn()) else {
            continue;
        };
        let (from, to) = (Set::of_files([from], []), Set::of_files([to], []));
        let (time, given) = least_of_three(|| graph.witness(&from, &to, &every, &none));
        times.push(time);
        let sort = match given.flatten().map(|chain| chain.certainty()) {
            Some(Certainty::Certain) => 0,
            Some(Certainty::Possible) => 1,
            None => 2,
        };
        found[sort] += 1;
    }
    times.sort_unstable();

    assert_ne!(files.len(), 0);
    assert_eq!(times.len(), PAIRS);
    printed(&format!(
        "{} files, {} edges: why between {PAIRS} pairs: middle {:?}, 99th hundredth {:?}, largest {:?}; certain {}, possible {}, none {}",
        files.len(),
        graph.edge_count(),
        at(&times, 0.5),
        at(&times, 0.99),
        at(&times, 1.0),
        found[0],
        found[1],
        found[2],
    ))
    .unwrap();
}

/// The witness along a chain of 131,072 files, and the reach of its first, are asked, and their times are printed.
///
/// Scenario: run by hand, as the module says; a chain of 131,072 files is frozen, each importing the next surely at import; the witness from the first file to the last, and the reach of the first, are each asked three times.
///
/// Expected behavior:
/// - the witness has a hop for each file but the last, and the reach holds every file;
/// - one line of the two least times is printed; nothing is judged of the times.
#[test]
#[ignore = "a measure run by hand, on a release build"]
fn the_witness_along_a_deep_chain_is_timed() {
    let name = |at: usize| format!("m{at:06}.py");
    let mut builder = Builder::default();
    for at in 0..DEEP {
        builder.file(&name(at), Kind::Source);
    }
    for at in 1..DEEP {
        builder.edge(
            &name(at - 1),
            &name(at),
            Certainty::Certain,
            Loads::AtImport,
            "import statement",
            None,
        );
    }
    let snapshot = builder.freeze().expect("the chain freezes");
    let graph: Graph<'_, Head> = Graph::of(&snapshot);
    let every = Followed::up_to(Point::Mentioned);
    let none = Set::of_files([], []);
    let first = Set::of_files(graph.file(&name(0)), []);
    let last = Set::of_files(graph.file(&name(DEEP - 1)), []);

    let (witnessed, chain) = least_of_three(|| graph.witness(&first, &last, &every, &none));
    let (reaching, reach) =
        least_of_three(|| graph.reached(&first, &every, &none, Direction::Reach));

    assert_eq!(
        chain.flatten().map(|chain| chain.hops.len()),
        Some(DEEP - 1)
    );
    assert_eq!(reach.map(|reach| reach.files.len()), Some(DEEP));
    printed(&format!(
        "a chain of {DEEP} files: why from the first to the last {witnessed:?}, reach of the first {reaching:?}"
    ))
    .unwrap();
}
