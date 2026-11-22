// SPDX-License-Identifier: MIT OR Apache-2.0
//! That the judge is `main`'s: `land` refuses to run from a checkout whose
//! code is not `main`'s tip, reads the check at that tip and never from the
//! working tree, and stops when `main` moves while it reads.

use xtask::finding::Exit;

use super::{OPEN_BEHIND, TIP, answering, assert_may_land, owning};
use crate::fake::{Answer, exits, run, tool_lines};

/// What every refusal of a checkout whose code is not `main`'s gives as
/// its fix.
const SWITCH: &str = "Run `cargo xtask land` from a checkout at `main`'s tip with nothing changed or untracked under those paths: `git fetch origin main` and `git switch --detach origin/main`.";

/// A checkout whose code differs from `main`'s tip, or holds an untracked
/// file there, is refused before the pull request is read.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// on a checkout where git says that the code differs from the tip; then,
/// as it was, on one where the code is the tip's and git lists the
/// untracked file `tools/xtask/src/new.rs` under it.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with a failed tool, and prints no finding;
/// - each line of a failed tool names the tip and every path of the code,
///   and the second names the untracked file too;
/// - the pull request is never asked of GitHub.
#[test]
fn a_checkout_whose_code_is_not_main_s_tip_is_refused_before_the_pull_request_is_read() {
    let changed = answering(&assert_may_land()).answering(
        "diff --quiet",
        Answer::Exits(1, String::new(), String::new()),
    );
    let untracked = answering(&assert_may_land())
        .answering("ls-files --others", exits(0, "tools/xtask/src/new.rs\0"));

    let first = run("land --check 83", &changed);
    let second = run("land --check 83", &untracked);

    let differs = "tool `xtask` failed: The checkout's code differs from `main`'s tip `6901dffa6a` under `tools/xtask`, `Cargo.toml`, `Cargo.lock`, `.cargo` and `rust-toolchain.toml`, and `land` judges by `main`'s code alone.";
    assert_eq!(first.exit, Exit::ToolFailed);
    assert_eq!(first.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&first.err),
        [format!("{differs} — fix: {SWITCH}")]
    );
    assert_eq!(second.exit, Exit::ToolFailed);
    assert_eq!(second.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&second.err),
        [format!(
            "{differs} Untracked there: `tools/xtask/src/new.rs`. — fix: {SWITCH}"
        )]
    );
    assert_eq!(changed.lines("pulls/83"), Vec::<String>::new());
    assert_eq!(untracked.lines("pulls/83"), Vec::<String>::new());
}

/// A checkout that does not hold `main`'s tip is refused, with the commands
/// that fetch it.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// on a checkout where git holds no commit `6901dffa6a…`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with a failed tool;
/// - its one line names the tip and the commands that fetch it and switch
///   to it;
/// - the pull request is never asked of GitHub.
#[test]
fn a_checkout_that_does_not_hold_main_s_tip_is_refused() {
    let fake = answering(&assert_may_land()).answering(
        "cat-file -e",
        Answer::Exits(1, String::new(), String::new()),
    );

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The checkout holds no commit `6901dffa6a`, which GitHub gives as `main`'s tip. — fix: Run `git fetch origin main` and `git switch --detach origin/main`, then run `cargo xtask land` again."
        ]
    );
    assert_eq!(fake.lines("pulls/83"), Vec::<String>::new());
}

/// The check is read at `main`'s tip, and a tip with no `.github/rules.toml`
/// is a failure, whatever the working tree holds.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// on a machine whose working tree holds a `.github/rules.toml` and whose
/// tip holds no such file, git listing nothing of it.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with a failed tool;
/// - its one line names the file at the tip `6901dffa6a`, and says that the
///   tip holds no such file;
/// - the working tree's file is never read, and the pull request never
///   asked of GitHub.
#[test]
fn the_check_is_read_at_main_s_tip_and_a_tip_with_no_rules_is_a_failure() {
    let fake = answering(&assert_may_land())
        .answering(&format!("ls-tree -z --name-only {TIP}"), exits(0, ""))
        .with_file(
            "/r/.github/rules.toml",
            "in-force = false\n[held]\ncheck = \"plan\"\n",
        );

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The file `.github/rules.toml` at `main`'s tip `6901dffa6a` cannot be read: the tip holds no such file. — fix: Mend `.github/rules.toml` on `main`, so that it states `check` and `check-app` under `[held]`."
        ]
    );
    assert_eq!(fake.lines("pulls/83"), Vec::<String>::new());
}

/// A `main` that moves while it is read stops the run.
///
/// Scenario: `land --check 83` runs over the recorded answers of pull
/// request 83, whose second answer of `main`'s tip, beside the head's
/// checks, is made `0123456789…`, where the first was `6901dffa6a…`.
///
/// Expected behavior:
/// - the tip stands once in that answer;
/// - it exits with a failed tool;
/// - its one line names both tips and says that `main` moved while it was
///   read.
#[test]
fn a_main_that_moves_while_it_is_read_stops_the_run() {
    let recorded = format!("\"target\":{{\"oid\":\"{TIP}\"}}");
    assert_eq!(OPEN_BEHIND.matches(&recorded).count(), 1);
    let case = OPEN_BEHIND.replacen(
        &recorded,
        "\"target\":{\"oid\":\"0123456789abcdef0123456789abcdef01234567\"}",
        1,
    );

    let run = run("land --check 83", &owning(answering(&case), &[]));

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: GitHub gave `main`'s tip as `6901dffa6a` and then as `0123456789`: `main` moved while it was read. — fix: Run `cargo xtask land --check 83` again from a checkout at `main`'s tip."
        ]
    );
}
