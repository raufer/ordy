// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `changelog` over the fake machine: `CHANGE-001`, `CHANGE-002`
//! and the census of the table of surfaces, each judgment with a case that
//! must fail, and a control that passes. Each case under `cases/changelog/`
//! was recorded on a scratch git repository that is a copy of this tree,
//! less the row of the Python package, whose folder a stand-in does not
//! hold: a change to its working tree or its index, run through `verify
//! --fast` against `main`. A case holds what the run printed, what git answered it,
//! the files that the stage read and the JSON files that it listed, in the
//! form that `crate::upstream::recorded` reads; the fake machine answers
//! with them, and the run here must print what the real one printed.
//!
//! What no recorded run reaches is on the fake machine alone: in `stage.rs`,
//! how the stage stands to git and to its base; in `folder.rs`, what it
//! does with a table that does not read and with what lies under
//! `changes/` or in a surface's folder; in `removal.rs`, a machine built
//! by hand whose change takes a row out of the table. `table.rs` holds the committed table of surfaces
//! and `docs/versioning.md` to each other. `release/` holds the command
//! that prepares a release, and `CHANGE-003`.

mod folder;
mod recorded;
mod release;
mod removal;
mod stage;
mod table;

use xtask::finding::Exit;

use crate::fake::{Run, exits, heads, run};
use crate::upstream::recorded;

/// Runs a recorded case and holds it to what the real run printed, with the
/// exit that earns and a stage that ran; returns the start of each line. A
/// commit of the branch answers for the hub above a surface's file that a
/// case removes (`Guides-Ack`), which the cases, recorded before the lint
/// that asks it, do not hold.
fn replayed(case: &str) -> Vec<String> {
    let recorded = recorded(case);
    let fake = recorded.fake.answering(
        "trailers:key=Guides-Ack",
        exits(
            0,
            "Guides-Ack: crates/AGENTS.md, no rule of the hub names the file\n",
        ),
    );

    let run = run(&recorded.args, &fake);

    assert_eq!(run.out, recorded.printed);
    let exit = if recorded.printed.is_empty() {
        Exit::Clean
    } else {
        Exit::Findings
    };
    assert_eq!(run.exit, exit);
    assert!(ran(&run, recorded.printed.len()), "{:?}", run.err);
    heads(&run.out)
}

/// Returns whether the note of the stage says that it ran, with `findings`
/// findings and no failed tool, and adds nothing.
fn ran(run: &Run, findings: usize) -> bool {
    run.err.contains(&format!(
        "note: `changelog` ran in 0.00 s, with {findings} finding(s) and 0 failed tool(s)."
    ))
}

/// Returns the command line by which a recorded case asked git which of
/// the change's paths the base holds; empty when the case asked nothing.
fn asked_of_the_base(case: &str) -> &str {
    case.lines()
        .filter_map(|line| line.strip_prefix("=== $ "))
        .find(|line| line.starts_with("git ls-tree -r -z --name-only "))
        .unwrap_or_default()
}

/// Returns the commit that a recorded case was measured from, as the stage
/// names it to git; empty when the case asked nothing of its base.
fn measured_from(case: &str) -> &str {
    asked_of_the_base(case)
        .split(' ')
        .nth(5)
        .unwrap_or_default()
}
