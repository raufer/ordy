// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a line holds its command: after variables and wrapping words, in
//! what the line substitutes, and in what it gives a shell.

use super::{forced, on_topic};
use crate::hook::shell::wrap::WRAPPERS;
use crate::hook::shell::{Refusal, SHELLS, judge};

/// The wrapping words with their shapes, as this test states them: the
/// name, the options that take a value, the options whose value is a
/// command line, and the words of its own that stand before the command.
const SHAPES: [(&str, &[&str], &[&str], &str); 36] = [
    ("!", &[], &[], ""),
    ("arch", &["-arch", "-d", "-e"], &[], ""),
    ("builtin", &[], &[], ""),
    ("caffeinate", &["-t", "-w"], &[], ""),
    ("chrt", &["-T", "-P", "-D"], &[], "10"),
    ("command", &[], &[], ""),
    ("direnv", &[], &[], "exec ."),
    ("do", &[], &[], ""),
    ("doas", &["-u", "-C"], &[], ""),
    ("elif", &[], &[], ""),
    ("else", &[], &[], ""),
    (
        "env",
        &["-u", "--unset", "-C", "--chdir", "-P"],
        &["-S", "--split-string"],
        "",
    ),
    ("exec", &["-a"], &[], ""),
    ("find", &[], &[], ". -name x -exec"),
    (
        "flock",
        &["-w", "--wait", "--timeout", "-E", "--conflict-exit-code"],
        &["-c", "--command"],
        "/tmp/lock",
    ),
    ("function", &[], &[], "f {"),
    (
        "gtimeout",
        &["-s", "--signal", "-k", "--kill-after"],
        &[],
        "600",
    ),
    ("if", &[], &[], ""),
    (
        "ionice",
        &["-c", "--class", "-n", "--classdata", "-p", "--pid"],
        &[],
        "",
    ),
    ("nice", &["-n", "--adjustment"], &[], ""),
    ("nohup", &[], &[], ""),
    ("rustup", &[], &[], "run stable"),
    ("script", &["-t", "-T"], &["-c", "--command"], "/dev/null"),
    ("setsid", &[], &[], ""),
    (
        "stdbuf",
        &["-i", "--input", "-o", "--output", "-e", "--error"],
        &[],
        "",
    ),
    (
        "sudo",
        &[
            "-u", "--user", "-g", "--group", "-h", "--host", "-p", "--prompt", "-C", "-D",
            "--chdir", "-R", "--chroot", "-T", "-r", "--role", "-t", "--type", "-U",
        ],
        &[],
        "",
    ),
    ("taskset", &[], &[], "0x3"),
    ("then", &[], &[], ""),
    ("time", &["-o", "--output", "-f", "--format"], &[], ""),
    (
        "timeout",
        &["-s", "--signal", "-k", "--kill-after"],
        &[],
        "600",
    ),
    ("unbuffer", &[], &[], ""),
    ("until", &[], &[], ""),
    ("watch", &["-n", "--interval"], &[], ""),
    ("while", &[], &[], ""),
    (
        "xcrun",
        &["--sdk", "-sdk", "--toolchain", "-toolchain"],
        &[],
        "",
    ),
    ("{", &[], &[], ""),
];

/// After a wrapping word the program is the first word that is neither its
/// option, an option's value, nor one of its own words.
///
/// Scenario: the members are the 36 wrapping words of `SHAPES`, written out
/// in this file. For each: a forced push after the word, a flag `-x` and its
/// own words; the same with `echo` before the push; the push after each of
/// its options that take a value, with the value `v`; and the push as the
/// one quoted word after each of its options whose value is a command line.
///
/// Expected behavior:
/// - the tool's table holds the 36 names, each with the options that this
///   file gives it;
/// - behind each word in its shape, the push is refused as forced;
/// - with `echo` first, the line goes ahead: the program is `echo`;
/// - after each option that takes a value, the value is no program, and the
///   push is refused;
/// - a command line given by an option is judged, and the push refused.
#[test]
fn after_a_wrapping_word_the_program_is_the_first_word_that_is_not_its_own() {
    let table: Vec<(&str, &[&str], &[&str])> = WRAPPERS
        .iter()
        .map(|wrapper| (wrapper.name, wrapper.valued, wrapper.lines))
        .collect();
    let stated: Vec<(&str, &[&str], &[&str])> = SHAPES
        .iter()
        .map(|(name, valued, lines, _)| (*name, *valued, *lines))
        .collect();
    assert_eq!(table, stated);

    for (name, valued, lines, own) in SHAPES {
        let refused = format!("{name} -x {own} git push -f");
        assert_eq!(on_topic(&refused), Some(forced("-f")), "{refused}");
        let passed = format!("{name} -x {own} echo git push -f");
        assert_eq!(on_topic(&passed), None, "{passed}");
        for option in valued {
            let line = format!("{name} {option} v {own} git push -f");
            assert_eq!(on_topic(&line), Some(forced("-f")), "{line}");
        }
        for option in lines {
            let line = format!("{name} {option} 'git push -f' {own}");
            assert_eq!(on_topic(&line), Some(forced("-f")), "{line}");
        }
    }
}

/// A wrapping word is read in the forms a person writes it, and one that
/// runs nothing hides nothing and refuses nothing.
///
/// Scenario: a forced push behind `env` by a path and with a variable set
/// for the command; behind a function in both ways of writing one; behind a
/// variable set for a wrapper; behind three wrapping words in a row; behind
/// each of the four words of `find` that run a command; with a second
/// program's name among its own words; and as the one quoted word that
/// `watch` gives a shell. Then lines whose wrapping word runs another
/// program or none: `time echo`, `rustup` and `direnv` with another first
/// word, `find` with no word that runs a command, and `command -v`.
///
/// Expected behavior:
/// - each line of the first kind is refused as a forced push;
/// - each line of the second kind goes ahead.
#[test]
fn a_wrapping_word_is_read_as_a_person_writes_it() {
    for line in [
        "/usr/bin/env git push -f",
        "env -i A=1 git push -f",
        "function f { git push -f; }; f",
        "f() { git push -f; }; f",
        "A=1 timeout 5 git push -f",
        "sudo -u root env A=1 nice -n 5 git push -f",
        "find . -name x -exec git push -f ;",
        "find . -execdir git push -f ;",
        "find . -ok git push -f ;",
        "find . -okdir git push -f ;",
        "nice git push -f cargo",
        "watch -n 2 'git push -f'",
    ] {
        assert_eq!(on_topic(line), Some(forced("-f")), "{line}");
    }
    for line in [
        "time echo git push --force",
        "timeout 5 echo git push -f",
        "rustup show stable git push -f",
        "rustup which cargo",
        "direnv allow . git push -f",
        "find . -name git -print push -f",
        "command -v git",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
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

/// The words after a script that the line runs are read as a command of
/// their own.
///
/// Scenario: a forced push as the arguments of a script: a file given to
/// each of the six shells; a file with no ending given to a shell by its
/// path, after the shell's options, and after `-o` and its value; the
/// arguments of the text after `-c`, behind an option that opens with `+`
/// and behind each of the shell's six options that take a value; a file
/// run by its own name with each shell's name as its ending, behind a
/// path, in capitals, with a name that opens as one of git's own programs
/// does, and with options of its own first; a file run by
/// `.` and by `source`; the text after `-c`, where the push stands from
/// the name that the text is given and from the word after it; the
/// arguments of a script that `-s` reads from standard input; and one
/// script that runs another.
///
/// Expected behavior:
/// - each line is refused as a forced push.
#[test]
fn the_words_after_a_script_are_read_as_a_command() {
    let mut lines: Vec<String> = SHELLS
        .iter()
        .flat_map(|shell| {
            [
                format!("{shell} act.{shell} git push -f"),
                format!("./act.{shell} git push -f"),
            ]
        })
        .collect();
    lines.extend(
        [
            "/bin/sh ../scratch/act git push -f",
            "bash -eu act git push -f",
            "bash -o pipefail act git push -f",
            "bash +O extglob --rcfile rc act git push -f",
            "bash +e -c '\"$@\"' act git push -f",
            "scratch/ACT.SH git push -f",
            "./git-act.sh git push -f",
            "./act.sh --quiet -v git push -f",
            ". ./act.sh git push -f",
            "source act git push -f",
            "sh -c '\"$0\" \"$@\"' git push -f",
            "sh -c '\"$@\"' act git push -f",
            "sh -s git push -f <<< '\"$@\"'",
            "sh one.sh sh two.sh git push -f",
        ]
        .map(str::to_owned),
    );
    lines.extend(
        ["-o", "+o", "-O", "+O", "--rcfile", "--init-file"]
            .map(|option| format!("bash {option} v -c '\"$@\"' act git push -f")),
    );

    for line in lines {
        assert_eq!(on_topic(&line), Some(forced("-f")), "{line}");
    }
}

/// A script's arguments that are no refused command go ahead, and so does
/// a refused command where no reading of the line makes it the arguments
/// of a script.
///
/// Scenario: behind a script given to `sh`, a push of a named branch and
/// the opening of a pull request; a forced push as one quoted word; the
/// push at the fourth place after the shell's options, one past the last
/// place where a command is looked for; behind a file that is run by its own name and has no shell's
/// ending, one of them a name that ends in `sh` with no `.` before it;
/// behind such a file run by another program; and behind a
/// script's own option and that option's value.
///
/// Expected behavior:
/// - each line goes ahead.
#[test]
fn what_a_script_is_given_goes_ahead_where_it_is_no_refused_command() {
    for line in [
        "sh act.sh git push origin topic",
        "sh act.sh gh pr create --base main --head topic --title x --body-file b.md",
        "sh act.sh 'git push -f'",
        "sh act.sh one two git push -f",
        "./act git push -f",
        "./refresh git push -f",
        "python3 act.py git push -f",
        "./act.sh --as bot git push -f",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A call of `gh` that a script is handed is found at any later place
/// among the script's words, where `gh` stands as a word of its own.
///
/// Scenario: a merge by `gh pr merge`, an approving review and a
/// dismissal by the API as the arguments of a script, behind one, two and
/// five words of the script's own, an option with its value among them:
/// the script given to `sh`, run by its own name, run by `.`, and as the
/// text after `-c`; `gh` behind a path and in capitals; and a body of JSON
/// that merges, fed to a shell whose script is handed `gh api graphql`.
/// Then lines that a script is handed and that are no refused act: a pull
/// request viewed and opened and an armed merge turned off, behind words of
/// the script's own; the three words with no `gh`; `gh` as a piece of a
/// longer word and as a folder of a path; and a refused command of `gh` as
/// one quoted word.
///
/// Expected behavior:
/// - each line of the first kind is refused, as a merge, an approval or a
///   dismissal;
/// - each line of the second kind goes ahead.
#[test]
fn a_call_of_gh_is_found_at_any_place_after_a_script() {
    let merged = [
        "sh act.sh --as helper gh pr merge 41 --squash",
        "sh act.sh one two three four five gh pr merge 41",
        "./act.sh helper gh pr merge 41",
        "./act.sh --as helper --quiet gh pr merge 41 --auto",
        ". ./act.sh helper now gh pr merge 41",
        "sh -c 'shift; \"$@\"' act helper gh pr merge 41",
        "sh act.sh one two three /opt/homebrew/bin/gh pr merge 41",
        "sh act.sh one two three GH pr merge 41",
        "sh act.sh helper gh api graphql --input - <<'EOF'\n{\"query\": \"mutation { enqueuePullRequest(input: {}) { clientMutationId } }\"}\nEOF",
    ];
    for line in merged {
        assert_eq!(on_topic(line), Some(Refusal::MergedByHand), "{line}");
    }
    assert_eq!(
        on_topic("sh act.sh --as helper gh pr review 41 --approve"),
        Some(Refusal::ApprovedByHand)
    );
    assert_eq!(
        on_topic("./act.sh helper now gh api -X PUT repos/o/r/pulls/41/reviews/7/dismissals"),
        Some(Refusal::DismissedByHand)
    );
    for line in [
        "sh act.sh --as helper gh pr view 41 --json mergeable",
        "./act.sh helper gh pr create --base main --head topic --title 'docs(api): merge and review' --body-file b.md",
        "sh act.sh helper now gh pr merge 41 --disable-auto",
        "sh act.sh merge review api",
        "sh act.sh helper ghost pr merge 41",
        "sh act.sh helper tools/gh/notes pr merge 41",
        "sh act.sh helper 'gh pr merge 41'",
    ] {
        assert_eq!(on_topic(line), None, "{line}");
    }
}

/// A shell that is given a script is read eight deep, and refused unread
/// beyond; scripts that are run by their own names are read however many
/// they are.
///
/// Scenario: a forced push behind eight scripts, each given to `sh` and
/// each the argument of the one before, and behind nine; then behind
/// 20,000 scripts that are run by their own names, each the argument of
/// the one before.
///
/// Expected behavior:
/// - eight shells deep, the push is read and refused as forced;
/// - nine deep, the line is refused as unread;
/// - behind the 20,000 scripts, the push is read and refused as forced.
#[test]
fn scripts_nested_too_deep_are_refused_unread() {
    let nested = |levels: usize| format!("{}git push -f", "sh act.sh ".repeat(levels));
    let many = format!("{}git push -f", "./act.sh ".repeat(20_000));

    assert_eq!(on_topic(&nested(8)), Some(forced("-f")));
    assert_eq!(on_topic(&nested(9)), Some(Refusal::Unread));
    assert_eq!(on_topic(&many), Some(forced("-f")));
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
