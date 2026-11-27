// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which lines are judged at all: the test that the shim makes too.

use super::{forced, on_topic, refused};
use crate::hook::shell::plain::{BLANKS, BREAKS, PROGRAMS, judged};
use crate::hook::shell::{Refusal, judge};

/// Every refused line is judged, plain and as the harness quotes it.
///
/// Scenario: every line that the files of this folder list as refused, and
/// each of them again as a JSON string inside the harness's input.
///
/// Expected behavior:
/// - the files list 226 lines;
/// - each line is judged;
/// - each is judged in its quoted form too, which is what the shim reads.
#[test]
fn every_refused_line_is_judged() {
    let lines = refused();
    assert_eq!(lines.len(), 226);
    for line in lines {
        assert!(judged(line), "{line}");
        let quoted = serde_json::json!({ "tool_input": { "command": line } }).to_string();
        assert!(judged(&quoted), "{quoted}");
    }
}

/// A line that does not hold all that one refusal needs is not judged, and
/// goes ahead.
///
/// Scenario: lines with no program of the four; lines of git, of cargo and
/// of gh with no needed word, the ones that mend a tree among them
/// (staging, a commit, a commit with its message in a file, a stash, a
/// build, `verify --fast`); lines that hold `xtask` only as part of a path; and
/// lines that hold a needed word for another program: `-n` for `tail`,
/// `head`, `sed`, `grep` and `git grep`, `test` in the message of a
/// commit, `push` beside cargo, and `--no-verify` with no git.
///
/// Expected behavior:
/// - none of them is judged;
/// - each goes ahead, with no branch known.
#[test]
fn a_line_that_holds_less_than_one_refusal_needs_is_not_judged() {
    for line in [
        "ls -la",
        "rustc --version",
        "uvx reuse lint",
        "git status",
        "git add -A",
        "git commit -m 'a message'",
        "git commit -am 'mend the tool'",
        "git commit -F .git/message.txt",
        "git commit -m 'test(xtask): the tests of the tool'",
        "git stash",
        "git diff -- tools/xtask",
        "git log --oneline",
        "git log --oneline | head -n 5",
        "git grep -n judged",
        "git show HEAD:Cargo.toml | sed -n 1,5p",
        "cargo build -p xtask",
        "cargo build -p xtask 2>&1 | tail -n 20",
        "cargo xtask verify --fast",
        "cargo xtask verify --fast 2>&1 | tail -n 5",
        "cargo xtask verify --tests",
        "cargo fmt --all",
        "cargo xtask gen --all",
        "cargo run -p xtask -- doctor; echo push",
        "cargo publish --no-verify",
        "grep -n commit notes.txt",
        "cat tools/xtask/src/lib.rs",
        "ls tools/xtask/src",
        "sh .claude/hooks/hook.sh build",
        "push it; test it; -n",
        "gh pr view 41",
        "gh pr checks 41 --watch --interval 30",
        "gh pr create --base main --head topic --title 'docs(skills): the wait' --body-file b.md",
        "gh run view 9 --log-failed",
    ] {
        assert!(!judged(line), "{line}");
        assert_eq!(judge(line, None), None, "{line}");
    }
}

/// The text is taken plain before it is cut: quotes and backslashes are
/// taken off, and a backslash before a line feed joins two lines.
///
/// Scenario: a forced push whose program or command is written with empty
/// quotes inside it, with a backslash inside it, and across a joined line;
/// `cargo test` with empty quotes inside its program; then fourteen lines
/// that the reader refuses and that hold a quote, a backslash or a joined
/// line inside the word that decides: a piece of a word in `$'…'` or
/// `$"…"`, and the hooks' key cut by a quote, a backslash or a joined line.
///
/// Expected behavior:
/// - each line is judged;
/// - each push is refused as forced, and the run of tests as a whole run;
/// - each of the fourteen is judged, and refused by the reader.
#[test]
fn quotes_and_backslashes_are_taken_off_before_the_test() {
    for line in [
        "git pu''sh -f",
        "git pus\\h -f",
        "g\"\"it push -f",
        "\\git push -f",
        "git pu\\\nsh -f",
    ] {
        assert!(judged(line), "{line}");
        assert_eq!(on_topic(line), Some(forced("-f")), "{line}");
    }
    assert!(judged("c''argo test"));
    assert_eq!(
        on_topic("c''argo test"),
        Some(Refusal::WholeTests("cargo test".to_owned()))
    );
    for line in [
        "git pu$'sh' --force",
        "git pu$\"sh\" --force",
        "git pu$'s'h --force origin b",
        "g$'it' push -f",
        "git commit -$'n' -m x",
        "git commit --no-$'verify' -m x",
        "car$'go' test",
        "cargo te$'st'",
        "cargo xtask verify --a$'ll'",
        "git config core.hooks\"\"Path /dev/null",
        "git -c core.hooks''Path=/dev/null commit -m x",
        "git config core.hooks\\Path /dev/null",
        "GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.hooks''Path GIT_CONFIG_VALUE_0=/dev/null git commit -m x",
        "git config core.hooks\\\nPath /dev/null",
    ] {
        assert!(judged(line), "{line}");
        assert!(on_topic(line).is_some(), "{line}");
    }
}

/// The text is cut into words at each blank and at each of the thirteen
/// other characters.
///
/// Scenario: for each of the four blanks and of the thirteen other
/// characters, a text in which that character alone stands between a word
/// and `git`, and between `push` and a word; then the same text with the
/// character before `git` alone, and after `push` alone.
///
/// Expected behavior:
/// - the lists hold the four and the thirteen written here;
/// - each text is judged, since `git` and `push` are words of their own;
/// - with the character on one side alone, the word on the other side is
///   no word of its own, and the text is not judged.
#[test]
fn the_text_is_cut_at_each_blank_and_each_other_character() {
    let blanks = [' ', '\t', '\n', '\r'];
    let breaks = [
        ';', '|', '&', '(', ')', '{', '}', '`', '<', '>', ',', ':', '$',
    ];
    assert_eq!(BLANKS, blanks);
    assert_eq!(BREAKS, breaks);
    for cut in blanks.iter().chain(&breaks) {
        let text = format!("x{cut}git a push{cut}y");
        assert!(judged(&text), "{text:?}");
        assert!(!judged(&format!("x{cut}git a pushy")), "{cut:?}");
        assert!(!judged(&format!("xgit a push{cut}y")), "{cut:?}");
    }
}

/// A program is named alone or as the last part of a path, in any case of
/// letters, and never by a part of a path that is not the last.
///
/// Scenario: each of the four programs, with the words that a refusal of
/// it needs after it (`push` for git, `test` for cargo, `verify --all` for
/// xtask, `pr merge` for gh): alone, behind a path, in capitals, as a
/// folder of a path, and as the start of a longer word.
///
/// Expected behavior:
/// - the list holds the four written here;
/// - the first three forms are judged, and the last two are not.
#[test]
fn a_program_is_named_alone_or_as_the_last_part_of_a_path() {
    let programs = ["git", "cargo", "xtask", "gh"];
    assert_eq!(PROGRAMS, programs);
    for (program, rest) in [
        ("git", "push"),
        ("cargo", "test"),
        ("xtask", "verify --all"),
        ("gh", "pr merge"),
    ] {
        assert!(judged(&format!("{program} {rest}")), "{program}");
        assert!(judged(&format!("/usr/bin/{program} {rest}")), "{program}");
        assert!(
            judged(&format!("{} {rest}", program.to_uppercase())),
            "{program}"
        );
        assert!(
            !judged(&format!("ls tools/{program}/src {rest}")),
            "{program}"
        );
        assert!(!judged(&format!("{program}s {rest}")), "{program}");
    }
}

/// A line is judged when its words hold all that one refusal needs, and
/// not when they hold a part of it.
///
/// Scenario: for each of the refusals, a line that holds all of its words,
/// in the order a person writes them and in another; then the same words
/// with one left out, with one replaced by a word close to it, and with
/// the program of another refusal.
///
/// Expected behavior:
/// - git with `push` or `send-pack` is judged, and so is `git-push` and
///   `GIT-SEND-PACK` behind a path; not `pushed`, `git-pushed` or
///   `gits-push`, nor cargo with `push` or `send-pack`;
/// - git with `--no-v` or longer is judged, and not with `--no-` or
///   `--no-edit`;
/// - git with `commit` or `am` and `-n`, `-an`, `-nm` or `-3n` is judged,
///   and so are `git-commit -n` and `git-am -3n`; not with `-m`, with
///   `--name`, with `n`, with `-n` and no `commit`, nor `git-amend -n` or
///   cargo with `am -n`;
/// - git with a word that holds `alias.`, `include.` or `includeIf.` is
///   judged, in any case of letters, and neither cargo with one nor git
///   with `alias` alone;
/// - cargo with `test`, `t`, `nextest` or `llvm-cov` is judged, and so is
///   `cargo-nextest` with one of them, behind a path and in capitals; not
///   with `tests`, `--tests` or `llvm-covs`, nor git or xtask with `test`,
///   nor git with `llvm-cov`, nor `cargo-nextests`;
/// - cargo or xtask with `verify` and `--all` is judged, in either order,
///   and not with one of the two, nor git with both;
/// - a word that holds `GIT_CONFIG_GLOBAL` or `GIT_CONFIG_SYSTEM` is judged
///   with no program, and not in small letters.
#[test]
fn a_line_is_judged_when_it_holds_all_that_one_refusal_needs() {
    for line in [
        "git push",
        "push git",
        "git merge --no-v topic",
        "git commit --no-verify",
        "git commit -n",
        "git commit -an",
        "git -nm commit",
        "cargo test",
        "cargo t",
        "cargo nextest",
        "cargo llvm-cov",
        "cargo llvm-cov report",
        "test cargo",
        "cargo xtask verify --all",
        "cargo xtask --all verify",
        "xtask verify --all",
        "cargo run verify --all",
        "git send-pack",
        "git-push",
        "/usr/lib/git-core/GIT-SEND-PACK",
        "git am -n",
        "git-am -3n",
        "git-commit -n",
        "git -c alias.p=push p",
        "git -c Include.path=x status",
        "git -c includeIf.x.path=y status",
        "cargo-nextest nextest",
        "/usr/local/bin/Cargo-Nextest t",
        "echo GIT_CONFIG_GLOBAL",
        "X=GIT_CONFIG_SYSTEM",
    ] {
        assert!(judged(line), "{line}");
    }
    for line in [
        "git pushed",
        "cargo push",
        "xtask push",
        "git commit --no-",
        "git commit --no-edit",
        "git commit -m x",
        "git commit --name x",
        "git commit n",
        "git log -n 3",
        "git status | tail -n 3",
        "cargo tests",
        "cargo llvm-covs",
        "git llvm-cov",
        "cargo check --tests",
        "git test",
        "git t",
        "xtask test",
        "xtask nextest",
        "cargo xtask verify --fast",
        "cargo fmt --all",
        "git verify --all",
        "git commit --all",
        "cargo send-pack",
        "git-pushed",
        "gits-push",
        "cargo am -n",
        "git-amend -n",
        "cargo alias.p",
        "cargo include.path",
        "git alias",
        "cargo-nextests t",
        "echo git_config_global",
    ] {
        assert!(!judged(line), "{line}");
    }
}

/// A line of `gh` is judged when it holds `merge`, `review` or `api` as a
/// word of its own, and not when it holds one of them in a longer word.
///
/// Scenario: `gh` with each of the three words, after it and before it,
/// behind a script, and with one of them in the title of a pull request;
/// then `gh` with `merged`, `reviews`, `--merge` and `apis`, with a path
/// that holds two of the three, and with a command that holds none; and
/// git, cargo and `ghost` with one of the three.
///
/// Expected behavior:
/// - each line of the first kind is judged;
/// - no line of the second kind is.
#[test]
fn a_line_of_gh_is_judged_when_it_holds_merge_review_or_api() {
    for line in [
        "gh pr merge",
        "merge gh",
        "gh pr review",
        "gh api user",
        "sh act.sh gh pr merge",
        "gh pr create --title 'fix(api): one reader'",
    ] {
        assert!(judged(line), "{line}");
    }
    for line in [
        "gh pr view --json mergedAt",
        "gh pr list --search merged",
        "gh pr checks --watch",
        "gh pr status --merge",
        "gh run list --json reviews",
        "gh repo view apis",
        "gh pr diff docs/api/merge.md",
        "git merge origin/main",
        "cargo review",
        "ghost api",
    ] {
        assert!(!judged(line), "{line}");
    }
}

/// A line that names `hookspath` is judged, whatever else it holds.
///
/// Scenario: the key in three cases of letters, in lines that name none of
/// the three programs.
///
/// Expected behavior:
/// - each line is judged.
#[test]
fn a_line_that_names_the_hooks_path_is_judged() {
    for line in [
        "export GIT_CONFIG_KEY_0=core.hooksPath",
        "X=core.hookspath",
        "echo CORE.HOOKSPATH",
    ] {
        assert!(judged(line), "{line}");
    }
}
