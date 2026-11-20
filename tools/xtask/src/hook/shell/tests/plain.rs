// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which lines are judged at all: the test that the shim makes too.

use super::{forced, on_topic, refused};
use crate::hook::shell::plain::{BLANKS, BREAKS, PROGRAMS, judged, needed};
use crate::hook::shell::{Refusal, judge};

/// Every refused line is judged, plain and as the harness quotes it.
///
/// Scenario: every line that the files of this folder list as refused, and
/// each of them again as a JSON string inside the harness's input.
///
/// Expected behavior:
/// - the files list 81 lines;
/// - each line is judged;
/// - each is judged in its quoted form too, which is what the shim reads.
#[test]
fn every_refused_line_is_judged() {
    let lines = refused();
    assert_eq!(lines.len(), 81);
    for line in lines {
        assert!(judged(line), "{line}");
        let quoted = serde_json::json!({ "tool_input": { "command": line } }).to_string();
        assert!(judged(&quoted), "{quoted}");
    }
}

/// A line that names no program, or holds no word that a refusal needs, is
/// not judged, and goes ahead.
///
/// Scenario: lines with no program of the three; lines of git and of cargo
/// with no needed word, the ones that mend a tree among them (staging, a
/// commit, a commit with its message in a file, a stash, a build,
/// `verify --fast`); and lines that hold `xtask` only as part of a path.
///
/// Expected behavior:
/// - none of them is judged;
/// - each goes ahead, with no branch known.
#[test]
fn a_line_with_no_program_or_no_needed_word_is_not_judged() {
    for line in [
        "ls -la",
        "rustc --version",
        "uvx reuse lint",
        "git status",
        "git add -A",
        "git commit -m 'a message'",
        "git commit -am 'mend the tool'",
        "git commit -F .git/message.txt",
        "git stash",
        "git diff -- tools/xtask",
        "git log --oneline",
        "cargo build -p xtask",
        "cargo xtask verify --fast",
        "cargo xtask verify --tests",
        "cargo fmt --all",
        "cargo xtask gen --all",
        "cat tools/xtask/src/lib.rs",
        "ls tools/xtask/src",
        "sh .claude/hooks/hook.sh build",
        "push it; test it; -n",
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
/// and `cargo test` with empty quotes inside its program.
///
/// Expected behavior:
/// - each line is judged;
/// - each push is refused as forced, and the run of tests as a whole run.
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
/// Scenario: each of the three programs, with the word `push` beside it:
/// alone, behind a path, in capitals, as a folder of a path, and as the
/// start of a longer word.
///
/// Expected behavior:
/// - the list holds the three written here;
/// - the first three forms are judged, and the last two are not.
#[test]
fn a_program_is_named_alone_or_as_the_last_part_of_a_path() {
    let programs = ["git", "cargo", "xtask"];
    assert_eq!(PROGRAMS, programs);
    for program in programs {
        assert!(judged(&format!("{program} push")), "{program}");
        assert!(judged(&format!("/usr/bin/{program} push")), "{program}");
        assert!(
            judged(&format!("{} push", program.to_uppercase())),
            "{program}"
        );
        assert!(
            !judged(&format!("ls tools/{program}/src push")),
            "{program}"
        );
        assert!(!judged(&format!("{program}s push")), "{program}");
    }
}

/// A refusal needs one of six kinds of word, or `verify` and `--all`
/// together.
///
/// Scenario: each word that a refusal needs, and beside each a word that is
/// close to it and that none needs; then lines of cargo that hold `verify`
/// and `--all` together, and each alone.
///
/// Expected behavior:
/// - `push`, `test`, `t` and `nextest` are needed, and so are `--no-v` and
///   longer, and one dash with an `n` among its letters;
/// - `pushed`, `tests`, `--tests`, `--all`, `--no-`, `-m`, `--name` and `n`
///   are not;
/// - a line of cargo with `verify` and `--all` is judged, in either order,
///   and one with only one of the two is not.
#[test]
fn a_refusal_needs_one_of_six_kinds_of_word_or_verify_and_all() {
    for word in [
        "push",
        "test",
        "t",
        "nextest",
        "--no-v",
        "--no-verify",
        "-n",
        "-an",
        "-nm",
    ] {
        assert!(needed(word), "{word}");
    }
    for word in [
        "pushed", "tests", "--tests", "--all", "--no-", "-m", "--name", "n",
    ] {
        assert!(!needed(word), "{word}");
    }
    assert!(judged("cargo xtask verify --all"));
    assert!(judged("cargo xtask --all verify"));
    assert!(!judged("cargo xtask verify --fast"));
    assert!(!judged("cargo fmt --all"));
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
