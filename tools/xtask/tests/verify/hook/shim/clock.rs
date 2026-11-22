// SPDX-License-Identifier: MIT OR Apache-2.0
//! A clock that jumps: the time of a stop is the larger of what the clock
//! says since the watch's first look and the naps that the watch has taken,
//! and the stop says how long its program ran by the naps, from the account
//! that the watch writes at each signal, and leaves none behind however it
//! ends. In each test `date` answers 100,000 at its first call and some
//! other number at every call after it.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::hook::shim::stops::told;
use crate::hook::shim::{KEY, SHIM, Scratch, beside, first_stop};

/// Puts on the scratch `PATH` a `date` that answers 100,000 at its first
/// call, and 100,000 and `by` at every call after it, whatever it is asked;
/// and a `sleep` that records each nap in the file `naps`, waits until the
/// file `ready` is there, for five seconds at most, and then takes a
/// twentieth of a second.
fn jumps(scratch: &Scratch, by: i32) -> std::io::Result<()> {
    scratch.program_on_path(
        "date",
        &format!(
            "if [ -e '{first}' ]; then echo {later}; else : > '{first}'; echo 100000; fi\n",
            first = scratch.path("first-read").display(),
            later = 100_000 + by
        ),
    )?;
    scratch.program_on_path(
        "sleep",
        &format!(
            "echo nap >> '{}'\nw=0\nwhile [ ! -e '{}' ] && [ \"$w\" -lt 100 ]; do /bin/sleep 0.05; w=$((w + 1)); done\n/bin/sleep 0.05\n",
            scratch.path("naps").display(),
            scratch.path("ready").display()
        ),
    )
}

/// The line by which a stand-in for the tool holds back the signal that the
/// watch sends at the limit.
const HOLDS: &str = "trap '' ALRM\n";

/// What a stand-in for the tool does that runs the lines `first`, makes the
/// file `ready`, and runs for twenty seconds: with no lines first, it ends
/// at the signal that the watch sends at the limit; with [`HOLDS`], it
/// holds that signal back.
fn running(scratch: &Scratch, first: &str) -> String {
    format!(
        "{first}: > '{}'\nexec /bin/sleep 20",
        scratch.path("ready").display()
    )
}

/// The names that the cache's folder of built programs holds whose ending
/// is `stop`.
fn accounts(scratch: &Scratch) -> Vec<String> {
    fs::read_dir(scratch.built()).map_or_default(|entries| {
        entries
            .filter_map(|entry| entry.ok().map(|entry| entry.file_name()))
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| Path::new(name).extension().is_some_and(|end| end == "stop"))
            .collect()
    })
}

/// A clock that goes back is bounded by the naps: the program is told to
/// end once the naps reach the limit, and ended once they reach the grace.
///
/// Scenario: a first stop given a limit of 3 s and a grace of 2 s, with a
/// `date` that answers 100,000 at its first call and an hour less at every
/// call after it, a `sleep` that records each nap and takes a twentieth of
/// a second once the program is ready, and a program that holds back the
/// signal the watch sends at the limit, says that it is ready, and runs for
/// twenty seconds.
///
/// Expected behavior:
/// - the run exits 0, and the program is told as not having ended when it
///   was told to after 3 s, and as ended 2 s later;
/// - the watch napped 5 times: it sent the first signal after its third
///   nap, and the second after its fifth;
/// - the cache's folder holds no account of the stop once it has ended.
#[test]
fn a_clock_that_goes_back_is_bounded_by_the_naps() {
    let scratch = Scratch::new("stop-clock-back").expect("the scratch folder is made");
    scratch
        .tool(&running(&scratch, HOLDS))
        .expect("the stand-in is written");
    jumps(&scratch, -3600).expect("the stand-ins are written");

    let ran = scratch
        .run("stop 3 2", &first_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");

    let napped = fs::read_to_string(scratch.path("naps")).map_or(0, |text| text.lines().count());
    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(
        ran.out,
        told("it did not end when it was told to after 3 s, and was ended 2 s later")
    );
    assert_eq!(napped, 5);
    assert_eq!(accounts(&scratch), Vec::<String>::new());
}

/// A clock that jumps ahead has the program told at once, and the stop
/// says how long it ran by the naps that the watch took, not by the clock.
///
/// Scenario: a first stop with the table's own limit and grace, 100 s and
/// 5 s, and a `date` that answers 100,000 at its first call and an hour
/// more at every call after it, and a `sleep` that takes a twentieth of a
/// second once the program is ready; with a program that says that it is
/// ready, runs for twenty seconds and ends at the signal the watch sends
/// at the limit; and, in a folder of its own, with one that holds that
/// signal back; the two beside each other.
///
/// Expected behavior:
/// - each run exits 0;
/// - the program that ends at the signal is told as ended after 1 s: the
///   watch sent it after its first nap, at its second look;
/// - the program that holds the signal back is told as not having ended
///   when it was told to after 1 s, and as ended 1 s later: one nap after
///   the first signal, and not the grace of 5 s.
#[test]
fn a_clock_that_jumps_ahead_has_the_program_told_at_once_and_counts_the_naps() {
    let ahead = |(name, first): (&str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        scratch
            .tool(&running(&scratch, first))
            .expect("the stand-in is written");
        jumps(&scratch, 3600).expect("the stand-ins are written");
        scratch
            .run("stop", &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs")
    };

    let mut gave = beside(vec![("stop-ahead", ""), ("stop-ahead-deaf", HOLDS)], &ahead).into_iter();
    let ended = gave.next().expect("the first scene ran");
    let deaf = gave.next().expect("the second scene ran");

    assert_eq!(ended.code, Some(0), "{}", ended.err);
    assert_eq!(ended.out, told("it was ended after 1 s"));
    assert_eq!(deaf.code, Some(0), "{}", deaf.err);
    assert_eq!(
        deaf.out,
        told("it did not end when it was told to after 1 s, and was ended 1 s later")
    );
}

/// A stop whose account gives no number says the limit and the grace.
///
/// Scenario: a first stop given a limit of 3 s and a grace of 2 s, with a
/// `date` that answers 100,000 at its first call and an hour more at every
/// call after it, a `sleep` that takes a twentieth of a second once the
/// program is ready, and a program that holds back the signal the watch
/// sends at the limit. A shell starts the shim in its own place, so that
/// the shim's number is the shell's: in one folder the shell first puts the
/// shim's account there as a file that its owner may only read, and that
/// holds a line of two words that are no numbers, each with a quote; in a
/// second, such a file that holds nothing; and in a third it makes the
/// cache's folder of built programs one that its owner may only read and
/// list, so that no account can be made, and the shim is started with
/// `sent=7` and `later=9` in its environment. The three beside each other.
///
/// Expected behavior:
/// - each run exits 0, and the program is told as not having ended when it
///   was told to after 3 s, and as ended 2 s later: the limit and the
///   grace, and not what the file or the environment holds;
/// - where an account stood, it is removed.
#[test]
fn a_stop_whose_account_gives_no_number_says_the_limit_and_the_grace() {
    let unread = |(name, holds): (&str, Option<&str>)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        scratch
            .tool(&running(&scratch, HOLDS))
            .expect("the stand-in is written");
        jumps(&scratch, 3600).expect("the stand-ins are written");
        let held = scratch.path("held");
        fs::write(&held, holds.unwrap_or_default()).expect("the file is written");
        let (makes, vars) = match holds {
            Some(_) => (
                "account=\"$1/$3.$$.stop\" && cp \"$2\" \"$account\" && chmod 444 \"$account\" && exec /bin/sh \"$0\" stop 3 2",
                vec![],
            ),
            None => (
                "chmod 555 \"$1\" && exec /bin/sh \"$0\" stop 3 2",
                vec![("sent", "7"), ("later", "9")],
            ),
        };
        let mut shell = scratch.shell(&scratch.path("checkout"), &scratch.with_machine(), &vars);
        shell
            .args(["-c", makes, SHIM])
            .arg(scratch.built())
            .arg(&held)
            .arg(KEY)
            .stdin(scratch.input(&first_stop()).expect("the input is written"));
        let output = shell.output().expect("the shell runs");
        fs::set_permissions(scratch.built(), fs::Permissions::from_mode(0o755))
            .expect("the folder may be written again");
        (output, accounts(&scratch))
    };

    let gave = beside(
        vec![
            ("stop-account-quoted", Some("x\" y\"\n")),
            ("stop-account-empty", Some("")),
            ("stop-account-unmade", None),
        ],
        &unread,
    );

    for (output, left) in gave {
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            told("it did not end when it was told to after 3 s, and was ended 2 s later")
        );
        assert_eq!(left, Vec::<String>::new());
    }
}

/// A stop that is ended by a signal while its program has its grace leaves
/// no account behind.
///
/// Scenario: a first stop given a limit of 1 s and a grace of 1,000 s, with
/// a `date` that answers 100,000 at its first call and 100,001 at every
/// call after it, and a `sleep` that takes a twentieth of a second once the
/// program is ready; and a program that holds back the signal the watch
/// sends at the limit, says that it is ready, waits until the cache's
/// folder holds the stop's account, five seconds at most, records that it
/// saw it, sends its shim the signal that the harness sends at its own
/// limit, and runs for twenty seconds.
///
/// Expected behavior:
/// - the run exits 143 and prints nothing on standard output;
/// - the program saw the account before it sent the signal;
/// - the cache's folder holds no account once the stop has ended.
#[test]
fn a_stop_ended_by_a_signal_leaves_no_account_behind() {
    let scratch = Scratch::new("stop-account-ended").expect("the scratch folder is made");
    let saw = scratch.path("saw");
    scratch
        .tool(&format!(
            "{HOLDS}: > '{ready}'\nn=0\nwhile [ \"$n\" -lt 100 ]; do\n  for account in '{built}'/*.stop; do [ -e \"$account\" ] && {{ : > '{saw}'; break 2; }}; done\n  /bin/sleep 0.05\n  n=$((n + 1))\ndone\nkill -s TERM \"$PPID\"\nexec /bin/sleep 20",
            ready = scratch.path("ready").display(),
            built = scratch.built().display(),
            saw = saw.display(),
        ))
        .expect("the stand-in is written");
    jumps(&scratch, 1).expect("the stand-ins are written");

    let ran = scratch
        .run("stop 1 1000", &first_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!((ran.code, ran.out.as_str()), (Some(143), ""), "{}", ran.err);
    assert!(saw.exists());
    assert_eq!(accounts(&scratch), Vec::<String>::new());
}
