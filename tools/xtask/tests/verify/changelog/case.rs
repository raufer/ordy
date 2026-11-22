// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of the stage `changelog`, replayed on the fake machine,
//! and what its run said of the stage and of the base.

use crate::fake::{Run, exits, run};
use crate::upstream::recorded;

/// Runs a recorded case; returns the run, what the real run printed, and
/// the exit that the case states. A commit of the branch answers for the hub above a surface's file that a
/// case removes (`Guides-Ack`), which the cases, recorded before the lint
/// that asks it, do not hold.
pub(crate) fn replayed(case: &str) -> (Run, Vec<String>, u8) {
    let recorded = recorded(case);
    let fake = recorded.fake.answering(
        "trailers:key=Guides-Ack",
        exits(
            0,
            "Guides-Ack: crates/AGENTS.md, no rule of the hub names the file\n",
        ),
    );

    let run = run(&recorded.args, &fake);

    (run, recorded.printed, recorded.exit)
}

/// Returns whether the note of the stage says that it ran, with `findings`
/// findings and no failed tool, and adds nothing.
pub(super) fn ran(run: &Run, findings: usize) -> bool {
    run.err.contains(&format!(
        "note: `changelog` ran in 0.00 s, with {findings} finding(s) and 0 failed tool(s)."
    ))
}

/// Returns the command line by which a recorded case asked git which of
/// the change's paths the base holds; empty when the case asked nothing.
pub(super) fn asked_of_the_base(case: &str) -> &str {
    case.lines()
        .filter_map(|line| line.strip_prefix("=== $ "))
        .find(|line| line.starts_with("git ls-tree -r -z --name-only "))
        .unwrap_or_default()
}

/// Returns the commit that a recorded case was measured from, as the stage
/// names it to git; empty when the case asked nothing of its base.
pub(super) fn measured_from(case: &str) -> &str {
    asked_of_the_base(case)
        .split(' ')
        .nth(5)
        .unwrap_or_default()
}
