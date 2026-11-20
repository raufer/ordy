// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow asks of the tool: the plan of a run and the verdict of
//! `ci-ok`, through `xtask::run` on the fake machine; and the repository's
//! own files, as committed, held to the table of archives and to the
//! workflow's structure.

mod archives;
mod plan;
mod shape;
mod verdict;
mod workflow;

use xtask::finding::Exit;

use crate::fake::{Fake, Run};

/// The workflow, as committed, and its path from the root.
const WORKFLOW: (&str, &str) = (
    ".github/workflows/ci.yml",
    include_str!("../../../../../.github/workflows/ci.yml"),
);

/// Runs `cargo xtask` with `args`, each one word of the command line as the
/// shell passes it, a word with spaces among them.
fn ask(args: &[&str], fake: &Fake) -> Run {
    let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit: Exit = xtask::run(&args, fake, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}
