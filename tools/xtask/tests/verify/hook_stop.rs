// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask hook stop`, end to end over the fake machine: the recorded
//! stop of `cases/hook/stop.txt` on standard input, and the reply that each
//! outcome of `verify --fast` owes.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, Run, exits, run};
use crate::hook::{START, STOP, part};

/// A stop on a machine whose home is `/h`, with `input` on standard input.
fn stop(fake: Fake, input: &str) -> (Run, Fake) {
    let fake = fake.with_var("HOME", "/h").with_input(&part(STOP, input));
    (run("hook stop --host claude", &fake), fake)
}

/// A machine on which `rustfmt` finds two files laid out otherwise.
fn unformatted() -> Fake {
    Fake::clean().answering(
        "cargo fmt",
        exits(
            1,
            "Diff in /r/tools/xtask/src/main.rs:3:\n-a\n+b\nDiff in /r/tools/xtask/src/lib.rs:9:\n-a\n+b\n",
        ),
    )
}

/// A stop with findings sends the turn on once, with every finding as
/// `verify` printed it.
///
/// Scenario: a first stop, on a machine where the format stage finds two
/// files; the stop's lock is free.
///
/// Expected behavior:
/// - the reply blocks the stop, and its reason carries the count and both
///   findings, each whole, in `verify`'s order;
/// - the lints ran under the machine's one lock, asked for with its wait,
///   and no test was started;
/// - the program exits 0, and prints nothing else.
#[test]
fn a_stop_with_findings_sends_the_turn_on_once_with_every_finding() {
    let (run, fake) = stop(unformatted(), "first");

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(STOP, "findings")]);
    assert_eq!(run.err, Vec::<String>::new());
    assert_eq!(
        fake.lines("lock "),
        ["lock /h/.cache/importa/stop.lock 45s"]
    );
    assert!(fake.ran("cargo clippy") && !fake.ran("nextest run"));
}

/// A clean stop says nothing.
///
/// Scenario: a first stop on a machine where every lint is clean.
///
/// Expected behavior:
/// - nothing is printed, on either stream, and the program exits 0;
/// - the lints ran.
#[test]
fn a_clean_stop_says_nothing() {
    let (run, fake) = stop(Fake::clean(), "first");

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!((run.out, run.err), (Vec::new(), Vec::new()));
    assert!(fake.ran("cargo fmt"));
}

/// A second stop in a row ends the turn, whatever `verify` would find.
///
/// Scenario: a stop that the harness marks as already continued, on the
/// machine where the format stage finds two files.
///
/// Expected behavior:
/// - nothing is printed, and the program exits 0;
/// - no program was started and no lock was asked for.
#[test]
fn a_second_stop_in_a_row_ends_the_turn() {
    let (run, fake) = stop(unformatted(), "again");

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!((run.out, run.err), (Vec::new(), Vec::new()));
    assert!(!fake.ran(""));
}

/// A stop whose `verify` cannot run tells the agent so, and does not hold
/// it.
///
/// Scenario: a first stop on a machine without cargo; then on a machine
/// where a tool of one lint is missing and nothing is found.
///
/// Expected behavior:
/// - each reply is context for the stop, never a block: it says that
///   `verify` did not run, why, and what to run by hand;
/// - the program exits 0.
#[test]
fn a_stop_whose_verify_cannot_run_says_so_and_does_not_hold() {
    let (run, _) = stop(
        Fake::clean().answering("cargo metadata", Answer::Missing),
        "first",
    );
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(STOP, "no-cargo")]);

    let (run, _) = stop(
        Fake::clean().answering("reuse lint", Answer::Missing),
        "first",
    );
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(STOP, "tool-failed")]);
}

/// A stop that does not have the lock within its wait judges nothing, and
/// says so.
///
/// Scenario: a first stop on the machine where the format stage finds two
/// files, while another holder keeps the lock for all of the wait.
///
/// Expected behavior:
/// - the reply is context for the stop: `verify` did not run, since another
///   run held the lock for 45 s;
/// - the lock was asked for once, and no lint was started.
#[test]
fn a_stop_without_the_lock_judges_nothing_and_says_so() {
    let (run, fake) = stop(unformatted().with_lock_held(), "first");

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(STOP, "lock-held")]);
    assert_eq!(
        fake.lines("lock "),
        ["lock /h/.cache/importa/stop.lock 45s"]
    );
    assert!(!fake.ran("cargo fmt"));
}

/// A stop whose lock cannot be taken, or whose change cannot be read,
/// judges nothing, and says so.
///
/// Scenario: a first stop on a machine where the lock's file cannot be
/// made; then inside a repository where `git diff` fails.
///
/// Expected behavior:
/// - each reply is context for the stop, with the reason and what to run
///   by hand;
/// - no lint was started in either.
#[test]
fn a_stop_without_its_lock_or_its_change_judges_nothing_and_says_so() {
    let (run, fake) = stop(unformatted().with_lock_failing(), "first");
    assert_eq!(
        run.out,
        [
            r#"{"hookSpecificOutput":{"additionalContext":"`verify` did not run at this stop. The lock `/h/.cache/importa/stop.lock` could not be taken: Permission denied. Run `cargo xtask verify --fast` before you finish, and mend what it finds.","hookEventName":"Stop"}}"#
        ]
    );
    assert!(!fake.ran("cargo fmt"));

    let broken = unformatted().in_git("", "").answering(
        "git diff --name-status",
        Answer::Exits(128, String::new(), "fatal: bad object\n".to_owned()),
    );
    let (run, fake) = stop(broken, "first");
    assert_eq!(
        run.out,
        [
            r#"{"hookSpecificOutput":{"additionalContext":"`verify` did not run at this stop. tool `git` failed: `git diff` failed while the changed set was read. It printed: fatal: bad object. — fix: Run `git diff` in the repository to read its error, and correct what stops it. Run `cargo xtask verify --fast` before you finish, and mend what it finds.","hookEventName":"Stop"}}"#
        ]
    );
    assert!(!fake.ran("cargo fmt"));
}

/// The lock is one file for the machine: under the caller's cache folder,
/// else under the home's, else under the checkout's build folder.
///
/// Scenario: a clean first stop with `XDG_CACHE_HOME` and `HOME` set, with
/// `XDG_CACHE_HOME` empty, and with neither.
///
/// Expected behavior:
/// - the lock is `importa/stop.lock` under the cache folder that is set;
/// - under `.cache` of the home when the cache folder is empty;
/// - under `xtask/hook` of the build folder when neither is set.
#[test]
fn the_lock_is_one_file_for_the_machine() {
    let input = part(STOP, "first");
    let asked = |fake: Fake| {
        let fake = fake.with_input(&input);
        run("hook stop --host claude", &fake);
        fake.lines("lock ")
    };

    assert_eq!(
        asked(
            Fake::clean()
                .with_var("HOME", "/h")
                .with_var("XDG_CACHE_HOME", "/x")
        ),
        ["lock /x/importa/stop.lock 45s"]
    );
    assert_eq!(
        asked(
            Fake::clean()
                .with_var("HOME", "/h")
                .with_var("XDG_CACHE_HOME", "")
        ),
        ["lock /h/.cache/importa/stop.lock 45s"]
    );
    assert_eq!(
        asked(Fake::clean()),
        ["lock /r/target/xtask/hook/stop.lock 45s"]
    );
}

/// A stop whose input cannot be read judges nothing, and is never held.
///
/// Scenario: a stop with no standard input, a stop whose input is the
/// input of another event, and a session's start with no standard input.
///
/// Expected behavior:
/// - nothing is printed on standard output, and the program exits 0;
/// - one note says why nothing was judged;
/// - no program was started.
#[test]
fn a_stop_whose_input_cannot_be_read_judges_nothing() {
    let unread = run("hook stop --host claude", &Fake::clean());
    assert_eq!(unread.exit, Exit::Clean);
    assert_eq!(unread.out, Vec::<String>::new());
    assert_eq!(
        unread.err,
        ["note: the hook judged nothing: standard input cannot be read (Bad file descriptor)."]
    );

    let fake = Fake::clean().with_input(&part(START, "input"));
    let other = run("hook stop --host claude", &fake);
    assert_eq!(other.exit, Exit::Clean);
    assert_eq!(other.out, Vec::<String>::new());
    assert_eq!(
        other.err,
        [
            "note: the hook judged nothing: it is the event `SessionStart`, and this hook reads `Stop`."
        ]
    );
    assert!(!fake.ran(""));

    let start = run("hook start --host claude", &Fake::clean());
    assert_eq!(start.exit, Exit::Clean);
    assert_eq!(start.out, Vec::<String>::new());
    assert_eq!(
        start.err,
        ["note: the hook judged nothing: standard input cannot be read (Bad file descriptor)."]
    );
}
