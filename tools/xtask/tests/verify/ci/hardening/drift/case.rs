// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of `drift` share: the committed expectation and variants
//! of it, the answers of the endpoint under `cases/drift/`, and a run of
//! `drift` on the fake machine. Of those answers, `none.txt` is what the
//! endpoint answered for this repository before its rules were switched
//! on, `switched-on.txt` what it answered once its first set of rules was,
//! and `both-sets.txt` once its second set was too;
//! `in-force.txt` is in the endpoint's own form for five rules, a rule
//! `pull_request` among them, which the committed expectation with a squash
//! holds.

use crate::ci::ask;
use crate::fake::{Fake, Run};

/// The expectation, as committed, and its path from the root.
pub(super) const EXPECTED: (&str, &str) = (
    ".github/rules.toml",
    include_str!("../../../../../../../.github/rules.toml"),
);

/// What the endpoint answered for this repository before its rules were
/// switched on: no rule.
pub(super) const NONE: &str = include_str!("../../../cases/drift/none.txt");

/// An answer with five rules in force, whose rule `pull_request` allows a
/// squash alone and whose rule `required_status_checks` asks that a branch
/// hold `main`.
pub(super) const IN_FORCE: &str = include_str!("../../../cases/drift/in-force.txt");

/// What `merge` states for the rules of [`IN_FORCE`].
pub(super) const SQUASH: &str = r#"["squash"]"#;

/// What the endpoint adds to each rule of the answer in force: its source.
pub(super) const SOURCE: &str = r#""ruleset_source_type": "Organization", "ruleset_source": "an-organisation", "ruleset_id": 1"#;

/// The fix of every finding of a difference in what the rules hold.
pub(super) const FIX: &str = "Have the rules for `main` brought back to what `.github/rules.toml` states; or, where they were changed on purpose, change `.github/rules.toml` in a change that says why.";

/// The answer of a case: its text after the licence line.
pub(super) fn answer(case: &str) -> &str {
    case.split_once('\n').map_or(case, |(_, answer)| answer)
}

/// Returns the committed expectation with `in-force` stating `in_force`
/// and `merge` stating `merge`, each a value as TOML writes it; holds that
/// it states each key once, at a line's start.
pub(super) fn assert_stating(in_force: &str, merge: &str) -> String {
    for key in ["in-force", "merge"] {
        let stating = format!("{key} = ");
        let lines = EXPECTED.1.lines().filter(|line| line.starts_with(&stating));
        assert_eq!(lines.count(), 1, "{key}");
    }
    EXPECTED
        .1
        .lines()
        .map(|line| match line.split_once(" = ") {
            Some(("in-force", _)) => format!("in-force = {in_force}\n"),
            Some(("merge", _)) => format!("merge = {merge}\n"),
            Some(_) | None => format!("{line}\n"),
        })
        .collect()
}

/// The line of the committed expectation that states `key`, counted from
/// 1, or 0 where no line does.
pub(super) fn line(key: &str) -> usize {
    let stating = format!("{key} = ");
    EXPECTED
        .1
        .lines()
        .position(|line| line.starts_with(&stating))
        .map_or(0, |at| at + 1)
}

/// Returns the run of `drift` over `expected` and `answer`, with a summary
/// to write, and its machine.
pub(super) fn compared(expected: &str, answer: &str) -> (Run, Fake) {
    let fake = Fake::clean()
        .with_file(EXPECTED.0, expected)
        .with_file("rules.json", answer);
    let run = ask(
        &[
            "drift",
            "--expected",
            EXPECTED.0,
            "--answer",
            "rules.json",
            "--summary",
            "summary.md",
        ],
        &fake,
    );
    (run, fake)
}
