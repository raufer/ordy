// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask hook stop`, end to end over the fake machine: the recorded
//! stop of `../cases/hook/stop.txt` on standard input, and the reply that
//! each outcome of `verify --fast` owes.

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
/// Scenario: the recorded first stop, on a machine where the format stage
/// finds two files; the stop's lock is free.
///
/// Expected behavior:
/// - the program exits 0;
/// - the reply blocks the stop, and its reason carries the count and both
///   findings, each whole, in `verify`'s order;
/// - nothing is printed on standard error;
/// - the machine's one lock was asked for once, with its wait of 45 s;
/// - the lints ran, and no test was started.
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
    assert!(fake.ran("cargo clippy"));
    assert!(!fake.ran("nextest run"));
}

/// A clean stop says nothing.
///
/// Scenario: the recorded first stop, on a machine where every lint is
/// clean.
///
/// Expected behavior:
/// - the program exits 0;
/// - nothing is printed, on either stream;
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
/// Scenario: the recorded stop that the harness marks as already continued,
/// on the machine where the format stage finds two files.
///
/// Expected behavior:
/// - the program exits 0;
/// - nothing is printed, on either stream;
/// - no program was started and no lock was asked for.
#[test]
fn a_second_stop_in_a_row_ends_the_turn() {
    let (run, fake) = stop(unformatted(), "again");

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!((run.out, run.err), (Vec::new(), Vec::new()));
    assert!(!fake.ran(""));
}

/// A stop whose `verify` cannot run tells the agent so, with the failed
/// tool's own line, and blocks nothing.
///
/// Scenario: the recorded first stop on a machine without cargo; on a
/// machine where a tool of one lint is missing and nothing is found; and
/// inside a repository where `git diff` fails.
///
/// Expected behavior:
/// - each run exits 0;
/// - each reply is context for the stop, never a block: it says that
///   `verify` did not run and judged nothing, and carries the failed tool's
///   line with its own fix, and no other command;
/// - where git failed, no lint was started.
#[test]
fn a_stop_whose_verify_cannot_run_says_so_with_the_failed_tools_line() {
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

    let broken = unformatted().in_git("", "").answering(
        "git diff --name-status",
        Answer::Exits(
            128,
            String::new(),
            "fatal: not a valid object name\n".to_owned(),
        ),
    );
    let (run, fake) = stop(broken, "first");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(STOP, "git-failed")]);
    assert!(!fake.ran("cargo fmt"));
}

/// A stop that does not have the lock judges nothing, says so, and names
/// the command that needs no lock.
///
/// Scenario: the recorded first stop on the machine where the format stage
/// finds two files, while another holder keeps the lock for all of the
/// wait; then where the lock's file cannot be made.
///
/// Expected behavior:
/// - each run exits 0;
/// - the first reply is context for the stop: `verify` did not run, since
///   another run held the lock for 45 s, with the command to run by hand;
/// - the second says that the lock could not be taken, with the machine's
///   reason and the same command;
/// - the lock was asked for once in each, and no lint was started.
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

    let (run, fake) = stop(unformatted().with_lock_failing(), "first");
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(STOP, "lock-failed")]);
    assert_eq!(
        fake.lines("lock "),
        ["lock /h/.cache/importa/stop.lock 45s"]
    );
    assert!(!fake.ran("cargo fmt"));
}

/// The lock is one file for the machine: under the caller's cache folder,
/// else under the home's, else under the checkout's build folder.
///
/// Scenario: the recorded first stop on a clean machine with
/// `XDG_CACHE_HOME` and `HOME` set, with `XDG_CACHE_HOME` empty, and with
/// neither.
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

/// A stop or a start whose input cannot be read judges nothing, and blocks
/// nothing.
///
/// Scenario: a stop with no standard input; a stop whose input is the
/// recorded input of a session's start; and a start with no standard input.
///
/// Expected behavior:
/// - each run exits 0 and prints nothing on standard output;
/// - each prints one note that says why nothing was judged;
/// - the stop that was given another event's input started no program.
#[test]
fn a_stop_or_a_start_whose_input_cannot_be_read_judges_nothing() {
    let unread =
        "note: the hook judged nothing: standard input cannot be read (Bad file descriptor).";

    let stop = run("hook stop --host claude", &Fake::clean());
    assert_eq!(stop.exit, Exit::Clean);
    assert_eq!(stop.out, Vec::<String>::new());
    assert_eq!(stop.err, [unread]);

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
    assert_eq!(start.err, [unread]);
}
