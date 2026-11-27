// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard of a shell command, the guard of a write and a session's start,
//! each replayed from its recorded case on the fake machine.

use xtask::finding::Exit;

use crate::fake::{Fake, exits, run};
use crate::hook::{EDIT, SHELL, START, calls, part, parts};

/// The reply that denies a call, with `reason`, as the harness reads it.
fn denied(reason: &str) -> String {
    serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    })
    .to_string()
}

/// A recorded call of the `Bash` tool whose command is `command`.
fn shell_call(command: &str) -> String {
    serde_json::json!({
        "session_id": "abc123",
        "cwd": "/r",
        "permission_mode": "default",
        "hook_event_name": "PreToolUse",
        "tool_name": "Bash",
        "tool_input": { "command": command },
    })
    .to_string()
}

/// Each recorded call of a shell command gets the reply under it.
///
/// Scenario: the recorded calls of the `Bash` tool, replayed with `main`
/// checked out: ten that the guard refuses, one for each kind of refusal and
/// its variants, and five that go ahead.
///
/// Expected behavior:
/// - the case holds fifteen calls, five of them with no reply;
/// - the program exits 0 for each;
/// - each refused call is denied, in the one object the harness reads, with
///   what to run instead, and each call that goes ahead gets no output.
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
            .answering("git symbolic-ref", exits(0, "refs/heads/main\n"))
            .with_input(&call);

        let run = run("hook shell --host claude", &fake);

        assert_eq!(run.exit, Exit::Clean, "{call}");
        assert_eq!(run.out, reply, "{call}");
    }
}

/// The branch checked out is read only for a push that names none, and
/// decides it.
///
/// Scenario: git answers the head's full name. `git push` and `git  push`,
/// with two blanks, with `main` checked out; `git push` with `topic`
/// checked out, and with a branch named `heads/main`; where the head names
/// a ref that is no branch; where git fails and prints nothing; where git
/// fails and still prints `main`'s full name; then a push that names its
/// branch, and a line that is no push.
///
/// Expected behavior:
/// - on `main` both spellings are denied as a push to `main`;
/// - on `topic` the push goes ahead, and git was asked for the head's full
///   name, with no short form;
/// - on the branch `heads/main`, which is not `main`, it goes ahead;
/// - a head that names no branch is denied as naming no branch;
/// - where git fails, with or without output, the push is denied as naming
///   no branch;
/// - git is not asked for the branch by a push that names its own, nor by a
///   line that is no push.
#[test]
fn the_branch_checked_out_is_read_only_for_a_push_that_names_none() {
    let to_main = denied(
        "The push writes to `main`, which moves by a merged pull request alone. Push the branch of the change, as in `git push origin HEAD:<branch>`, and open a pull request.",
    );
    let unnamed = denied(
        "The push names no branch, and the branch that is checked out could not be read, so it may write to `main`. Name the branch, as in `git push origin HEAD:<branch>`.",
    );
    let answered = |command: &str, branch: crate::fake::Answer| {
        let fake = Fake::clean()
            .answering("git symbolic-ref", branch)
            .with_input(&shell_call(command));
        let out = run("hook shell --host claude", &fake).out;
        (out, fake.ran("git symbolic-ref --quiet HEAD"))
    };

    for command in ["git push", "git  push"] {
        assert_eq!(
            answered(command, exits(0, "refs/heads/main\n")).0,
            [to_main.as_str()],
            "{command}"
        );
    }
    assert_eq!(
        answered("git push", exits(0, "refs/heads/topic\n")),
        (Vec::new(), true)
    );
    assert_eq!(
        answered("git push", exits(0, "refs/heads/heads/main\n")),
        (Vec::new(), true)
    );
    assert_eq!(
        answered("git push", exits(0, "refs/remotes/origin/main\n")).0,
        [unnamed.as_str()]
    );
    assert_eq!(answered("git push", exits(128, "")).0, [unnamed.as_str()]);
    assert_eq!(
        answered("git push", exits(1, "refs/heads/main\n")).0,
        [unnamed.as_str()]
    );
    assert_eq!(
        answered("git push origin topic", exits(0, "refs/heads/main\n")),
        (Vec::new(), false)
    );
    assert_eq!(
        answered("ls -la crates", exits(0, "refs/heads/main\n")),
        (Vec::new(), false)
    );
}

/// A guard that cannot read its call refuses it.
///
/// Scenario: the hook of a shell command and the hook of a write, each with
/// no standard input.
///
/// Expected behavior:
/// - each run exits 0, so that the object is what the harness reads;
/// - each denies the call, and says that a call it cannot read is refused.
#[test]
fn a_guard_that_cannot_read_its_call_refuses_it() {
    for event in ["shell", "edit"] {
        let run = run(&format!("hook {event} --host claude"), &Fake::clean());

        assert_eq!(run.exit, Exit::Clean, "{event}");
        assert_eq!(
            run.out,
            [denied(
                "The guard could not read the call that the harness gave it: standard input cannot be read (Bad file descriptor). A call that it cannot read is refused. Make the call again; if it is refused again, run `cargo xtask hook shell --host claude` with the call on standard input, and report what it prints."
            )],
            "{event}"
        );
    }
}

/// A machine inside the repository at `/r`, where the tool's folder has a
/// second spelling and a link, and the root a link.
fn linked() -> Fake {
    Fake::clean()
        .in_git("", "")
        .with_link("/r/Tools/XTASK", "/r/tools/xtask")
        .with_link("/r/link-to-the-tool", "/r/tools/xtask")
        .with_link("/link-to-the-root", "/r")
}

/// Each recorded write gets the reply under it.
///
/// Scenario: the recorded calls of `Edit` and `Write`, replayed in the
/// repository at `/r`: fifteen writes that are refused (a file of each
/// kind that judges a change, in the modes that can show no prompt, with no
/// mode and with one the harness does not have; the tool's source by six
/// other spellings of its path; a call whose own input holds a key named
/// `permission_mode`), the same file in the four modes that count as
/// attended, and three files that judge no change.
///
/// Expected behavior:
/// - the case holds 22 calls, seven of them with no reply;
/// - the program exits 0 for each;
/// - each refused write is denied, naming the file as it leads from the
///   root, its entry of the list and the session a person attends, and each
///   other write gets no output.
#[test]
fn each_recorded_write_gets_its_reply() {
    let calls = calls(EDIT);
    assert_eq!(calls.len(), 22);
    assert_eq!(
        calls.iter().filter(|(_, reply)| reply.is_empty()).count(),
        7
    );

    for (call, reply) in calls {
        let fake = linked().with_input(&call);

        let run = run("hook edit --host claude", &fake);

        assert_eq!(run.exit, Exit::Clean, "{call}");
        assert_eq!(run.out, reply, "{call}");
    }
}

/// A write whose place cannot be told is refused where no prompt can be
/// shown, and goes ahead where one can.
///
/// Scenario: the recorded write to the tool's source under `dontAsk` and
/// the one under `default`, each outside a git repository, and each on a
/// machine that cannot say where a path leads.
///
/// Expected behavior:
/// - under `dontAsk` each is denied, with why the place cannot be told: the
///   root was not found, or the machine's own reason;
/// - under `default` each gets no output.
#[test]
fn a_write_whose_place_cannot_be_told_is_refused_where_no_prompt_can_be_shown() {
    let calls = calls(EDIT);
    let (unattended, attended) = (&calls[0].0, &calls[15].0);
    let untold = |why: &str| {
        denied(&format!(
            "The guard could not tell whether `/r/tools/xtask/src/lib.rs` is one of the files that judge a change ({why}), and this session runs in a mode that can show nobody a prompt. Make this change in a session that a person attends."
        ))
    };
    let outside = || Fake::clean();
    let blind = || Fake::clean().in_git("", "").with_no_way_to_follow_a_path();

    let fake = outside().with_input(unattended);
    assert_eq!(
        run("hook edit --host claude", &fake).out,
        [untold("the root of the repository could not be found")]
    );
    let fake = blind().with_input(unattended);
    assert_eq!(
        run("hook edit --host claude", &fake).out,
        [untold("Operation not permitted")]
    );
    for fake in [outside(), blind()] {
        let fake = fake.with_input(attended);
        assert_eq!(
            run("hook edit --host claude", &fake).out,
            Vec::<String>::new()
        );
    }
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
/// Scenario: the recorded start after a compaction, with a change that
/// touches a file of `crates/formats` and a file of `crates/faces/cli`,
/// in a repository with a hub at the root, in `crates/` and in each of the
/// two crates, and none in `crates/faces/`.
///
/// Expected behavior:
/// - the program exits 0;
/// - the reply is context for the session: the opening line, then each hub
///   on the two chains once, the root's first, with the bold clause of each
///   of its rules and no bold item of another heading.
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
///   `crates/formats/`, the file's own folder, each with its rules, and not
///   the hub of `crates/faces/cli/`, which is on no chain of the change.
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
/// - each run exits 0;
/// - neither prints anything on standard output.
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
/// - the exit is 2;
/// - nothing is printed on standard output;
/// - one line on standard error names the word and gives the usage.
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
