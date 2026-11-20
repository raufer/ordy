// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask hook`, end to end over the fake machine: each recorded input
//! of the harness on standard input, and the reply that it owes on standard
//! output. The stops are in `hook_stop.rs`.
//!
//! `cases/hook/` holds the inputs in the form that Claude Code documents for
//! each event, and the replies written from the rules of
//! `tools/xtask/src/hook/`: a file is cut at each line that opens with
//! `=== `, and the word after it names the part.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, run};

pub(crate) const STOP: &str = include_str!("cases/hook/stop.txt");
const SHELL: &str = include_str!("cases/hook/shell.txt");
const EDIT: &str = include_str!("cases/hook/edit.txt");
pub(crate) const START: &str = include_str!("cases/hook/start.txt");

/// The parts of a case, each with the words after `=== ` and its text.
fn parts(case: &'static str) -> Vec<(&'static str, String)> {
    let mut parts: Vec<(&'static str, String)> = Vec::new();
    for line in case.lines() {
        if let Some(name) = line.strip_prefix("=== ") {
            parts.push((name, String::new()));
        } else if let Some((_, text)) = parts.last_mut() {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(line);
        }
    }
    parts
}

/// The one part of a case that is named `name`.
pub(crate) fn part(case: &'static str, name: &str) -> String {
    let found: Vec<String> = parts(case)
        .into_iter()
        .filter(|(part, _)| *part == name)
        .map(|(_, text)| text)
        .collect();
    assert_eq!(found.len(), 1, "one part is named `{name}`");
    found.into_iter().next().unwrap_or_default()
}

/// Each call of a case with the reply under it: no line for a call that goes
/// ahead.
fn calls(case: &'static str) -> Vec<(String, Vec<String>)> {
    let parts = parts(case);
    let names: Vec<&str> = parts.iter().map(|(name, _)| *name).collect();
    assert!(
        names.chunks(2).all(|pair| pair == ["call", "reply"]),
        "each call has its reply under it"
    );
    parts
        .chunks(2)
        .filter_map(|pair| match pair {
            [(_, call), (_, reply)] => {
                Some((call.clone(), reply.lines().map(str::to_owned).collect()))
            }
            _ => None,
        })
        .collect()
}

/// Each recorded call of a shell command gets the reply under it.
///
/// Scenario: fifteen calls of the `Bash` tool with `main` checked out: ten
/// that the guard refuses, one for each kind of refusal and its variants,
/// and five that go ahead.
///
/// Expected behavior:
/// - each refused call is denied, in the one object the harness reads, with
///   what to run instead;
/// - each call that goes ahead gets no output at all;
/// - the program exits 0 for each.
#[test]
fn each_recorded_shell_call_gets_its_reply() {
    let calls = calls(SHELL);
    assert_eq!(calls.len(), 15);
    assert_eq!(
        calls.iter().filter(|(_, reply)| reply.is_empty()).count(),
        5
    );

    for (call, reply) in calls {
        let fake = Fake::clean()
            .answering("git symbolic-ref", exits(0, "main\n"))
            .with_input(&call);

        let run = run("hook shell --host claude", &fake);

        assert_eq!(run.exit, Exit::Clean, "{call}");
        assert_eq!(run.out, reply, "{call}");
    }
}

/// The branch checked out is read for a push alone, and decides a push that
/// names none.
///
/// Scenario: the recorded `git push`, with `topic` checked out, then where
/// git cannot say which branch is; and the recorded call that names no
/// push.
///
/// Expected behavior:
/// - on `topic` the push goes ahead;
/// - with no branch known it is denied as naming no branch;
/// - git was asked for the branch for the push, and not for the other call.
#[test]
fn the_branch_checked_out_decides_a_push_that_names_none() {
    let calls = calls(SHELL);
    let push = &calls
        .iter()
        .find(|(call, _)| call.contains(r#""command":"git push""#))
        .expect("the bare push is recorded")
        .0;
    let listing = &calls.last().expect("the last call is recorded").0;

    let fake = Fake::clean()
        .answering("git symbolic-ref", exits(0, "topic\n"))
        .with_input(push);
    assert_eq!(
        run("hook shell --host claude", &fake).out,
        Vec::<String>::new()
    );
    assert!(fake.ran("git symbolic-ref --quiet --short HEAD"));

    let fake = Fake::clean()
        .answering("git symbolic-ref", exits(128, ""))
        .with_input(push);
    assert_eq!(
        run("hook shell --host claude", &fake).out,
        [
            r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"The push names no branch, and the branch that is checked out could not be read, so it may write to `main`. Name the branch, as in `git push origin HEAD:<branch>`."}}"#
        ]
    );

    let fake = Fake::clean().with_input(listing);
    assert_eq!(
        run("hook shell --host claude", &fake).out,
        Vec::<String>::new()
    );
    assert!(!fake.ran(""));
}

/// A guard that cannot read its call refuses it.
///
/// Scenario: the hook of a shell command and the hook of an edit, each with
/// no standard input.
///
/// Expected behavior:
/// - each denies the call, in the one object the harness reads, and says
///   that a call it cannot read is refused;
/// - the program exits 0, so that the object is what the harness reads.
#[test]
fn a_guard_that_cannot_read_its_call_refuses_it() {
    for event in ["shell", "edit"] {
        let run = run(&format!("hook {event} --host claude"), &Fake::clean());

        assert_eq!(run.exit, Exit::Clean);
        assert_eq!(
            run.out,
            [
                r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"The guard could not read the call that the harness gave it: standard input cannot be read (Bad file descriptor). A call that it cannot read is refused. Make the call again; if it is refused again, run `cargo xtask hook shell --host claude` with the call on standard input, and report what it prints."}}"#
            ],
            "{event}"
        );
    }
}

/// Each recorded write gets the reply under it.
///
/// Scenario: seven calls of `Edit` and `Write` in the repository at `/r`:
/// three writes to a file that judges a change in a session that asks
/// nobody, the same file in two sessions that count as attended, a document,
/// and a file outside the repository.
///
/// Expected behavior:
/// - the first three are denied, each naming the file, its entry of the
///   list and the session a person attends;
/// - the other four get no output at all;
/// - the program exits 0 for each.
#[test]
fn each_recorded_write_gets_its_reply() {
    let calls = calls(EDIT);
    assert_eq!(calls.len(), 7);
    assert_eq!(
        calls.iter().filter(|(_, reply)| reply.is_empty()).count(),
        4
    );

    for (call, reply) in calls {
        let fake = Fake::clean().in_git("", "").with_input(&call);

        let run = run("hook edit --host claude", &fake);

        assert_eq!(run.exit, Exit::Clean, "{call}");
        assert_eq!(run.out, reply, "{call}");
    }
}

/// A write whose repository cannot be found is refused where nobody is
/// asked, and goes ahead where a person is.
///
/// Scenario: outside a git repository, the recorded write to the tool's
/// source under `dontAsk`, and the same write under `default`.
///
/// Expected behavior:
/// - the first is denied, since the guard cannot tell whether the file
///   judges a change;
/// - the second gets no output.
#[test]
fn a_write_whose_repository_cannot_be_found_is_refused_where_nobody_is_asked() {
    let calls = calls(EDIT);
    let unattended = &calls[0].0;
    let attended = &calls[3].0;

    let fake = Fake::clean().with_input(unattended);
    assert_eq!(
        run("hook edit --host claude", &fake).out,
        [
            r#"{"hookSpecificOutput":{"hookEventName":"PreToolUse","permissionDecision":"deny","permissionDecisionReason":"The guard could not find the root of the repository that holds `/r/tools/xtask/src/lib.rs`, so it cannot tell whether the file judges a change, and this session asks nobody before it writes. Make this change in a session that a person attends."}}"#
        ]
    );

    let fake = Fake::clean().with_input(attended);
    assert_eq!(
        run("hook edit --host claude", &fake).out,
        Vec::<String>::new()
    );
}

/// A machine inside the repository at `/r`, with the hubs of the recorded
/// case and `tracked` as its change.
fn with_hubs(tracked: &str) -> Fake {
    parts(START)
        .into_iter()
        .filter_map(|(name, text)| Some((name.strip_prefix("hub ")?, text)))
        .fold(Fake::clean().in_git(tracked, ""), |fake, (path, text)| {
            fake.with_file(&format!("/r/{path}"), &text)
        })
        .with_input(&part(START, "input"))
}

/// After a compaction, the rules of the hubs on each changed file's chain
/// are restated.
///
/// Scenario: a change that touches a file of `crates/formats` and a file of
/// `crates/faces/cli`, in a repository with a hub at the root, in `crates/`
/// and in each of the two crates, and none in `crates/faces/`.
///
/// Expected behavior:
/// - the reply is context for the session: the opening line, then each hub
///   on the two chains once, the root's first, with the bold clause of each
///   of its rules;
/// - a bold item under another heading is no rule.
#[test]
fn after_a_compaction_the_rules_of_each_changed_files_chain_are_restated() {
    let fake = with_hubs("M\0crates/formats/src/lib.rs\0M\0crates/faces/cli/src/line/read.rs\0");

    let run = run("hook start --host claude", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.out, [part(START, "reply")]);
}

/// A changed file is due the hub of its own folder, and no hub beside its
/// chain.
///
/// Scenario: the same hubs, and a change to a file that lies in
/// `crates/formats/` itself.
///
/// Expected behavior:
/// - the reply holds the root's hub, the hub of `crates/` and the hub of
///   `crates/formats/`, the file's own folder, each with its rules;
/// - the hub of `crates/faces/cli/`, which is on no chain of the change,
///   is left out.
#[test]
fn a_changed_file_is_due_the_hub_of_its_own_folder() {
    let fake = with_hubs("M\0crates/formats/registry.v1.json\0");

    let run = run("hook start --host claude", &fake);

    assert_eq!(
        run.out,
        [
            r#"{"hookSpecificOutput":{"additionalContext":"The rules that the changed files are due, each by the clause that opens it; the hub named above a rule holds the rest.\n`AGENTS.md`\n- Every file states its licence\n- No panic that input can reach, and no `unsafe`\n`crates/AGENTS.md`\n- A crate sits in the folder of its row\n`crates/formats/AGENTS.md`\n- An output only grows","hookEventName":"SessionStart"}}"#
        ]
    );
}

/// A session with nothing changed, or outside a repository, is told nothing.
///
/// Scenario: the same hubs with no changed file; then the recorded input
/// outside a git repository.
///
/// Expected behavior:
/// - neither prints anything, and each exits 0.
#[test]
fn a_session_with_nothing_changed_is_told_nothing() {
    let unchanged = run("hook start --host claude", &with_hubs(""));
    assert_eq!(unchanged.exit, Exit::Clean);
    assert_eq!(unchanged.out, Vec::<String>::new());

    let fake = Fake::clean().with_input(&part(START, "input"));
    let outside = run("hook start --host claude", &fake);
    assert_eq!(outside.exit, Exit::Clean);
    assert_eq!(outside.out, Vec::<String>::new());
}

/// A command line that `hook` cannot read is the tool's own failure.
///
/// Scenario: `hook` with a harness that the tool does not know.
///
/// Expected behavior:
/// - the exit is 2, with one line on standard error that names the word and
///   the usage, and nothing on standard output.
#[test]
fn a_command_line_that_hook_cannot_read_is_the_tools_own_failure() {
    let run = run("hook stop --host other", &Fake::clean());

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        run.err,
        [
            "tool `xtask` failed: `--host other` names no harness. — fix: Run `cargo xtask hook stop|shell|edit|start --host claude`, with the harness's input on standard input."
        ]
    );
}
