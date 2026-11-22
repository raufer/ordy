// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stop through the shim: what the program answers, what the shim says
//! when the program did not end by itself, the shim's own limit, and that
//! nothing of a stop outlives it. `watch.rs` holds what the stop's watch
//! looks at before it sends the program anything.
//!
//! The watch of a stop naps in steps of one second, and before each it asks
//! `ps` whose child the program is and `date` what time it is; the first
//! answer of `date` is the watch's start. Where a test
//! is not about the naps, `sleep` is a stand-in that takes a twentieth of a
//! second and `date` one that goes on by a second at each call ([`quick`]),
//! so that a stop waits neither a second for its watch nor, where a watch
//! does not end, a hundred. `ps` is the machine's own, save where a test
//! says otherwise, and one test reads the machine's own clock.

use std::fs;
use std::os::unix::fs::PermissionsExt;

use crate::hook::shim::{Scratch, beside, first_stop, second_stop};

/// What the shim tells a stop whose `verify` did not run to its end.
pub(crate) fn told(why: &str) -> String {
    format!(
        "{{\"hookSpecificOutput\":{{\"additionalContext\":\"`verify` did not run to its end at this stop: {why}. Run `cargo xtask verify --fast` before you finish, and mend what it finds.\",\"hookEventName\":\"Stop\"}}}}\n"
    )
}

/// Puts on the scratch `PATH` a `sleep` that takes a twentieth of a second,
/// whatever it is asked, and a `date` that goes on by one second at each
/// call.
pub(crate) fn quick(scratch: &Scratch) -> std::io::Result<()> {
    scratch.program_on_path("sleep", "/bin/sleep 0.05\n")?;
    clock(scratch, "1")
}

/// Puts on the scratch `PATH` a `date` that answers each call, whatever it
/// is asked, with a number of seconds that is `step` more than at the call
/// before, kept in a file of the run that `HOOK_TEST_RECORD` names; a `step`
/// that is no number is what it answers every time. It records each call
/// in the file `clock-asked`.
pub(crate) fn clock(scratch: &Scratch, step: &str) -> std::io::Result<()> {
    let asked = format!(
        "echo asked >> '{}'\n",
        scratch.path("clock-asked").display()
    );
    let body = if step.parse::<u32>().is_ok() {
        format!(
            "{asked}file='{}'\"${{HOOK_TEST_RECORD:-}}\"\n{{ read -r now < \"$file\"; }} 2>/dev/null || now=1000\necho $((now + {step})) > \"$file\"\necho \"$now\"\n",
            scratch.path("clock").display()
        )
    } else {
        format!("{asked}echo '{step}'\n")
    };
    scratch.program_on_path("date", &body)
}

/// A first stop reaches the program, whose answer is the shim's; a second
/// one in a row does not.
///
/// Scenario: a stand-in for the tool that blocks the stop; a first stop
/// whose last message quotes the flag of a second one; then a stop that the
/// harness marks as already continued.
///
/// Expected behavior:
/// - the first stop exits 0 and prints the stand-in's reply, whole;
/// - the second exits 0 and prints nothing;
/// - the stand-in was started once in all, with `hook stop --host claude`.
#[test]
fn a_first_stop_reaches_the_program_and_a_second_does_not() {
    let scratch = Scratch::new("stop").expect("the scratch folder is made");
    let block = r#"{"decision":"block","reason":"one finding"}"#;
    scratch
        .tool(&format!("printf '%s\\n' '{block}'"))
        .expect("the stand-in is written");
    quick(&scratch).expect("the stand-in is written");

    let first = scratch
        .run("stop", &first_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");
    let second = scratch
        .run("stop", &second_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(first.code, Some(0), "{}", first.err);
    assert_eq!(first.out, format!("{block}\n"));
    assert_eq!((second.code, second.out.as_str()), (Some(0), ""));
    assert_eq!(scratch.started(), ["hook stop --host claude"]);
}

/// A program that did not end by itself is told as it ended: by its
/// status, and by no limit that the watch did not reach.
///
/// Scenario: a first stop with a stand-in for the tool that ends itself at
/// once with the signal the watch sends at the limit; with one that ends
/// itself with another signal; and with one that ends with exit 3; each in
/// a folder of its own, the three beside each other.
///
/// Expected behavior:
/// - each run exits 0, so that the stop is told and nothing is blocked;
/// - after the watch's signal sent by the program itself, the context gives
///   the status 142 and names no limit: the watch sent nothing;
/// - after another signal, it gives the status 143;
/// - after exit 3, it gives the status 3.
#[test]
fn a_program_that_did_not_end_by_itself_is_told_as_it_ended() {
    let ended = |(name, then): (&str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        scratch.tool(then).expect("the stand-in is written");
        quick(&scratch).expect("the stand-in is written");
        scratch
            .run("stop", &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs")
    };
    let scenes = vec![
        ("ended-by-the-limits-signal", "kill -s ALRM $$"),
        ("ended-by-another", "kill -s TERM $$"),
        ("ended-by-itself", "exit 3"),
    ];

    let mut gave = beside(scenes, &ended).into_iter();
    let by_its_own = gave.next().expect("the first scene ran");
    let by_another = gave.next().expect("the second scene ran");
    let by_itself = gave.next().expect("the third scene ran");

    assert_eq!(by_its_own.code, Some(0));
    assert_eq!(by_its_own.out, told("the program ended with status 142"));
    assert_eq!(by_another.code, Some(0));
    assert_eq!(by_another.out, told("the program ended with status 143"));
    assert_eq!(by_itself.code, Some(0));
    assert_eq!(by_itself.out, told("the program ended with status 3"));
}

/// At its limit the shim tells the program to end, and after its grace it
/// ends for good one that has not.
///
/// Scenario: a first stop given a limit of 3 s and a grace of 5 s, with a
/// `date` that goes on by one second at each call, and a `sleep` that
/// records each nap of the watch, waits until the program says that it is
/// ready, and ends at once for the first three naps; with a program that
/// says that it is ready, runs for twenty seconds and ends at the signal
/// the watch sends, where each nap after the third takes a fifth of a
/// second, so that the program has ended before the watch looks again; in
/// a folder of its own, with one that holds that signal back before it
/// says so, where every nap ends at once, since there the watch counts its
/// naps and waits on no end; and, in a third folder, with that one again
/// and a grace of 0 s; the three beside each other.
///
/// Expected behavior:
/// - each run exits 0;
/// - the program that ends at the signal is told as ended after 3 s, and
///   the watch napped 3 to 7 times in all;
/// - the program that holds the signal back is told as not having ended
///   when it was told to after 3 s, and as ended 5 s later, and the watch
///   napped 8 times: it ended the program at its ninth look, each look a
///   second after the one before;
/// - with no grace, that program is told as ended 1 s later, by the one nap
///   between the two signals, and the watch napped 4 times: it sent the
///   first signal at its fourth look, when 3 s had passed and not before or
///   after, and ended the program at its fifth.
#[test]
fn at_its_limit_the_shim_tells_the_program_to_end_and_ends_one_that_has_not() {
    let limited = |(name, first, words, after): (&str, &str, &str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let (naps, ready) = (scratch.path("naps"), scratch.path("ready"));
        scratch
            .tool(&format!(
                "{first}: > '{}'\nexec /bin/sleep 20",
                ready.display()
            ))
            .expect("the stand-in is written");
        clock(&scratch, "1").expect("the stand-in is written");
        scratch
            .program_on_path(
                "sleep",
                &format!(
                    "echo nap >> '{naps}'\nw=0\nwhile [ ! -e '{ready}' ] && [ \"$w\" -lt 100 ]; do /bin/sleep 0.05; w=$((w + 1)); done\nn=0\nwhile read -r line; do n=$((n + 1)); done < '{naps}'\n[ \"$n\" -le 3 ] || {after}\n",
                    naps = naps.display(),
                    ready = ready.display()
                ),
            )
            .expect("the stand-in is written");
        let ran = scratch
            .run(words, &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs");
        let napped = fs::read_to_string(naps).map_or(0, |text| text.lines().count());
        (ran, napped)
    };
    let scenes = vec![
        ("ended-at-the-limit", "", "stop 3 5", "/bin/sleep 0.2"),
        ("ended-after-the-grace", "trap '' ALRM\n", "stop 3 5", ":"),
        ("ended-with-no-grace", "trap '' ALRM\n", "stop 3 0", ":"),
    ];

    let mut gave = beside(scenes, &limited).into_iter();
    let (at_the_limit, napped_to_the_limit) = gave.next().expect("the first scene ran");
    let (after_the_grace, napped_to_the_end) = gave.next().expect("the second scene ran");
    let (with_no_grace, napped_with_no_grace) = gave.next().expect("the third scene ran");

    assert_eq!(at_the_limit.code, Some(0));
    assert_eq!(at_the_limit.out, told("it was ended after 3 s"));
    assert!(
        (3..=7).contains(&napped_to_the_limit),
        "{napped_to_the_limit}"
    );
    assert_eq!(after_the_grace.code, Some(0));
    assert_eq!(
        after_the_grace.out,
        told("it did not end when it was told to after 3 s, and was ended 5 s later")
    );
    assert_eq!(napped_to_the_end, 8);
    assert_eq!(with_no_grace.code, Some(0));
    assert_eq!(
        with_no_grace.out,
        told("it did not end when it was told to after 3 s, and was ended 1 s later")
    );
    assert_eq!(napped_with_no_grace, 4);
}

/// The limit is by the clock, and not by a count of naps.
///
/// Scenario: a first stop given a limit of 100 s and a grace of 1,000 s,
/// with a `date` that goes on by a minute at each call, a `sleep` that
/// records each nap and takes a fifth of a second, and a program that runs
/// for twenty seconds and ends at the signal the watch sends.
///
/// Expected behavior:
/// - the run exits 0, and the program is told as ended after 2 s, by the
///   naps that the watch took: it sent the signal at its third look, two
///   minutes after its first by the clock;
/// - the watch napped once more at least before it saw the program gone:
///   three times or more, and fewer than the hundred naps of a limit that
///   is counted in naps alone.
#[test]
fn the_limit_is_by_the_clock_and_not_by_a_count_of_naps() {
    let scratch = Scratch::new("stop-by-the-clock").expect("the scratch folder is made");
    let naps = scratch.path("naps");
    scratch
        .tool("exec /bin/sleep 20")
        .expect("the stand-in is written");
    clock(&scratch, "60").expect("the stand-in is written");
    scratch
        .program_on_path(
            "sleep",
            &format!("echo nap >> '{}'\n/bin/sleep 0.2\n", naps.display()),
        )
        .expect("the stand-in is written");

    let ran = scratch
        .run("stop 100 1000", &first_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");

    let napped = fs::read_to_string(naps).map_or(0, |text| text.lines().count());
    assert_eq!(ran.code, Some(0));
    assert_eq!(ran.out, told("it was ended after 2 s"));
    assert!((3..100).contains(&napped), "{napped}");
}

/// With the machine's own clock and its own nap, a program that outlives a
/// limit of one second is told to end.
///
/// Scenario: a first stop given a limit of 1 s and a grace of 30 s, with
/// the machine's own `date` and a `sleep` that is the machine's own, and a
/// program that runs for twenty seconds and ends at the signal the watch
/// sends.
///
/// Expected behavior:
/// - the run exits 0, and the program is told as ended after 1 s.
#[test]
fn the_watch_reads_the_machines_own_clock() {
    let scratch = Scratch::new("stop-own-clock").expect("the scratch folder is made");
    scratch
        .tool("exec /bin/sleep 20")
        .expect("the stand-in is written");
    scratch
        .program_on_path("sleep", "exec /bin/sleep \"$@\"\n")
        .expect("the stand-in is written");

    let ran = scratch
        .run("stop 1 30", &first_stop(), &scratch.with_machine(), &[])
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0));
    assert_eq!(ran.out, told("it was ended after 1 s"));
}

/// A limit or a grace that is no whole number of seconds is refused.
///
/// Scenario: a first stop given `soon` as its limit, and one given `1.5` as
/// its grace, with a stand-in for the tool.
///
/// Expected behavior:
/// - each run exits 2 and prints nothing on standard output;
/// - each says on standard error what the two words are;
/// - the stand-in for the tool was not started.
#[test]
fn a_limit_that_is_no_whole_number_of_seconds_is_refused() {
    let scratch = Scratch::new("stop-no-number").expect("the scratch folder is made");
    scratch.tool("exit 0").expect("the stand-in is written");

    for words in ["stop soon 5", "stop 100 1.5"] {
        let ran = scratch
            .run(words, &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs");

        assert_eq!((ran.code, ran.out.as_str()), (Some(2), ""), "{words}");
        assert_eq!(
            ran.err,
            "hook.sh: `stop` takes its limit and its grace as two whole numbers of seconds.\n",
            "{words}"
        );
    }
    assert_eq!(scratch.started(), Vec::<String>::new());
}

/// A stop that cannot be judged says so, and blocks nothing.
///
/// Scenario: a first stop with nothing on `PATH`, so that git gives no
/// answer.
///
/// Expected behavior:
/// - the run exits 0;
/// - it prints the context that `verify` did not run, since the checkout
///   was not found, with the command to run in the checkout.
#[test]
fn a_stop_that_cannot_be_judged_says_so() {
    let scratch = Scratch::new("stop-no-git").expect("the scratch folder is made");

    let ran = scratch
        .run("stop", &first_stop(), &scratch.nothing(), &[])
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0));
    assert_eq!(
        ran.out,
        "{\"hookSpecificOutput\":{\"additionalContext\":\"`verify` did not run at this stop: git gave no answer in the current folder or in the folder the session started in, so this repository's checkout was not found. Run `cargo xtask verify --fast` in the checkout before you finish, and mend what it finds.\",\"hookEventName\":\"Stop\"}}\n"
    );
}

/// A stop leaves nothing behind: no nap of its watch is still running once
/// the shim has ended.
///
/// Scenario: a first stop, twenty times with a program that the system
/// cannot start, so that it has ended before the watch looks, or as it
/// does; and twenty times, in a folder of its own, with a program that ends
/// once a nap of the watch has recorded its start; the forty beside each
/// other. `date` goes on by one second at each call, and `sleep` is a
/// stand-in that records its start, takes about three tenths of a second,
/// and then records that it ran its step, or, if a file of its run has
/// appeared by then, that it outlived its stop. Each run is
/// waited for until the shim and every program that it started have ended;
/// once the shim itself has ended, the run's file is made.
///
/// Expected behavior:
/// - each run exits 0;
/// - no nap outlived its stop: none was still running once its shim had
///   ended.
#[test]
fn a_stop_whose_program_has_ended_leaves_nothing_behind() {
    let at_once = Scratch::new("stop-ends-at-once").expect("the scratch folder is made");
    let program = at_once.program();
    fs::create_dir_all(program.parent().expect("the program has a folder"))
        .expect("the program's folder is made");
    fs::write(&program, "#!/nonexistent/interpreter\n").expect("the program is written");
    fs::set_permissions(&program, fs::Permissions::from_mode(0o755))
        .expect("the program may be started");
    let in_a_nap = Scratch::new("stop-ends-in-a-nap").expect("the scratch folder is made");
    in_a_nap
        .tool(&format!(
            "n=0\nwhile [ ! -e '{}'\"$HOOK_TEST_RECORD\" ] && [ \"$n\" -lt 200 ]; do /bin/sleep 0.05; n=$((n + 1)); done\nexit 0",
            in_a_nap.path("naps").display()
        ))
        .expect("the stand-in is written");
    for scratch in [&at_once, &in_a_nap] {
        clock(scratch, "1").expect("the stand-in is written");
        scratch
            .program_on_path(
                "sleep",
                &format!(
                    "echo started >> '{naps}'\"$HOOK_TEST_RECORD\"\nn=0\nwhile [ ! -e '{release}'\"$HOOK_TEST_RECORD\" ] && [ \"$n\" -lt 6 ]; do /bin/sleep 0.05; n=$((n + 1)); done\nif [ -e '{release}'\"$HOOK_TEST_RECORD\" ]; then echo outlived; else echo 'ran its step'; fi >> '{naps}'\"$HOOK_TEST_RECORD\"\n",
                    naps = scratch.path("naps").display(),
                    release = scratch.path("release").display(),
                ),
            )
            .expect("the stand-in is written");
    }
    let runs: Vec<(&Scratch, String)> = (0..20)
        .map(|at| (&at_once, format!("-{at}")))
        .chain((0..20).map(|at| (&in_a_nap, format!("-{at}"))))
        .collect();

    let stopped = |(scratch, run): &(&Scratch, String)| -> std::io::Result<(Option<i32>, String)> {
        let vars = [("HOOK_TEST_RECORD", run.as_str())];
        let path = scratch.with_machine();
        let ran = scratch.run_to_the_last(
            "stop",
            &first_stop(),
            &path,
            &vars,
            |_| Ok(()),
            || fs::write(scratch.path(&format!("release{run}")), ""),
        )?;
        let nap = fs::read_to_string(scratch.path(&format!("naps{run}"))).unwrap_or_default();
        Ok((ran.code, nap))
    };
    let gave = beside(runs.iter().collect(), &stopped);

    for ((_, run), gave) in runs.iter().zip(gave) {
        let (code, nap) = gave.expect("the shim runs");
        assert_eq!(code, Some(0), "{run}");
        assert!(!nap.contains("outlived"), "{run}: {nap}");
    }
}
