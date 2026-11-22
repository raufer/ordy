// SPDX-License-Identifier: MIT OR Apache-2.0
//! That the judge is `main`'s: `land` refuses to run from a checkout whose
//! code is not `main`'s tip, reads the check at that tip and never from the
//! working tree, and stops when `main` moves while it reads.

use xtask::finding::Exit;

use super::{MESSAGE, OPEN_BEHIND, TIP, answering, assert_may_land, owning};
use crate::fake::{Answer, exits, metadata, run, tool_lines};

/// What every refusal of a checkout whose code is not `main`'s gives as
/// its fix.
const SWITCH: &str = "Run `cargo xtask land` from a checkout at `main`'s tip with nothing changed or untracked under those paths: `git fetch origin main` and `git switch --detach origin/main`.";

/// What every refusal of a checkout whose code cannot be shown to be
/// `main`'s tip opens with.
const UNSHOWN: &str = "tool `xtask` failed: The checkout's code under `tools/xtask`, `Cargo.toml`, `Cargo.lock`, `.cargo` and `rust-toolchain.toml` cannot be shown to be `main`'s tip `6901dffa6a`, and `land` judges by `main`'s code alone.";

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
/// - each line of a failed tool names every path of the code and the tip;
///   the first says that git finds the code changed, the second names the
///   untracked file;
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

    assert_eq!(first.exit, Exit::ToolFailed);
    assert_eq!(first.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&first.err),
        [format!("{UNSHOWN} Git finds it changed. — fix: {SWITCH}")]
    );
    assert_eq!(second.exit, Exit::ToolFailed);
    assert_eq!(second.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&second.err),
        [format!(
            "{UNSHOWN} Untracked there: `tools/xtask/src/new.rs`. — fix: {SWITCH}"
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

/// A change hidden from the comparison by a flag of git's index is refused.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// on a checkout whose code git finds equal to the tip, and whose index
/// marks `tools/xtask/src/lib.rs` as assumed unchanged and
/// `tools/xtask/Cargo.toml` as skipped, beside `Cargo.toml` unmarked.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with a failed tool;
/// - its one line names the two marked entries, and not the unmarked one;
/// - the pull request is never asked of GitHub.
#[test]
fn a_change_hidden_by_a_flag_of_git_s_index_is_refused() {
    let fake = answering(&assert_may_land()).answering(
        "ls-files -v",
        exits(
            0,
            "H Cargo.toml\0h tools/xtask/src/lib.rs\0S tools/xtask/Cargo.toml\0",
        ),
    );

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [format!(
            "{UNSHOWN} Marked in git's index as assumed unchanged or skipped there, so that a change of theirs is not compared: `tools/xtask/src/lib.rs` and `tools/xtask/Cargo.toml`. — fix: {SWITCH}"
        )]
    );
    assert_eq!(fake.lines("pulls/83"), Vec::<String>::new());
}

/// A program that is not this checkout's own build is refused, before
/// anything is asked of GitHub.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// in turn: where cargo says that it builds the checkout into
/// `/shared/target`, as a `CARGO_TARGET_DIR` makes it; where the program
/// that runs is `/other/target/debug/xtask`; where it is
/// `/r/tools/xtask/xtask`, inside the checkout and outside its `target/`;
/// and where the checkout's `/r/target` is a link.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with a failed tool;
/// - the first names the target folder and the checkout's own; the second
///   and the third name the program that runs and the checkout's folder;
///   the fourth names the link; each says to unset the target folder, make
///   `target/` a folder of its own, and run from the checkout;
/// - GitHub is never asked for `main`'s tip.
#[test]
fn a_program_that_is_not_this_checkout_s_own_build_is_refused() {
    let shared = metadata("0.13.6").replace(
        "\"target_directory\":\"/r/target\"",
        "\"target_directory\":\"/shared/target\"",
    );
    let machines = [
        answering(&assert_may_land()).answering("cargo metadata", exits(0, &shared)),
        answering(&assert_may_land()).running("/other/target/debug/xtask"),
        answering(&assert_may_land()).running("/r/tools/xtask/xtask"),
        answering(&assert_may_land()).linking("/r/target"),
    ];

    let runs: Vec<_> = machines
        .iter()
        .map(|fake| run("land --check 83", fake))
        .collect();

    let fix = "— fix: Unset `CARGO_TARGET_DIR` and any `build.target-dir` of cargo's configuration, make the checkout's `target/` a folder of its own, and run `cargo xtask land` in the checkout, so that it builds into that folder and runs from it.";
    let said = [
        "Cargo builds this checkout into `/shared/target`, and not into its own `/r/target`, so the program that runs may be another checkout's build.",
        "The program that runs, `/other/target/debug/xtask`, does not lie under the checkout's own `/r/target`.",
        "The program that runs, `/r/tools/xtask/xtask`, does not lie under the checkout's own `/r/target`.",
        "The checkout's `/r/target` is a link, so the program in it may be another checkout's build.",
    ];
    for ((run, fake), said) in runs.iter().zip(&machines).zip(said) {
        assert_eq!(run.exit, Exit::ToolFailed, "{said}");
        assert_eq!(
            tool_lines(&run.err),
            [format!("tool `xtask` failed: {said} {fix}")]
        );
        assert_eq!(
            fake.lines("git/ref/heads/main"),
            Vec::<String>::new(),
            "{said}"
        );
    }
}

/// A target folder that cargo spells otherwise, or that is a link to the
/// checkout's own `target/`, is that folder, and no refusal.
///
/// Scenario: `land --check 83` runs over the pull request that may land,
/// where cargo says that it builds the checkout into `/r/tools/../target`;
/// then into `/r/build`, a link that leads to `/r/target`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits clean, with the message that the pull request lands with.
#[test]
fn a_target_folder_spelled_otherwise_or_linked_to_the_checkout_s_own_is_no_refusal() {
    let spelled = |target: &str| {
        metadata("0.13.6").replace(
            "\"target_directory\":\"/r/target\"",
            &format!("\"target_directory\":\"{target}\""),
        )
    };
    let dotted = answering(&assert_may_land())
        .answering("cargo metadata", exits(0, &spelled("/r/tools/../target")));
    let linked = answering(&assert_may_land())
        .answering("cargo metadata", exits(0, &spelled("/r/build")))
        .with_link("/r/build", "/r/target");

    let first = run("land --check 83", &dotted);
    let second = run("land --check 83", &linked);

    assert_eq!(first.exit, Exit::Clean);
    assert_eq!(first.out, MESSAGE);
    assert_eq!(second.exit, Exit::Clean);
    assert_eq!(second.out, MESSAGE);
}
