// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a line holds its command: after variables and wrapping words, in
//! what the line substitutes, and in what it gives a shell.

use super::{forced, on_topic};
use crate::hook::shell::{Refusal, SHELLS, WRAPPERS, judge};

/// The command is found after a wrapping word, whatever stands between.
///
/// Scenario: a forced push after each of the 29 wrapping words; then after
/// a wrapper with an option, with an option and its value, and with a
/// number; after a function's name and brace, in both ways of writing one;
/// and after a variable set for a wrapper.
///
/// Expected behavior:
/// - the list of wrapping words holds the 29 written here;
/// - each line is refused as a forced push.
#[test]
fn the_command_is_found_after_a_wrapping_word() {
    let wrappers = [
        "!",
        "{",
        "builtin",
        "caffeinate",
        "chrt",
        "command",
        "do",
        "doas",
        "elif",
        "else",
        "env",
        "exec",
        "function",
        "gtimeout",
        "if",
        "ionice",
        "nice",
        "nohup",
        "setsid",
        "stdbuf",
        "sudo",
        "taskset",
        "then",
        "time",
        "timeout",
        "unbuffer",
        "until",
        "while",
        "xcrun",
    ];
    assert_eq!(WRAPPERS, wrappers);
    let mut lines: Vec<String> = wrappers
        .iter()
        .map(|wrapper| format!("{wrapper} git push -f"))
        .collect();
    lines.extend(
        [
            "env -i git push -f",
            "env -u GIT_DIR git push -f",
            "sudo -u root git push -f",
            "nice -n 10 git push -f",
            "timeout 600 git push -f",
            "stdbuf -oL git push -f",
            "caffeinate -i git push -f",
            "/usr/bin/env git push -f",
            "function f { git push -f; }; f",
            "f() { git push -f; }; f",
            "A=1 timeout 5 git push -f",
        ]
        .map(str::to_owned),
    );

    for line in lines {
        assert_eq!(on_topic(&line), Some(forced("-f")), "{line}");
    }
}

/// The command is found wherever the line holds it.
///
/// Scenario: a forced push after `cd … &&`, after a variable set for it,
/// behind a path, with the program in another case of letters, with tabs
/// between its words, after an option of git and its value, inside `$(…)`, inside backticks within double quotes, in a subshell, after a
/// line feed, after a pipe, after a comment's line, and after text that the
/// reader must pass over: an arithmetic shift, a comment inside backticks, a
/// quote escaped in `$'…'`, and the body of a here-document.
///
/// Expected behavior:
/// - each line is refused as a forced push.
#[test]
fn the_command_is_found_wherever_the_line_holds_it() {
    for line in [
        "cd /r && git push -f",
        "GIT_TRACE=1 git push -f",
        "/usr/bin/git push -f",
        "GIT push -f",
        "/usr/bin/Git push -f",
        "git\tpush\t-f",
        "git --attr-source HEAD push -f",
        "echo $(git push -f)",
        "echo \"now `git push -f` done\"",
        "(cd /r; git push -f)",
        "ls\ngit push -f",
        "ls | git push -f",
        "# a note\ngit push -f",
        "x=$((1 << 4))\ngit push -f",
        "echo `date #x` && git push -f",
        "echo $'it\\'s'; git push -f",
        "cat <<EOF > note.txt\n$(git push -f)\nEOF",
        "cat <<'EOF'\ntext\nEOF\ngit push -f",
    ] {
        assert_eq!(on_topic(line), Some(forced("-f")), "{line}");
    }
}

/// What a shell is given to run is judged as a line of its own.
///
/// Scenario: a forced push as the `-c` script of each of the six shells;
/// behind a long option and `-c`, and in a script that starts another
/// shell; fed to a shell by a here-document, quoted and not, and by a
/// here-string.
///
/// Expected behavior:
/// - the list of shells holds the six written here;
/// - each line is refused as a forced push.
#[test]
fn what_a_shell_is_given_to_run_is_judged() {
    let shells = ["bash", "dash", "fish", "ksh", "sh", "zsh"];
    assert_eq!(SHELLS, shells);
    let mut lines: Vec<String> = shells
        .iter()
        .map(|shell| format!("{shell} -c 'git push -f'"))
        .collect();
    lines.extend(
        [
            "bash --norc -c 'git push -f'",
            "bash -lc \"sh -c 'git push -f'\"",
            "bash <<'EOF'\ngit push -f\nEOF",
            "bash <<EOF\ngit push -f\nEOF",
            "sh -s <<< 'git push -f'",
        ]
        .map(str::to_owned),
    );

    for line in lines {
        assert_eq!(on_topic(&line), Some(forced("-f")), "{line}");
    }
}

/// A line whose words the shell builds when it runs, or that hands its
/// script to a shell by a pipe or a file, is not judged.
///
/// Scenario: a forced push through a variable, an alias, `xargs`, `eval`, a
/// pipe into a shell, and a script file written and then run; a refused
/// command that is only the words of `echo`, or one quoted word; and a
/// shell's long option before a word that is no `-c` script.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn a_line_whose_words_the_shell_builds_is_not_judged() {
    for line in [
        "G=git; $G push -f",
        "alias gp='git push -f'; gp",
        "echo origin | xargs git push -f",
        "eval \"git push -f\"",
        "echo 'git push -f' | sh",
        "printf 'git push -f\\n' > x.sh && sh x.sh",
        "echo git push -f",
        "echo 'git push --force origin main'",
        "grep -rn 'commit -n' docs",
        "bash --norc 'git push -f'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A line with quotes, a line feed and a substitution is read as text, and
/// each of its commands is judged.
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

    assert_eq!(on_topic(commit), None);
    assert_eq!(
        on_topic(&format!("{commit} && git push --force")),
        Some(forced("--force"))
    );
}

/// A line that nests deeper than the guard reads is refused unread.
///
/// Scenario: a forced push inside 40 levels of `$(…)`; then as the script of
/// eight shells, each quoting the next, and of nine; then `ls -la`, which
/// holds nothing of a refusal, inside the same 40 levels.
///
/// Expected behavior:
/// - the 40 levels are refused as unread;
/// - eight scripts deep, the push is read and refused as forced;
/// - nine scripts deep, the line is refused as unread;
/// - the 40 levels around `ls -la` go ahead: a line that the plain test
///   does not judge is not read at all.
#[test]
fn a_line_nested_too_deep_is_refused_unread() {
    let substituted = format!("{}git push -f{}", "$(".repeat(40), ")".repeat(40));
    let scripted = |levels: usize| {
        (0..levels).fold("git push -f".to_owned(), |script, _| {
            format!("sh -c {script:?}")
        })
    };

    assert_eq!(on_topic(&substituted), Some(Refusal::Unread));
    assert_eq!(on_topic(&scripted(8)), Some(forced("-f")));
    assert_eq!(on_topic(&scripted(9)), Some(Refusal::Unread));
    let harmless = format!("{}ls -la{}", "$(".repeat(40), ")".repeat(40));
    assert_eq!(judge(&harmless, Some("topic")), None);
}
