// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the shim hands to the program, and how it finds the checkout.

use std::os::unix::fs::symlink;

use crate::hook::shim::{DENIED, Scratch, shell_call, write_call};

/// A judged line and an unattended write reach the program, and its answer
/// is the shim's.
///
/// Scenario: a stand-in for the tool that denies every call; a forced push;
/// a write under `dontAsk`, under `bypassPermissions`, under a mode the
/// harness does not have, and under `dontAsk` with a key named
/// `permission_mode` and valued `default` inside the call's own input.
///
/// Expected behavior:
/// - each run exits 0 and prints the stand-in's reply, whole;
/// - the stand-in was started once for each, with `hook shell --host claude`
///   for the command and `hook edit --host claude` for each write.
#[test]
fn a_judged_line_and_an_unattended_write_reach_the_program() {
    let scratch = Scratch::new("reaches").expect("the scratch folder is made");
    scratch
        .tool(&format!("printf '%s\\n' '{DENIED}'"))
        .expect("the stand-in is written");
    let calls = [
        ("shell", shell_call("git push --force")),
        ("edit", write_call("dontAsk", None)),
        ("edit", write_call("bypassPermissions", None)),
        ("edit", write_call("manual", None)),
        (
            "edit",
            write_call("dontAsk", Some(("permission_mode", "default"))),
        ),
    ];

    for (event, input) in &calls {
        let ran = scratch
            .run(event, input, &scratch.stand_ins(), &[])
            .expect("the shim runs");

        assert_eq!(ran.code, Some(0), "{input}: {}", ran.err);
        assert_eq!(ran.out, format!("{DENIED}\n"), "{input}");
    }
    assert_eq!(
        scratch.started(),
        [
            "hook shell --host claude",
            "hook edit --host claude",
            "hook edit --host claude",
            "hook edit --host claude",
            "hook edit --host claude",
        ]
    );
}

/// A program that gives no answer refuses the call.
///
/// Scenario: a stand-in for the tool that ends with exit 1 and prints
/// nothing, given a forced push.
///
/// Expected behavior:
/// - the run exits 2, which refuses the call;
/// - standard output is empty, and standard error says that the guard
///   ended with status 1 and names the shim's own build.
#[test]
fn a_program_that_gives_no_answer_refuses_the_call() {
    let scratch = Scratch::new("no-answer").expect("the scratch folder is made");
    scratch.tool("exit 1").expect("the stand-in is written");

    let ran = scratch
        .run(
            "shell",
            &shell_call("git push --force"),
            &scratch.stand_ins(),
            &[],
        )
        .expect("the shim runs");

    assert_eq!(ran.code, Some(2));
    assert_eq!(ran.out, "");
    assert_eq!(
        ran.err,
        "The guard ended with status 1 and gave no answer, so it refuses this call and does not pass it unjudged. Run `sh .claude/hooks/hook.sh build` and make the call again; if it is refused again, report the line above.\n"
    );
}

/// The real program reads the call from the shim, and its refusal comes
/// back whole.
///
/// Scenario: the tool's own program, as cargo built it for this test, at
/// the cache's path; a commit with `--no-verify` given to the shim.
///
/// Expected behavior:
/// - the run exits 0;
/// - standard output is the one object that denies the call, with the
///   guard's own reason for a skipped hook.
#[test]
fn the_real_program_reads_the_call_from_the_shim() {
    let scratch = Scratch::new("real-program").expect("the scratch folder is made");
    let program = scratch.program();
    std::fs::create_dir_all(program.parent().expect("the program has a folder"))
        .expect("the program's folder is made");
    symlink(env!("CARGO_BIN_EXE_xtask"), &program).expect("the program is linked");

    let ran = scratch
        .run(
            "shell",
            &shell_call("git commit --no-verify -m x"),
            &scratch.stand_ins(),
            &[],
        )
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(
        ran.out,
        "{\"hookSpecificOutput\":{\"hookEventName\":\"PreToolUse\",\"permissionDecision\":\"deny\",\"permissionDecisionReason\":\"`--no-verify` skips git's own hooks, which judge a change before it leaves the machine. Run the same command without `--no-verify`, and mend what the hook reports.\"}}\n"
    );
}

/// Where the current folder is no checkout of this repository, the folder
/// the session started in is asked.
///
/// Scenario: a `git` that answers only when it is asked with `-C` and the
/// project's folder; a forced push given to the shim from another folder,
/// with `CLAUDE_PROJECT_DIR` naming the checkout.
///
/// Expected behavior:
/// - the run exits 0 and prints the stand-in's reply: the program for the
///   project's checkout was found and started.
#[test]
fn the_folder_the_session_started_in_is_asked_when_the_current_one_gives_no_answer() {
    let scratch = Scratch::new("project-folder").expect("the scratch folder is made");
    let project = scratch.path("checkout").display().to_string();
    scratch
        .program_on_path(
            "git",
            &format!(
                "case \"$*\" in\n\"-C {project} rev-parse\"*) printf '%s\\n' '{project}' aaaa bbbb cccc ;;\n*) exit 128 ;;\nesac\n"
            ),
        )
        .expect("the stand-in is written");
    scratch
        .tool(&format!("printf '%s\\n' '{DENIED}'"))
        .expect("the stand-in is written");

    let ran = scratch
        .run_in(
            &scratch.path("nothing"),
            "shell",
            &shell_call("git push --force"),
            &scratch.stand_ins(),
            &[("CLAUDE_PROJECT_DIR", &project)],
        )
        .expect("the shim runs");

    assert_eq!(ran.code, Some(0), "{}", ran.err);
    assert_eq!(ran.out, format!("{DENIED}\n"));
}

/// Where git gives no answer, a guard refuses and says so.
///
/// Scenario: with nothing on `PATH`, so that git cannot be asked: a forced
/// push, and a write under `dontAsk`; then a session's start.
///
/// Expected behavior:
/// - the push and the write exit 2, print nothing on standard output, and
///   say on standard error that the checkout was not found;
/// - the start exits 0 and says the same as context.
#[test]
fn where_git_gives_no_answer_a_guard_refuses_and_says_so() {
    let scratch = Scratch::new("no-git").expect("the scratch folder is made");
    let nowhere = "git gave no answer in the current folder or in the folder the session started in, so this repository's checkout was not found";

    for (event, input) in [
        ("shell", shell_call("git push --force")),
        ("edit", write_call("dontAsk", None)),
    ] {
        let ran = scratch
            .run(event, &input, &scratch.nothing(), &[])
            .expect("the shim runs");

        assert_eq!(ran.code, Some(2), "{event}");
        assert_eq!(ran.out, "", "{event}");
        assert!(
            ran.err.ends_with(&format!(
                "The guard refuses this call and does not pass it unjudged: {nowhere}. Make the call in the checkout, with git on `PATH`.\n"
            )),
            "{}",
            ran.err
        );
    }
    let start = scratch
        .run("start", "{}", &scratch.nothing(), &[])
        .expect("the shim runs");
    assert_eq!(start.code, Some(0));
    assert_eq!(
        start.out,
        format!("The hooks of this repository cannot judge here: {nowhere}.\n")
    );
}
