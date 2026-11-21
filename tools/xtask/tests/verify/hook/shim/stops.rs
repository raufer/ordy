// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stop through the shim: what the program answers, what the shim says
//! when the program did not end by itself, the shim's own limit, and that
//! nothing of a stop outlives it.

use std::fs;
use std::io::Read;
use std::os::unix::fs::PermissionsExt;

use crate::hook::shim::{Scratch, beside, first_stop, second_stop};

/// What the shim tells a stop whose `verify` did not run to its end.
fn told(why: &str) -> String {
    format!(
        "{{\"hookSpecificOutput\":{{\"additionalContext\":\"`verify` did not run to its end at this stop: {why}. Run `cargo xtask verify --fast` before you finish, and mend what it finds.\",\"hookEventName\":\"Stop\"}}}}\n"
    )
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

/// At its own limit the shim tells the program to end, and ends for good
/// one that does not.
///
/// Scenario: a first stop with a `sleep` that records each nap of the
/// watch, ends at once for the first hundred, so that the limit's seconds
/// pass in no time, and takes a tenth of a second after them; with a
/// program that runs for twenty seconds and ends at the signal the watch
/// sends, and, in a folder of its own, with one that holds that signal
/// back; the two beside each other.
///
/// Expected behavior:
/// - each run exits 0;
/// - the program that ends at the signal is told as ended after 100 s, and
///   the watch napped 100 times before it sent the signal, and 105 times at
///   most in all;
/// - the program that holds the signal back is told as not having ended
///   when it was told to after 100 s, and as ended 5 s later, and the watch
///   napped 105 times: the limit and the grace, one second each.
#[test]
fn at_its_limit_the_shim_tells_the_program_to_end_and_ends_one_that_does_not() {
    let limited = |(name, then): (&str, &str)| {
        let scratch = Scratch::new(name).expect("the scratch folder is made");
        let naps = scratch.path("naps");
        scratch.tool(then).expect("the stand-in is written");
        scratch
            .program_on_path(
                "sleep",
                &format!(
                    "echo nap >> '{naps}'\nn=0\nwhile read -r line; do n=$((n + 1)); done < '{naps}'\n[ \"$n\" -le 100 ] || /bin/sleep 0.1\n",
                    naps = naps.display()
                ),
            )
            .expect("the stand-in is written");
        let ran = scratch
            .run("stop", &first_stop(), &scratch.with_machine(), &[])
            .expect("the shim runs");
        let napped = fs::read_to_string(naps).map_or(0, |text| text.lines().count());
        (ran, napped)
    };
    let scenes = vec![
        ("ended-at-the-limit", "exec /bin/sleep 20"),
        ("ended-after-the-grace", "trap '' ALRM\nexec /bin/sleep 20"),
    ];

    let mut gave = beside(scenes, &limited).into_iter();
    let (at_the_limit, napped_to_the_limit) = gave.next().expect("the first scene ran");
    let (after_the_grace, napped_to_the_end) = gave.next().expect("the second scene ran");

    assert_eq!(at_the_limit.code, Some(0));
    assert_eq!(at_the_limit.out, told("it was ended after 100 s"));
    assert!(
        (100..=105).contains(&napped_to_the_limit),
        "{napped_to_the_limit}"
    );
    assert_eq!(after_the_grace.code, Some(0));
    assert_eq!(
        after_the_grace.out,
        told("it did not end when it was told to after 100 s, and was ended 5 s later")
    );
    assert_eq!(napped_to_the_end, 105);
}

/// A watch that cannot nap ends, and the program runs to its own end.
///
/// Scenario: a first stop with no `sleep` on `PATH`, and a stand-in for the
/// tool that records the signal the watch sends at the limit if it gets
/// it, runs for a second, and then blocks the stop.
///
/// Expected behavior:
/// - the stop exits 0 and prints the stand-in's reply, whole: the program
///   ran to its end;
/// - the program was sent no signal: a watch that cannot count the time
///   does not take a hundred failed naps for a hundred seconds.
#[test]
fn a_watch_that_cannot_nap_ends_and_the_program_runs_to_its_own_end() {
    let scratch = Scratch::new("stop-no-sleep").expect("the scratch folder is made");
    let block = r#"{"decision":"block","reason":"one finding"}"#;
    let alarmed = scratch.path("alarmed");
    scratch
        .tool(&format!(
            "trap \"echo alarmed >> '{}'; exit 9\" ALRM\nn=0\nwhile [ \"$n\" -lt 20 ]; do /bin/sleep 0.05; n=$((n + 1)); done\nprintf '%s\\n' '{block}'",
            alarmed.display()
        ))
        .expect("the stand-in is written");

    let ran = scratch
        .run("stop", &first_stop(), &scratch.stand_ins(), &[])
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(ran.out, format!("{block}\n"));
    assert!(!alarmed.exists());
}

/// A watch that is never told ends by itself once the program has ended.
///
/// Scenario: a first stop whose shim is ended, once its program runs, by
/// the signal that no program can answer, so that it tells its watch
/// nothing; the program then ends. `sleep` is a stand-in that records each
/// nap and takes a tenth of a second. The run is waited for until every
/// program that the stop started has ended.
///
/// Expected behavior:
/// - the shim ended by the signal, with no exit of its own;
/// - the watch napped fewer than 100 times: it ended by itself, short of
///   its limit, and so sent the program no signal.
#[test]
fn a_watch_that_is_never_told_ends_by_itself_once_the_program_has_ended() {
    let scratch = Scratch::new("stop-shim-ended").expect("the scratch folder is made");
    let (naps, release) = (scratch.path("naps"), scratch.path("release"));
    scratch
        .tool(&format!(
            "echo running\nn=0\nwhile [ ! -e '{}' ] && [ \"$n\" -lt 200 ]; do /bin/sleep 0.05; n=$((n + 1)); done\nexit 0",
            release.display()
        ))
        .expect("the stand-in is written");
    scratch
        .program_on_path(
            "sleep",
            &format!("echo nap >> '{}'\n/bin/sleep 0.1\n", naps.display()),
        )
        .expect("the stand-in is written");

    let ran = scratch
        .run_to_the_last(
            "stop",
            &first_stop(),
            &scratch.with_machine(),
            &[],
            |shim| {
                let mut byte = [0_u8; 1];
                if let Some(out) = shim.stdout.as_mut() {
                    while out.read(&mut byte)? == 1 && byte != *b"\n" {}
                }
                shim.kill()
            },
            || fs::write(&release, ""),
        )
        .expect("the shim runs");

    let napped = fs::read_to_string(naps).map_or(0, |text| text.lines().count());
    assert_eq!(ran.code, None);
    assert!(napped < 100, "{napped}");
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
/// the shim has ended, and a watch that is told ends its nap.
///
/// Scenario: a first stop, twenty times with a program that the system
/// cannot start, so that it has ended before the watch naps, or as it
/// starts to; and twenty times, in a folder of its own, with a program that
/// ends once the watch's nap has recorded its start; the forty beside each
/// other. `sleep` is a stand-in that records its start, takes about a
/// second, as the nap does, and then records that it ran its step, or, if
/// a file of its run has appeared by then, that it outlived its stop. Each
/// run is waited for until the shim and every program that it started have
/// ended; once the shim itself has ended, the run's file is made.
///
/// Expected behavior:
/// - each run exits 0;
/// - no nap outlived its stop: none was still running once its shim had
///   ended, whether the watch ended it or let its step run out;
/// - of the twenty stops whose program ends during a nap, at least one
///   shows one nap, which started and did not run its step: the watch,
///   once told, ended it.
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
        scratch
            .program_on_path(
                "sleep",
                &format!(
                    "echo started >> '{naps}'\"$HOOK_TEST_RECORD\"\nn=0\nwhile [ ! -e '{release}'\"$HOOK_TEST_RECORD\" ] && [ \"$n\" -lt 20 ]; do /bin/sleep 0.05; n=$((n + 1)); done\nif [ -e '{release}'\"$HOOK_TEST_RECORD\" ]; then echo outlived; else echo 'ran its step'; fi >> '{naps}'\"$HOOK_TEST_RECORD\"\n",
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
    let gave: Vec<(Option<i32>, String)> = beside(runs.iter().collect(), &stopped)
        .into_iter()
        .map(|gave| gave.expect("the shim runs"))
        .collect();

    for ((_, run), (code, nap)) in runs.iter().zip(&gave) {
        assert_eq!(*code, Some(0), "{run}");
        assert!(!nap.contains("outlived"), "{run}: {nap}");
    }
    let during_a_nap = gave.get(20..).unwrap_or_default();
    let ended_by_the_watch = during_a_nap
        .iter()
        .filter(|(_, nap)| nap == "started\n")
        .count();
    assert!(ended_by_the_watch >= 1, "{during_a_nap:?}");
}
