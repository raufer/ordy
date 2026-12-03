// SPDX-License-Identifier: MIT OR Apache-2.0
//! Asks a selector of a snapshot read from a file, and prints the times: `cargo run --release -p ordy-graph --example ask -- <snapshot> <selector>`.
//!
//! It reads the snapshot's bytes, opens them, and reads the selector from
//! the codebase's top; then it asks the selector 101 times, each time with
//! the possible graph at a positive place and the certain one at a negative
//! place, every edge followed. It prints on standard output one line: the
//! graph's files, edges and bytes, the time that opening took, the least
//! and the middle time of reading and asking the selector, and the files and
//! the external packages of its set. A command line that it does not take, a
//! snapshot that it cannot read or open, or a selector that is refused or
//! names `self`, is one line on standard error and exit 2. Run it under
//! `/usr/bin/time -l` for the process's processor time and peak memory.

use std::io::Write as _;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use ordy_graph::{Certainty, Followed, Graph, Head, Point, Selector, Signs};

/// How many times the selector is read and asked.
const TIMES: usize = 101;

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's one line is read by a person, and its failure is one line on standard error"
)]
fn main() -> ExitCode {
    match run() {
        Ok(line) => match writeln!(std::io::stdout().lock(), "{line}") {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(2),
        },
        Err(failed) => match writeln!(std::io::stderr().lock(), "error: {failed}") {
            Ok(()) | Err(_) => ExitCode::from(2),
        },
    }
}

/// Reads the snapshot and the selector that the command line names, asks
/// it, and returns the line to print.
#[expect(
    clippy::disallowed_methods,
    reason = "the times measured are what this command prints, read from the clock"
)]
fn run() -> Result<String, Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [path, text] = args.as_slice() else {
        return Err("give the path of a snapshot and a selector".into());
    };
    let bytes = std::fs::read(path)?;
    let started = Instant::now();
    let graph: Graph<'_, Head> = Graph::open(&bytes)?;
    let opening = started.elapsed();
    let every = Followed::up_to(Point::Mentioned);
    let signs = Signs {
        positive: Certainty::Possible,
        negative: Certainty::Certain,
        followed: &every,
    };
    let mut times: Vec<Duration> = Vec::with_capacity(TIMES);
    let mut named = None;
    for _ in 0..TIMES {
        let started = Instant::now();
        let set = Selector::read(text, "")?.set(&graph, signs, None)?;
        times.push(started.elapsed());
        named = Some(set);
    }
    times.sort_unstable();
    let set = named.ok_or("the selector was asked no time")?;
    let (Some(least), Some(middle)) = (times.first(), times.get(TIMES / 2)) else {
        return Err("the selector was asked no time".into());
    };
    Ok(format!(
        "graph: {} files, {} edges, {} bytes; opened in {opening:?}; read and asked in {least:?} at least, {middle:?} in the middle of {TIMES}; set: {} files, {} external packages",
        graph.files().len(),
        graph.edge_count(),
        bytes.len(),
        set.files(&graph).count(),
        set.externals().count(),
    ))
}
