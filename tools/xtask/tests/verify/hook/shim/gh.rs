// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shim's first test on the lines of `gh`: a line that holds `gh` with
//! `merge`, `review` or `api` reaches the program, and the lines of `gh`
//! that a session runs all day start none.

use std::os::unix::fs::symlink;

use xtask::hook::shell::judged;

use crate::hook::shim::passes::started_for;
use crate::hook::shim::{Scratch, beside, shell_call};

/// The reply that denies a call for `reason`, as the program prints it.
fn denied(reason: &str) -> String {
    format!(
        "{}\n",
        serde_json::json!({
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": "deny",
                "permissionDecisionReason": reason,
            }
        })
    )
}

/// The shim starts the program for a line that holds `gh` with `merge`,
/// `review` or `api`.
///
/// Scenario: sixteen lines that the tool's own test judges: a merge at
/// once, armed and turned off; a review that approves and one that
/// comments; a write and a read through `gh api`; `gh` behind a path, in
/// capitals, after a variable set for it and behind a script; the three
/// words cut from their neighbours by `;`, `|`, a parenthesis and `$(`; a
/// pull request opened with `merge` and `api` in its title; and a commit
/// whose message quotes a merge by hand.
///
/// Expected behavior:
/// - the tool's own test judges each of the sixteen;
/// - each run exits 0, and the stand-in for the tool was started.
#[test]
fn the_shim_starts_the_program_for_a_line_of_gh_with_merge_review_or_api() {
    let lines = [
        "gh pr merge 41 --squash",
        "gh pr merge --auto 41",
        "gh pr merge 41 --disable-auto",
        "gh pr review 41 --approve",
        "gh pr review 41 -c -b 'a note on the reader'",
        "gh api -X PUT repos/o/r/pulls/41/merge",
        "gh api graphql -f query='query { viewer { login } }'",
        "gh api user",
        "/opt/homebrew/bin/gh pr merge 41",
        "GH pr merge 41",
        "GH_REPO=o/r gh pr review 41 -a",
        "sh ../scratch/act.sh gh pr merge 41",
        "x=1;gh pr merge|cat",
        "echo $(gh pr review 41 -a) (gh api user)",
        "gh pr create --title 'docs(api): the merge of two pages'",
        "git commit -m 'fix(hooks): the guard refuses gh pr merge'",
    ];
    assert!(lines.iter().all(|line| judged(line)));

    let started = started_for("gh-judged", &lines).expect("the shim runs");
    assert_eq!(started, [(true, true); 16]);
}

/// The shim starts no program for the lines of `gh` that a session runs to
/// ship a change.
///
/// Scenario: eighteen lines that the tool's own test does not judge: a
/// pull request viewed, with fields whose names hold `merge` and `review`;
/// its checks watched and read; its difference; a list of the merged ones;
/// a pull request opened, changed, marked ready and closed; runs listed,
/// viewed and run again; who the session is; `merge` beside git alone; and
/// words that only hold one of the three: `merged`, `reviews`, `--merge`,
/// a path, and a longer program's name.
///
/// Expected behavior:
/// - the tool's own test judges none of the eighteen;
/// - each run exits 0, and the stand-in for the tool was not started.
#[test]
fn the_shim_starts_no_program_for_the_lines_of_gh_that_ship_a_change() {
    let lines = [
        "gh pr view 41",
        "gh pr view 41 --json mergedAt,reviewDecision,mergeStateStatus",
        "gh pr checks 41 --watch --interval 30",
        "gh pr checks 41 --json name,bucket --jq '.[] | select(.name == \"ci-ok\") | .bucket'",
        "gh pr diff 41 --name-only",
        "gh pr list --state merged",
        "gh pr create --base main --head topic --title 'feat(hooks): the guard holds two rules more' --body-file body.md",
        "gh pr edit 41 --body-file body.md",
        "gh pr ready 41",
        "gh pr close 41",
        "gh run list --commit 0123abc",
        "gh run view 9 --log-failed",
        "gh run rerun 9 --failed",
        "gh auth status",
        "git merge origin/main",
        "gh pr status --merge",
        "gh pr diff docs/api/reviews.md",
        "ghost api merge",
    ];
    assert!(!lines.iter().any(|line| judged(line)));

    let started = started_for("gh-not-judged", &lines).expect("the shim runs");
    assert_eq!(started, [(true, false); 18]);
}

/// A quote, a backslash, a joined line or an escape of JSON inside a word
/// does not keep a line of `gh` from the program.
///
/// Scenario: six commands that the tool's own test judges only once the
/// text is taken plain: `gh`, `merge`, `review` and `api` with empty
/// quotes or a backslash inside them, a piece of `merge` in `$'…'`, and
/// `review` across a joined line; then two calls whose command holds one
/// character as an escape of JSON, the `m` of `merge` and the `g` of `gh`.
///
/// Expected behavior:
/// - the tool's own test judges each of the six;
/// - each of the two calls holds an escape of JSON, and a reader of JSON
///   reads it as a command that the tool's own test judges;
/// - each of the eight runs exits 0, and the stand-in for the tool was
///   started.
#[test]
fn a_quote_a_backslash_or_an_escape_does_not_hide_a_line_of_gh() {
    let lines = [
        "g''h pr merge 41",
        "gh pr mer\"\"ge 41",
        "gh pr mer\\ge 41",
        "gh pr mer$'ge' 41",
        "gh pr re\\\nview 41 -a",
        "gh a\\pi -X PUT repos/o/r/pulls/41/merge",
    ];
    assert!(lines.iter().all(|line| judged(line)));
    let escaped = [
        r#"{"tool_name":"Bash","tool_input":{"command":"gh pr \u006derge 41","description":"Ship"}}"#,
        r#"{"tool_name":"Bash","tool_input":{"command":"\u0067h pr merge 41","description":"Ship"}}"#,
    ];
    for input in escaped {
        assert!(input.contains("\\u00"), "{input}");
        let call: serde_json::Value = serde_json::from_str(input).expect("the input is JSON");
        assert!(judged(
            call["tool_input"]["command"].as_str().unwrap_or_default()
        ));
    }

    let started = started_for("gh-plain", &lines).expect("the shim runs");
    let scratch = Scratch::new("gh-escaped").expect("the scratch folder is made");
    scratch.tool("exit 0").expect("the stand-in is written");
    let path = scratch.stand_ins();
    let run = |(at, input): (usize, &str)| {
        let record = format!("-{at}");
        let ran = scratch.run("shell", input, &path, &[("HOOK_TEST_RECORD", &record)]);
        (ran.map(|ran| ran.code), scratch.recorded(&record))
    };
    let handed = beside(escaped.into_iter().enumerate().collect(), &run);

    assert_eq!(started, [(true, true); 6]);
    for (code, recorded) in handed {
        assert_eq!((code.expect("the shim runs"), recorded), (Some(0), true));
    }
}

/// The real program refuses a merge and an approval by hand through the
/// shim, and passes an armed merge turned off.
///
/// Scenario: the tool's own program, as cargo built it for this test, at
/// the cache's path; then four calls given to the shim: a squashed merge
/// by `gh pr merge`, an approving review behind a script, a review
/// dismissed by a path of the API, and `gh pr merge` with
/// `--disable-auto`.
///
/// Expected behavior:
/// - each run exits 0;
/// - the first three print the one object that denies the call, with the
///   guard's own reason for a merge, an approval and a dismissal by hand;
/// - the fourth prints nothing.
#[test]
fn the_real_program_refuses_a_merge_and_an_approval_by_hand_through_the_shim() {
    let scratch = Scratch::new("gh-real-program").expect("the scratch folder is made");
    let program = scratch.program();
    std::fs::create_dir_all(program.parent().expect("the program has a folder"))
        .expect("the program's folder is made");
    symlink(env!("CARGO_BIN_EXE_xtask"), &program).expect("the program is linked");
    let calls = [
        (
            "gh pr merge 41 --squash",
            denied(
                "The command merges a pull request by hand, or arms its merge, and a change reaches `main` by `cargo xtask land` alone. Run `cargo xtask land <n>`, which judges the pull request and merges what nothing holds, as the skill `shipping` says.",
            ),
        ),
        (
            "sh ../scratch/act.sh gh pr review 41 --approve",
            denied(
                "The command approves a pull request, and an agent approves nothing. Leave an approval to a person, who gives it in GitHub; a change lands by `cargo xtask land <n>`, on its recorded reads.",
            ),
        ),
        (
            "gh api -X PUT repos/o/r/pulls/41/reviews/7/dismissals -f message=answered",
            denied(
                "The command dismisses a review, and an agent dismisses nothing. Answer the review, and leave its dismissal to a person, who makes it in GitHub.",
            ),
        ),
        ("gh pr merge 41 --disable-auto", String::new()),
    ];

    let run = |(line, reply): (&'static str, String)| {
        let ran = scratch.run("shell", &shell_call(line), &scratch.stand_ins(), &[]);
        (line, reply, ran)
    };
    for (line, reply, ran) in beside(calls.into_iter().collect(), &run) {
        let ran = ran.expect("the shim runs");
        assert_eq!(ran.code, Some(0), "{line}: {}", ran.err);
        assert_eq!(ran.out, reply, "{line}");
    }
}
