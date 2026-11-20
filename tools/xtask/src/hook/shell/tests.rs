// SPDX-License-Identifier: MIT OR Apache-2.0
//! The guard's decisions, each on a command line as an agent writes it.

use super::{HOOKS, Refusal, WRAPPERS, judge, judged};

/// Every command line that the guard refuses, with why, on a branch that is
/// not `main`.
fn refused() -> Vec<(&'static str, Refusal)> {
    let mut refused = refused_tiers();
    refused.extend(refused_ways_around_a_hook());
    refused.extend(refused_pushes());
    refused
}

/// The refused runs of a whole tier.
fn refused_tiers() -> Vec<(&'static str, Refusal)> {
    let tests = |command: &str| Refusal::WholeTests(command.to_owned());
    vec![
        ("cargo xtask verify --all", Refusal::WholeVerify),
        (
            "cargo xtask verify --fast --base main --all",
            Refusal::WholeVerify,
        ),
        (
            "cargo run -q -p xtask -- verify --all",
            Refusal::WholeVerify,
        ),
        (
            "cargo run --package=xtask -- verify --all",
            Refusal::WholeVerify,
        ),
        (
            "cargo run --package xtask -- verify --all",
            Refusal::WholeVerify,
        ),
        ("cargo run -pxtask -- verify --all", Refusal::WholeVerify),
        (
            "/c/importa/xtask/ab-cd/xtask verify --all",
            Refusal::WholeVerify,
        ),
        ("cargo test", tests("cargo test")),
        ("cargo t", tests("cargo test")),
        ("cargo +stable test --workspace", tests("cargo test")),
        ("cargo test --all -p xtask", tests("cargo test")),
        ("cargo test -- -p", tests("cargo test")),
        ("cargo nextest run", tests("cargo nextest run")),
        (
            "cargo --locked nextest run --workspace",
            tests("cargo nextest run"),
        ),
        (
            "cargo nextest run --workspace -p xtask",
            tests("cargo nextest run"),
        ),
        (
            "cargo nextest run -E 'test(/^lints::/)'",
            tests("cargo nextest run"),
        ),
    ]
}

/// The refused ways around git's hooks.
fn refused_ways_around_a_hook() -> Vec<(&'static str, Refusal)> {
    let skipped = |option: &str| Refusal::SkippedHook(option.to_owned());
    vec![
        ("git commit --no-verify -m x", skipped("--no-verify")),
        ("git push --no-verify origin topic", skipped("--no-verify")),
        ("git merge --no-verify topic", skipped("--no-verify")),
        ("git commit -n -m x", skipped("-n")),
        ("git commit -anm x", skipped("-n")),
        ("git commit -mfix -n", skipped("-n")),
        ("git -C /r commit -n", skipped("-n")),
        (
            "git -c core.hooksPath=/dev/null commit -m x",
            Refusal::MovedHooks,
        ),
        (
            "git -c CORE.HOOKSPATH=/dev/null commit -m x",
            Refusal::MovedHooks,
        ),
        (
            "git --config-env=core.hooksPath=EMPTY commit",
            Refusal::MovedHooks,
        ),
        (
            "git --config-env core.hooksPath=EMPTY commit",
            Refusal::MovedHooks,
        ),
        (
            "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooksPath GIT_CONFIG_VALUE_0=/x git commit",
            Refusal::MovedHooks,
        ),
        (
            "export GIT_CONFIG_PARAMETERS=\"'core.hookspath'='/x'\"",
            Refusal::MovedHooks,
        ),
        ("git config core.hooksPath /dev/null", Refusal::MovedHooks),
        (
            "git config --local core.hookspath .git/none",
            Refusal::MovedHooks,
        ),
        ("git config set core.hooksPath x", Refusal::MovedHooks),
        ("git config --unset core.hooksPath", Refusal::MovedHooks),
        ("git config --unset-all core.hooksPath", Refusal::MovedHooks),
        ("git config unset core.hooksPath", Refusal::MovedHooks),
        ("git config core.hooksPath=/x", Refusal::MovedHooks),
    ]
}

/// The refused pushes: to `main`, and forced.
fn refused_pushes() -> Vec<(&'static str, Refusal)> {
    let forced = |word: &str| Refusal::ForcedPush(word.to_owned());
    vec![
        ("git push origin main", Refusal::PushToMain),
        ("git push origin HEAD:main", Refusal::PushToMain),
        ("git push origin topic:refs/heads/main", Refusal::PushToMain),
        ("git push -u origin topic main", Refusal::PushToMain),
        ("git push origin --delete main", Refusal::PushToMain),
        ("git push origin :main", Refusal::PushToMain),
        ("git push --all origin", Refusal::PushToMain),
        ("git push --branches", Refusal::PushToMain),
        ("git push --force origin topic", forced("--force")),
        ("git push -f", forced("-f")),
        ("git push -uf origin topic", forced("-f")),
        (
            "git push --force-with-lease=topic origin topic",
            forced("--force-with-lease"),
        ),
        (
            "git push --force-if-includes origin topic",
            forced("--force-if-includes"),
        ),
        ("git push --mirror", forced("--mirror")),
        ("git push origin +topic", forced("+topic")),
    ]
}

/// Every command line that the guard passes, each close to one it refuses.
const PASSED: [&str; 30] = [
    "cargo xtask verify",
    "cargo xtask verify --fast --base origin/main",
    "cargo xtask gen --all",
    "cargo nextest run -p xtask",
    "cargo nextest run --package importa-cli -E 'test(/^it::/)'",
    "cargo nextest list",
    "cargo test -p xtask -- --all",
    "cargo test --manifest-path crates/formats/Cargo.toml",
    "cargo build --workspace --tests",
    "git commit -m 'a message'",
    "git commit -m -n",
    "git commit --message -n",
    "git commit -mn",
    "git commit -am 'x' -- -n",
    "git commit -m 'never --no-verify'",
    "git log -n 3 --grep commit",
    "git push",
    "git push origin topic",
    "git push -u origin HEAD",
    "git push origin HEAD:topic",
    "git push origin main:topic",
    "git push -n origin topic",
    "git push origin refs/tags/main",
    "git push -o ci.skip origin topic",
    "git config core.hooksPath tools/xtask/hooks",
    "git config --get core.hooksPath",
    "git config core.hooksPath",
    "echo 'git push --force origin main'",
    "grep -rn 'commit -n' docs",
    "git stash push -m main",
];

/// Each refused command line is refused for its own reason.
///
/// Scenario: every line of the list of refused commands, on a branch named
/// `topic`.
///
/// Expected behavior:
/// - each is refused, for the reason the list gives beside it.
#[test]
fn each_refused_command_is_refused_for_its_own_reason() {
    for (command, why) in refused() {
        assert_eq!(judge(command, Some("topic")), Some(why), "{command}");
    }
}

/// A command that the guard does not name goes ahead.
///
/// Scenario: thirty lines, each close to a refused one, that the guard does
/// not refuse, on a branch named `topic`: the same commands without the option
/// that is refused, an option's value that reads like one, and a refused
/// command quoted as text.
///
/// Expected behavior:
/// - each goes ahead.
#[test]
fn a_command_that_the_guard_does_not_name_goes_ahead() {
    for command in PASSED {
        assert_eq!(judge(command, Some("topic")), None, "{command}");
    }
}

/// A push that names no branch writes to the branch checked out.
///
/// Scenario: `git push`, `git push origin` and `git push origin HEAD`, on
/// `main`, on `topic`, and where the branch cannot be read.
///
/// Expected behavior:
/// - on `main` each is a push to `main`;
/// - on `topic` each goes ahead;
/// - with no branch known each is refused as naming no branch;
/// - a push that names its branch is judged by the name alone.
#[test]
fn a_push_that_names_no_branch_writes_to_the_branch_checked_out() {
    for command in [
        "git push",
        "git push origin",
        "git push -u origin HEAD",
        "git push origin @",
    ] {
        assert_eq!(
            judge(command, Some("main")),
            Some(Refusal::PushToMain),
            "{command}"
        );
        assert_eq!(judge(command, Some("topic")), None, "{command}");
        assert_eq!(
            judge(command, None),
            Some(Refusal::PushUnnamed),
            "{command}"
        );
    }
    assert_eq!(judge("git push origin topic", Some("main")), None);
    assert_eq!(judge("git push origin topic", None), None);
}

/// The command is found wherever the line holds it.
///
/// Scenario: a refused command after `cd … &&`, after a variable set for it,
/// after each wrapping word, behind a path, inside `$(…)`, inside backticks
/// within double quotes, in a subshell, after a line feed, and as the script
/// of a shell, twice over.
///
/// Expected behavior:
/// - each line is refused as a forced push.
#[test]
fn the_command_is_found_wherever_the_line_holds_it() {
    let forced = Some(Refusal::ForcedPush("-f".to_owned()));
    let mut lines = vec![
        "cd /r && git push -f".to_owned(),
        "GIT_TRACE=1 git push -f".to_owned(),
        "/usr/bin/git push -f".to_owned(),
        "echo $(git push -f)".to_owned(),
        "echo \"now `git push -f` done\"".to_owned(),
        "(cd /r; git push -f)".to_owned(),
        "ls\ngit push -f".to_owned(),
        "ls | git push -f".to_owned(),
        "sh -c 'git push -f'".to_owned(),
        "bash -lc \"sh -c 'git push -f'\"".to_owned(),
        "env -i git push -f".to_owned(),
    ];
    lines.extend(
        [
            "!", "{", "builtin", "command", "do", "elif", "else", "env", "exec", "if", "nice",
            "nohup", "sudo", "then", "time", "until", "while",
        ]
        .iter()
        .map(|wrapper| format!("{wrapper} git push -f")),
    );
    lines.extend(
        ["bash", "dash", "sh", "zsh"]
            .iter()
            .map(|shell| format!("{shell} -c 'git push -f'")),
    );
    assert_eq!(WRAPPERS.len(), 17);

    for line in lines {
        assert_eq!(judge(&line, Some("topic")), forced, "{line}");
    }
}

/// A line with quotes, a line feed and `$(…)` is read as text, and each of
/// its commands is judged.
///
/// Scenario: a commit whose message comes from `$(…)` over a here-document
/// that holds quotes, a `$(…)` of its own and lines that read as refused
/// commands; then the same line with a forced push after it.
///
/// Expected behavior:
/// - the commit goes ahead: the message is text, whatever it holds;
/// - with the forced push after it, the line is refused for the push.
#[test]
fn a_line_with_quotes_a_line_feed_and_a_substitution_is_read_as_text() {
    let commit = "git commit -m \"$(cat <<'EOF'\nfix(guard): refuse \"git push --force\"\n\ngit commit -n; $(git push -f) `rm -rf /`\nEOF\n)\"";

    assert_eq!(judge(commit, Some("topic")), None);
    assert_eq!(
        judge(&format!("{commit} && git push --force"), Some("topic")),
        Some(Refusal::ForcedPush("--force".to_owned()))
    );
}

/// A line that nests deeper than the guard reads is refused unread.
///
/// Scenario: a forced push inside 40 levels of `$(…)`; then as the script of
/// eight shells, each quoting the next, and of nine.
///
/// Expected behavior:
/// - the 40 levels are refused as unread;
/// - eight scripts deep, the push is read and refused as forced;
/// - nine scripts deep, the line is refused as unread.
#[test]
fn a_line_nested_too_deep_is_refused_unread() {
    let substituted = format!("{}git push -f{}", "$(".repeat(40), ")".repeat(40));
    let scripted = |levels: usize| {
        (0..levels).fold("git push -f".to_owned(), |script, _| {
            format!("sh -c {script:?}")
        })
    };

    assert_eq!(judge(&substituted, Some("topic")), Some(Refusal::Unread));
    assert_eq!(
        judge(&scripted(8), Some("topic")),
        Some(Refusal::ForcedPush("-f".to_owned()))
    );
    assert_eq!(judge(&scripted(9), Some("topic")), Some(Refusal::Unread));
}

/// The value of an option is no option, no branch and no command.
///
/// Scenario: each option of `git commit` that takes a value, with `-n` as
/// that value, apart and joined to its letter; the two letters whose value
/// is only ever joined; each option of `git push` that takes a value, with
/// `main` as that value; and each option before git's and cargo's command
/// that takes a value.
///
/// Expected behavior:
/// - a `-n` that is an option's value skips no hook;
/// - after `-S` and `-u`, whose value is joined or absent, `-n` is the
///   option, and is refused;
/// - a `main` that is an option's value is no branch;
/// - the command after an option's value is still found, and judged.
#[test]
fn the_value_of_an_option_is_no_option_no_branch_and_no_command() {
    let on_topic = |command: String| judge(&command, Some("topic"));
    let skipped = Some(Refusal::SkippedHook("-n".to_owned()));
    for option in [
        "--author",
        "--cleanup",
        "--date",
        "--file",
        "--fixup",
        "--message",
        "--pathspec-from-file",
        "--reedit-message",
        "--reuse-message",
        "--squash",
        "--template",
        "--trailer",
    ] {
        assert_eq!(
            on_topic(format!("git commit {option} -n")),
            None,
            "{option}"
        );
    }
    for letter in ["m", "F", "C", "c", "t"] {
        assert_eq!(
            on_topic(format!("git commit -{letter} -n")),
            None,
            "{letter}"
        );
        assert_eq!(on_topic(format!("git commit -{letter}n")), None, "{letter}");
    }
    for letter in ["S", "u"] {
        assert_eq!(on_topic(format!("git commit -{letter}n")), None, "{letter}");
        assert_eq!(
            on_topic(format!("git commit -{letter} -n")),
            skipped,
            "{letter}"
        );
    }
    for option in ["-o", "--push-option", "--repo", "--receive-pack", "--exec"] {
        assert_eq!(
            on_topic(format!("git push origin {option} main topic")),
            None,
            "{option}"
        );
    }
    assert_eq!(on_topic("git push origin -uo main topic".to_owned()), None);
    for option in [
        "-C",
        "--git-dir",
        "--work-tree",
        "--namespace",
        "--exec-path",
    ] {
        assert_eq!(
            on_topic(format!("git {option} x commit -n")),
            skipped,
            "{option}"
        );
    }
    for option in ["--config", "--color", "-C", "-Z"] {
        assert_eq!(
            on_topic(format!("cargo {option} x test")),
            Some(Refusal::WholeTests("cargo test".to_owned())),
            "{option}"
        );
    }
}

/// Every refused command holds a word that the shim tests for, and the shim
/// tests for each of those words.
///
/// Scenario: the list of refused commands, each also as the harness quotes
/// it inside JSON; four lines that hold no such word; and the shim's own
/// text.
///
/// Expected behavior:
/// - each refused command, plain and quoted, holds a judged word, so the
///   shim starts the program for it;
/// - a line with none of the words is passed without a judgment;
/// - the shim's patterns name each word that [`judged`] tests.
#[test]
fn every_refused_command_holds_a_word_that_the_shim_tests_for() {
    for (command, _) in refused() {
        assert!(judged(command), "{command}");
        let quoted = serde_json::json!({ "tool_input": { "command": command } }).to_string();
        assert!(judged(&quoted), "{quoted}");
    }
    for command in ["ls -la", "rustc --version", "git status", "uvx reuse lint"] {
        assert!(!judged(command), "{command}");
        assert_eq!(judge(command, None), None, "{command}");
    }
    let shim = include_str!("../../../../../.claude/hooks/hook.sh");
    for pattern in [
        "*push* | *commit* | *no-verify* | *cargo* | *xtask*) return 0",
        "*[Hh][Oo][Oo][Kk][Ss][Pp][Aa][Tt][Hh]*) return 0",
    ] {
        assert!(shim.contains(pattern), "the shim lacks `{pattern}`");
    }
}

/// Each refusal says what happened and what to run instead.
///
/// Scenario: each of the eight refusals.
///
/// Expected behavior:
/// - each text is the one written here, which names the command to run.
#[test]
fn each_refusal_says_what_to_run_instead() {
    assert_eq!(
        Refusal::WholeVerify.says(),
        "`cargo xtask verify --all` runs every stage over the whole workspace, which is CI's run. Run `cargo xtask verify`, which judges what the change affects."
    );
    assert_eq!(
        Refusal::WholeTests("cargo test".to_owned()).says(),
        "`cargo test` here runs every test of the workspace, which is CI's run. Run `cargo xtask verify --tests`, which runs every test of each crate the change touches, or name one crate, as in `cargo nextest run -p xtask`."
    );
    assert_eq!(
        Refusal::SkippedHook("-n".to_owned()).says(),
        "`-n` skips git's own hooks, which judge a change before it leaves the machine. Run the same command without `-n`, and mend what the hook reports."
    );
    assert_eq!(
        Refusal::MovedHooks.says(),
        format!(
            "The command moves `core.hooksPath`, and git would then run no hook of this repository. Run the git command without it; the one value this repository sets is `git config core.hooksPath {HOOKS}`."
        )
    );
    assert_eq!(
        Refusal::PushToMain.says(),
        "The push writes to `main`, which moves by a merged pull request alone. Push the branch of the change, as in `git push origin HEAD:<branch>`, and open a pull request."
    );
    assert_eq!(
        Refusal::PushUnnamed.says(),
        "The push names no branch, and the branch that is checked out could not be read, so it may write to `main`. Name the branch, as in `git push origin HEAD:<branch>`."
    );
    assert_eq!(
        Refusal::ForcedPush("--force".to_owned()).says(),
        "`--force` forces the push, which rewrites commits that a review has read. Add a commit on top and run `git push` without it; to take in `main`, run `git merge origin/main`."
    );
    assert_eq!(
        Refusal::Unread.says(),
        "The command nests `$(…)`, backticks or shells deeper than the guard reads, so it is refused unread. Run its inner commands one at a time."
    );
}
