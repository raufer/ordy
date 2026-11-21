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
use crate::hook::shim::{Scratch, beside, first_stop};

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
/// watch has read the clock twice, as `asked` shows, which is its first
/// look, and for a fifth of a second more, and then prints `reply`. It
/// waits five seconds at most.
fn after_the_first_look(asked: &Path, alarmed: &Path, reply: &str) -> String {
    format!(
        "trap \"echo alarmed >> '{alarmed}'; exit 9\" ALRM\nw=0\nwhile [ \"$w\" -lt 100 ]; do\n  n=0\n  [ -e '{asked}' ] && while read -r line; do n=$((n + 1)); done < '{asked}'\n  [ \"$n\" -lt 2 ] || break\n  /bin/sleep 0.05\n  w=$((w + 1))\ndone\n/bin/sleep 0.2\nprintf '%s\\n' '{reply}'",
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
/// read the clock twice and a fifth of a second more, and then blocks the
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
