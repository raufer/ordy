// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the watch of a stop looks at before it sends the program anything:
//! that the process of the program's number is still its shim's child, that
//! its naps and its clock tell the time, and that the limit is one of the
//! words that the shim is started with. In each test `date` is a stand-in
//! that goes on by one second at each call, so that a watch which does not
//! end runs out its limit in no time.

use std::fs;
use std::io::Read;
use std::path::Path;

use crate::hook::shim::stops::{clock, quick, told};
use crate::hook::shim::{KEY, SHIM, Scratch, beside, first_stop};

/// What a stand-in for the tool does that records the signal the watch
/// sends at the limit, if it gets it, in the file `alarmed`, runs for three
/// tenths of a second, and then prints `reply`.
fn alarmed_or(alarmed: &Path, reply: &str) -> String {
    format!(
        "trap \"echo alarmed >> '{}'; exit 9\" ALRM\nn=0\nwhile [ \"$n\" -lt 6 ]; do /bin/sleep 0.05; n=$((n + 1)); done\nprintf '%s\\n' '{reply}'",
        alarmed.display()
    )
}

/// What a stand-in for the tool does that records the signal the watch
/// sends at the limit, if it gets it, in the file `alarmed`, runs until the
/// watch has read the clock once, as `asked` shows, which is its first
/// look, and for a fifth of a second more, and then prints `reply`. It
/// waits five seconds at most.
fn after_the_first_look(asked: &Path, alarmed: &Path, reply: &str) -> String {
    format!(
        "trap \"echo alarmed >> '{alarmed}'; exit 9\" ALRM\nw=0\nwhile [ \"$w\" -lt 100 ]; do\n  n=0\n  [ -e '{asked}' ] && while read -r line; do n=$((n + 1)); done < '{asked}'\n  [ \"$n\" -lt 1 ] || break\n  /bin/sleep 0.05\n  w=$((w + 1))\ndone\n/bin/sleep 0.2\nprintf '%s\\n' '{reply}'",
        alarmed = alarmed.display(),
        asked = asked.display()
    )
}

/// The reply of a stand-in for the tool that blocks the stop.
const BLOCK: &str = r#"{"decision":"block","reason":"one finding"}"#;

/// An input that names a limit moves nothing: the limit and the grace are
/// words that the shim is started with, and no others.
///
/// Scenario: a first stop whose input holds keys named `limit` and `grace`
/// with the values 1 and 0, and the words `stop 1 0` as a text, with a
/// `sleep` that takes a twentieth of a second, and a stand-in for the tool
/// that records the limit's signal if it gets it, runs for three tenths of
/// a second, and then blocks the stop.
///
/// Expected behavior:
/// - the stop exits 0 and prints the stand-in's reply, whole;
/// - the program was sent no signal: a limit of one second, had the input
///   given one, would have come at the watch's first look.
#[test]
fn an_input_that_names_a_limit_moves_nothing() {
    let scratch = Scratch::new("stop-input-limit").expect("the scratch folder is made");
    let alarmed = scratch.path("alarmed");
    scratch
        .tool(&alarmed_or(&alarmed, BLOCK))
        .expect("the stand-in is written");
    quick(&scratch).expect("the stand-in is written");
    let input = first_stop().replace(
        r#""hook_event_name":"Stop""#,
        r#""hook_event_name":"Stop","limit":1,"grace":0,"words":"stop 1 0""#,
    );
    assert!(input.contains(r#""limit":1,"grace":0"#));

    let ran = scratch
        .run("stop", &input, &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(ran.out, format!("{BLOCK}\n"));
    assert!(!alarmed.exists());
}

/// A watch that cannot nap ends, and the program runs to its own end.
///
/// Scenario: a first stop given a limit of 3 s, with a `sleep` that fails
/// at once, and a stand-in for the tool that records the limit's signal if
/// it gets it, runs for three tenths of a second, and then blocks the stop.
///
/// Expected behavior:
/// - the stop exits 0 and prints the stand-in's reply, whole: the program
///   ran to its end;
/// - the program was sent no signal: a watch that cannot count the time
///   does not take three failed naps for three seconds.
#[test]
fn a_watch_that_cannot_nap_ends_and_the_program_runs_to_its_own_end() {
    let scratch = Scratch::new("stop-no-nap").expect("the scratch folder is made");
    let alarmed = scratch.path("alarmed");
    scratch
        .tool(&alarmed_or(&alarmed, BLOCK))
        .expect("the stand-in is written");
    scratch
        .program_on_path("sleep", "exit 1\n")
        .expect("the stand-in is written");
    clock(&scratch, "1").expect("the stand-in is written");

    let ran = scratch
        .run("stop 3 5", &first_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(ran.out, format!("{BLOCK}\n"));
    assert!(!alarmed.exists());
}

/// A number that is not this shim's child is never signalled.
///
/// Scenario: a first stop given a limit of 3 s and a grace of 5 s, with a
/// `sleep` that ends at once, so that the limit and the grace would pass in
/// no time, and a stand-in for the tool that records the limit's signal if
/// it gets it, runs for three tenths of a second, and then blocks the stop;
/// in three folders of their own, beside each other: with a `ps` that
/// records what it is asked and answers that the number's parent is the
/// process 1; with one that records and answers nothing; and with no `ps`
/// on `PATH` at all.
///
/// Expected behavior:
/// - each stop exits 0 and prints the stand-in's reply, whole, and the
///   program was sent no signal: the watch ended at its first look;
/// - each `ps` was asked once, for the parent of one process by its number
///   and for nothing else: `-o ppid= -p` and a number.
#[test]
fn a_number_that_is_not_this_shims_child_is_never_signalled() {
    let looked = |(name, answers): (&str, Option<&str>)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let (alarmed, asked) = (scratch.path("alarmed"), scratch.path("asked"));
        scratch
            .tool(&alarmed_or(&alarmed, BLOCK))
            .expect("the stand-in is written");
        scratch
            .program_on_path("sleep", "exit 0\n")
            .expect("the stand-in is written");
        clock(&scratch, "1").expect("the stand-in is written");
        let path = match answers {
            Some(answer) => {
                scratch
                    .program_on_path(
                        "ps",
                        &format!("echo \"$*\" >> '{}'\n{answer}\n", asked.display()),
                    )
                    .expect("the stand-in is written");
                scratch.with_machine()
            }
            None => scratch.stand_ins(),
        };
        let ran = scratch
            .run("stop 3 5", &first_stop(), &path, &[])
            .expect("the shim runs");
        let asked = fs::read_to_string(asked).unwrap_or_default();
        (ran, alarmed.exists(), asked)
    };
    let scenes = vec![
        ("number-of-another", Some("echo 1")),
        ("number-unanswered", Some(":")),
        ("number-no-ps", None),
    ];

    let gave = beside(scenes, &looked);

    for (ran, alarmed, _) in &gave {
        assert_eq!(ran.code, Some(0), "{}", ran.err);
        assert_eq!(ran.out, format!("{BLOCK}\n"));
        assert!(!alarmed);
    }
    for (_, _, asked) in gave.iter().take(2) {
        let number = asked
            .strip_prefix("-o ppid= -p ")
            .and_then(|rest| rest.strip_suffix('\n'));
        assert!(
            number.is_some_and(|number| number.parse::<u32>().is_ok()),
            "{asked}"
        );
    }
}

/// A watch whose shim was ended sends the program nothing.
///
/// Scenario: a first stop given a limit of 3 s and a grace of 5 s, whose
/// shim is ended, once its program runs, by the signal that no program can
/// answer. The program records the limit's signal if it gets it, runs for
/// seven tenths of a second, and records its own end. `sleep` is a stand-in
/// that waits until the shim has been ended, and ends at once after that,
/// so that the limit and the grace would then pass in no time. The run is
/// waited for until every program that the stop started has ended.
///
/// Expected behavior:
/// - the shim ended by the signal, with no exit of its own;
/// - the program recorded its own end and no signal: the watch, which found
///   that the program was no longer its shim's child, sent it nothing.
#[test]
fn a_watch_whose_shim_was_ended_sends_the_program_nothing() {
    let scratch = Scratch::new("stop-shim-ended").expect("the scratch folder is made");
    clock(&scratch, "1").expect("the stand-in is written");
    let (record, ended) = (scratch.path("record"), scratch.path("shim-ended"));
    scratch
        .tool(&format!(
            "echo running\ntrap \"echo alarmed >> '{record}'\" ALRM\nn=0\nwhile [ \"$n\" -lt 14 ]; do /bin/sleep 0.05; n=$((n + 1)); done\necho ended >> '{record}'\nexit 0",
            record = record.display()
        ))
        .expect("the stand-in is written");
    scratch
        .program_on_path(
            "sleep",
            &format!(
                "n=0\nwhile [ ! -e '{}' ] && [ \"$n\" -lt 100 ]; do /bin/sleep 0.05; n=$((n + 1)); done\n",
                ended.display()
            ),
        )
        .expect("the stand-in is written");

    let ran = scratch
        .run_to_the_last(
            "stop 3 5",
            &first_stop(),
            &scratch.with_machine(),
            &[],
            |shim| {
                let mut byte = [0_u8; 1];
                if let Some(out) = shim.stdout.as_mut() {
                    while out.read(&mut byte)? == 1 && byte != *b"\n" {}
                }
                shim.kill()?;
                shim.wait()?;
                fs::write(&ended, "")
            },
            || Ok(()),
        )
        .expect("the shim runs");

    assert_eq!(ran.code, None);
    assert_eq!(
        fs::read_to_string(record).expect("the program recorded its end"),
        "ended\n"
    );
}

/// A clock that gives no number ends the watch, which sends nothing.
///
/// Scenario: a first stop given a limit of 0 s and a grace of 1,000 s,
/// with a `sleep` that records each nap and ends at once; in three folders
/// of their own, beside each other: with a `date` that answers nothing and
/// with one that answers the word `soon`, each with a stand-in for the tool
/// that records the limit's signal if it gets it, runs until the watch has
/// read the clock once and a fifth of a second more, and then blocks the
/// stop; and, as the control, with a `date` that goes on by one second at
/// each call and a program that runs for twenty seconds and ends at the
/// signal the watch sends.
///
/// Expected behavior:
/// - with no answer and with a word, the stop exits 0 and prints the
///   stand-in's reply, whole; the program was sent no signal, and the watch
///   took no nap: it ended at its first look;
/// - with the clock that tells the time, the program is told as ended after
///   0 s: the limit of 0 s was in force.
#[test]
fn a_clock_that_gives_no_number_ends_the_watch() {
    let read = |(name, answer): (&str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let (alarmed, naps) = (scratch.path("alarmed"), scratch.path("naps"));
        let tool = if answer == "1" {
            "exec /bin/sleep 20".to_owned()
        } else {
            after_the_first_look(&scratch.path("clock-asked"), &alarmed, BLOCK)
        };
        scratch.tool(&tool).expect("the stand-in is written");
        scratch
            .program_on_path("sleep", &format!("echo nap >> '{}'\n", naps.display()))
            .expect("the stand-in is written");
        clock(&scratch, answer).expect("the stand-in is written");
        let ran = scratch
            .run("stop 0 1000", &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs");
        (ran, alarmed.exists(), naps.exists())
    };
    let scenes = vec![
        ("clock-silent", ""),
        ("clock-a-word", "soon"),
        ("clock-tells", "1"),
    ];

    let gave = beside(scenes, &read);

    for (ran, alarmed, napped) in gave.iter().take(2) {
        assert_eq!(ran.code, Some(0), "{}", ran.err);
        assert_eq!(ran.out, format!("{BLOCK}\n"));
        assert!(!alarmed);
        assert!(!napped);
    }
    assert_eq!(
        gave.get(2).map(|(ran, _, _)| (ran.code, ran.out.clone())),
        Some((Some(0), told("it was ended after 0 s")))
    );
}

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

/// What a stand-in for the tool does that holds back the signal the watch
/// sends at the limit, makes the file `ready`, and runs for twenty seconds;
/// or, where `deaf` is false, ends at that signal.
fn running(scratch: &Scratch, deaf: bool) -> String {
    format!(
        "{}: > '{}'\nexec /bin/sleep 20",
        if deaf { "trap '' ALRM\n" } else { "" },
        scratch.path("ready").display()
    )
}

/// The names that the cache's folder of built programs holds that end in
/// `.stop`.
fn accounts(scratch: &Scratch) -> Vec<String> {
    fs::read_dir(scratch.built()).map_or_default(|entries| {
        entries
            .filter_map(|entry| entry.ok().map(|entry| entry.file_name()))
            .map(|name| name.to_string_lossy().into_owned())
            .filter(|name| name.ends_with(".stop"))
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
        .tool(&running(&scratch, true))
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
    let ahead = |(name, deaf): (&str, bool)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        scratch
            .tool(&running(&scratch, deaf))
            .expect("the stand-in is written");
        jumps(&scratch, 3600).expect("the stand-ins are written");
        scratch
            .run("stop", &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs")
    };

    let mut gave = beside(
        vec![("stop-ahead", false), ("stop-ahead-deaf", true)],
        &ahead,
    )
    .into_iter();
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

/// A stop whose account cannot be read says the limit and the grace.
///
/// Scenario: a first stop given a limit of 3 s and a grace of 2 s, with a
/// `date` that answers 100,000 at its first call and an hour more at every
/// call after it, a `sleep` that takes a twentieth of a second once the
/// program is ready, and a program that holds back the signal the watch
/// sends at the limit; where the shim's account stands already, as a file
/// that its owner may only read: a shell makes it under the number that it
/// then gives the shim, by starting it in its own place. The file holds a
/// line of two words that are no numbers, each with a quote; and, in a
/// folder of its own, nothing; the two beside each other.
///
/// Expected behavior:
/// - each run exits 0, and the program is told as not having ended when it
///   was told to after 3 s, and as ended 2 s later: the limit and the
///   grace, and not what the file holds;
/// - the account is removed.
#[test]
fn a_stop_whose_account_cannot_be_read_says_the_limit_and_the_grace() {
    let unread = |(name, holds): (&str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        scratch
            .tool(&running(&scratch, true))
            .expect("the stand-in is written");
        jumps(&scratch, 3600).expect("the stand-ins are written");
        let held = scratch.path("held");
        fs::write(&held, holds).expect("the file is written");
        let mut shell = scratch.shell(&scratch.path("checkout"), &scratch.with_machine(), &[]);
        shell
            .args([
                "-c",
                "account=\"$1/$3.$$.stop\" && cp \"$2\" \"$account\" && chmod 444 \"$account\" && exec /bin/sh \"$0\" stop 3 2",
                SHIM,
            ])
            .arg(scratch.built())
            .arg(&held)
            .arg(KEY);
        let mut child = shell.spawn().expect("the shell starts");
        if let Some(mut stdin) = child.stdin.take() {
            std::io::Write::write_all(&mut stdin, first_stop().as_bytes())
                .expect("the input is given");
        }
        let output = child.wait_with_output().expect("the shell runs");
        (output, accounts(&scratch))
    };

    let gave = beside(
        vec![
            ("stop-account-quoted", "x\" y\"\n"),
            ("stop-account-empty", ""),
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
