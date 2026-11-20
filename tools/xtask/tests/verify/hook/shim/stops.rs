// SPDX-License-Identifier: MIT OR Apache-2.0
//! A stop through the shim: what the program answers, and what the shim
//! says when the program did not end by itself.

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

/// A program that did not end by itself is told as it ended: at the time
/// limit only when the watch's own signal ended it.
///
/// Scenario: a first stop with a stand-in for the tool that ends itself
/// with the signal the watch sends at the limit; with one that ends itself
/// with another signal; and with one that ends with exit 3; each in a
/// folder of its own, the three beside each other.
///
/// Expected behavior:
/// - each run exits 0, so that the stop is told and nothing is blocked;
/// - after the watch's signal, the context says that `verify` was ended
///   after 100 s;
/// - after another signal, it gives the status 143 and names no limit;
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
        ("ended-at-the-limit", "kill -s ALRM $$"),
        ("ended-by-another", "kill -s TERM $$"),
        ("ended-by-itself", "exit 3"),
    ];

    let mut gave = beside(scenes, &ended).into_iter();
    let at_the_limit = gave.next().expect("the first scene ran");
    let by_another = gave.next().expect("the second scene ran");
    let by_itself = gave.next().expect("the third scene ran");

    assert_eq!(at_the_limit.code, Some(0));
    assert_eq!(at_the_limit.out, told("it was ended after 100 s"));
    assert_eq!(by_another.code, Some(0));
    assert_eq!(by_another.out, told("the program ended with status 143"));
    assert_eq!(by_itself.code, Some(0));
    assert_eq!(by_itself.out, told("the program ended with status 3"));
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
