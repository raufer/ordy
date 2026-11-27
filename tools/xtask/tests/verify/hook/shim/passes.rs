// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the shim answers by itself, with no program started, and that it
//! runs no part of its input.

use xtask::hook::shell::judged;

use crate::hook::shim::{Scratch, beside, first_stop, second_stop, shell_call, write_call};

/// A call that the guard would pass starts no program.
///
/// Scenario: with nothing at all on `PATH`: eighteen lines that the guard
/// does not judge, the ones that mend a tree among them (staging, a commit
/// with its message on the line, one whose message holds `test` and one
/// with its message in a file, a stash, a read of the tool's sources, a
/// build alone and with `| tail -n 20` after it, the formatter,
/// `verify --fast` alone and with `| tail -n 5`, `git log | head -n 5`, the
/// shim's own build); a write under each of the four modes that count as
/// attended; and a stop that the harness marks as already continued.
///
/// Expected behavior:
/// - each run exits 0;
/// - each prints nothing on either stream, so no program was looked for.
#[test]
fn a_call_that_the_guard_would_pass_starts_no_program() {
    let scratch = Scratch::new("passes").expect("the scratch folder is made");
    let nothing = scratch.nothing();
    let mut calls: Vec<(&str, String)> = [
        "ls -la",
        "git status",
        "git add -A",
        "git commit -m 'mend the tool'",
        "git commit -F .git/message.txt",
        "git commit -m 'test(xtask): the tests of the tool'",
        "git stash",
        "git diff -- tools/xtask",
        "git log --oneline | head -n 5",
        "cat tools/xtask/src/lib.rs",
        "ls tools/xtask/src",
        "cargo build -p xtask",
        "cargo build -p xtask 2>&1 | tail -n 20",
        "cargo fmt --all",
        "cargo xtask verify --fast",
        "cargo xtask verify --fast 2>&1 | tail -n 5",
        "sh .claude/hooks/hook.sh build",
        "echo \"a\\\\b $HOME 'quoted' \\n\"",
    ]
    .iter()
    .map(|line| ("shell", shell_call(line)))
    .collect();
    for mode in ["default", "plan", "acceptEdits", "auto"] {
        calls.push(("edit", write_call(mode, None)));
    }
    calls.push(("stop", second_stop()));

    let run = |(event, input): (&str, String)| {
        let ran = scratch.run(event, &input, &nothing, &[]);
        (input, ran)
    };
    let ran = beside(calls, &run);

    for (input, ran) in ran {
        let ran = ran.expect("the shim runs");
        assert_eq!(ran.code, Some(0), "{input}");
        assert_eq!((ran.out.as_str(), ran.err.as_str()), ("", ""), "{input}");
    }
}

/// Gives each of `lines` to the shim, with a stand-in for the tool that
/// records its start and answers nothing; returns, for each line, whether
/// the run exited 0 and whether the stand-in was started. One folder serves
/// every line, each with a record of its own, and the lines run beside each
/// other.
pub(crate) fn started_for(name: &str, lines: &[&str]) -> std::io::Result<Vec<(bool, bool)>> {
    let scratch = Scratch::new(name)?;
    scratch.tool("exit 0")?;
    let path = scratch.stand_ins();
    let numbered: Vec<(usize, &str)> = lines.iter().copied().enumerate().collect();
    let run = |(at, line): (usize, &str)| -> std::io::Result<(bool, bool)> {
        let record = format!("-{at}");
        let vars = [("HOOK_TEST_RECORD", record.as_str())];
        let ran = scratch.run("shell", &shell_call(line), &path, &vars)?;
        Ok((ran.code == Some(0), scratch.recorded(&record)))
    };
    beside(numbered, &run).into_iter().collect()
}

/// The shim starts the program for a line that the tool judges.
///
/// Scenario: 29 lines that the tool's own test judges, each written
/// plainly: a push by four spellings of git, a commit that skips the hooks
/// by three, a commit whose message holds the word `push`, a run of every
/// test by four, one of them with cargo behind a path and in another case
/// of letters, and `verify --all` by two; then git's own programs by their
/// names, `git send-pack`, `git am -n`, an alias and an included file given
/// on the line, the two variables that give git a file of configuration,
/// the program `cargo-nextest`, a refused command behind `rustup run`
/// and `find -exec`, and `cargo llvm-cov`, alone and with a command that
/// runs no test.
///
/// Expected behavior:
/// - the tool's own test judges each of the 29;
/// - each run exits 0, and the stand-in for the tool was started.
#[test]
fn the_shim_starts_the_program_for_a_line_that_the_tool_judges() {
    let lines = [
        "git push",
        "git  push --force",
        "/usr/bin/git push origin main",
        "GIT push -f",
        "git commit -n -m x",
        "git commit -anm x",
        "git commit --no-verif -m x",
        "git commit -m 'fix(xtask): a push that names no branch'",
        "cargo test",
        "cargo t",
        "cargo nextest r",
        "/usr/local/bin/Cargo t",
        "cargo xtask verify --all",
        "./target/debug/xtask verify --all",
        "git-push --force",
        "/usr/lib/git-core/GIT-SEND-PACK . main",
        "git send-pack --force . main",
        "git am -n a.patch",
        "git-commit -n -m x",
        "git -c alias.p=push p -f",
        "git -c include.path=/tmp/cfg commit -m x",
        "git -c includeIf.onbranch:x.path=/tmp/cfg commit",
        "GIT_CONFIG_GLOBAL=/tmp/cfg git commit -m x",
        "export GIT_CONFIG_SYSTEM=/tmp/cfg",
        "cargo-nextest nextest run",
        "rustup run stable cargo test",
        "find . -name x -exec git push -f ;",
        "cargo llvm-cov --workspace",
        "cargo llvm-cov report",
    ];
    assert!(lines.iter().all(|line| judged(line)));

    let started = started_for("judged", &lines).expect("the shim runs");
    assert_eq!(started, [(true, true); 29]);
}

/// The shim takes a line plain before it tests it, as the tool does.
///
/// Scenario: 27 lines that the tool's own test judges only once quotes
/// and backslashes are taken off, a joined line is joined, or the text is
/// cut at a tab, a line feed, a parenthesis, `;`, `|` or `$`; the one line
/// that names `hookspath`; and fourteen lines that the guard's reader
/// refuses, with a piece of the deciding word in `$'…'` or `$"…"`, or the
/// hooks' key cut by a quote, a backslash or a joined line.
///
/// Expected behavior:
/// - the tool's own test judges each of the 27;
/// - each run exits 0, and the stand-in for the tool was started.
#[test]
fn the_shim_takes_a_line_plain_before_it_tests_it() {
    let lines = [
        "git\tpush -f",
        "git pu''sh -f",
        "git pus\\h -f",
        "g\"\"it push -f",
        "\\git push -f",
        "git pu\\\nsh -f",
        "gi\\t push -f",
        "$'git' push",
        "x$git push",
        "echo hi\ngit push",
        "(git push -f)",
        "x;git push|cat",
        "export GIT_CONFIG_KEY_0=core.hooksPath",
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
    ];
    assert!(lines.iter().all(|line| judged(line)));

    let started = started_for("plain", &lines).expect("the shim runs");
    assert_eq!(started, [(true, true); 27]);
}

/// The shim starts no program for a line that the tool does not judge.
///
/// Scenario: 36 lines that the tool's own test does not judge: lines with
/// no program of the three; lines of git and of cargo with no word that a
/// refusal needs, a commit with its message in a file among them; lines
/// that hold a needed word for another program (`-n` for `head`, `tail`
/// and `git grep`, `test` in the message of a commit, `push` beside cargo,
/// `test` beside git, `--no-verify` beside cargo, `verify --all` beside
/// git); a commit with `--no-edit`, a long option that holds an `n`; lines
/// that name a program only inside a path or a longer word; a line whose
/// backslashes are themselves escaped; and lines that only resemble git's
/// own programs, `am -n`, an alias, the program `cargo-nextest`, the
/// subcommand `llvm-cov` and the two variables, or that hold `$'…'` beside
/// words that decide nothing.
///
/// Expected behavior:
/// - the tool's own test judges none of the 36;
/// - each run exits 0, and the stand-in for the tool was not started.
#[test]
fn the_shim_starts_no_program_for_a_line_that_the_tool_does_not_judge() {
    let lines = [
        "ls -la",
        "git status",
        "git commit -m 'a message'",
        "git commit -m \"it's a \\\"quoted\\\" word\"",
        "git commit -F .git/message.txt",
        "git commit -m 'test(xtask): the tests of the tool'",
        "git diff -- tools/xtask",
        "git log --oneline | head -n 5",
        "git grep -n judged",
        "git test",
        "git verify --all",
        "git-pushed",
        "gits-push origin",
        "cargo am -n",
        "git alias",
        "cargo include.path alias.p",
        "cargo-nextests t",
        "echo git_config_global",
        "echo $'x' $\"y\" git",
        "git commit --no-edit --amend",
        "cargo publish --no-verify",
        "cargo build -p xtask",
        "cargo build -p xtask 2>&1 | tail -n 20",
        "cargo push",
        "cargo xtask verify --tests",
        "cat tools/xtask/src/lib.rs",
        "ls tools/git/src push",
        "gits push",
        "git a\\\\npush",
        "push it; test it; -n",
        "git log --oneline",
        "cargo fmt --all",
        "sh .claude/hooks/hook.sh build",
        "git stash",
        "cargo llvm-covs",
        "git llvm-cov",
    ];
    assert!(!lines.iter().any(|line| judged(line)));

    let started = started_for("not-judged", &lines).expect("the shim runs");
    assert_eq!(started, [(true, false); 36]);
}

/// An input longer than the first test reads is handed to the program
/// unread, and refused while the program is missing.
///
/// Scenario: `ls` and a word of `x`s, which no test judges, as an input of
/// 8,192 characters and as one of 8,193, with a stand-in for the tool; then
/// the longer one with the program missing and no `cargo` on `PATH`.
///
/// Expected behavior:
/// - the two inputs hold 8,192 and 8,193 characters;
/// - the input of 8,192 is read and passed: exit 0, the stand-in not
///   started;
/// - the input of 8,193 reaches the stand-in;
/// - with the program missing it is refused: exit 2, and standard error is
///   exactly the text below, which says that a call so long is handed to
///   the program unread.
#[test]
fn an_input_longer_than_the_first_test_reads_is_handed_to_the_program() {
    let sized = |size: usize| {
        let room = size - shell_call("ls ").len();
        shell_call(&format!("ls {}", "x".repeat(room)))
    };
    let (short, long) = (sized(8_192), sized(8_193));
    assert_eq!((short.len(), long.len()), (8_192, 8_193));
    let scratch = Scratch::new("long-input").expect("the scratch folder is made");
    scratch.tool("exit 0").expect("the stand-in is written");
    let path = scratch.stand_ins();
    let without = Scratch::new("long-input-missing").expect("the scratch folder is made");

    let read = scratch
        .run("shell", &short, &path, &[("HOOK_TEST_RECORD", "-short")])
        .expect("the shim runs");
    let handed = scratch
        .run("shell", &long, &path, &[("HOOK_TEST_RECORD", "-long")])
        .expect("the shim runs");
    let refused = without
        .run("shell", &long, &without.stand_ins(), &[])
        .expect("the shim runs");

    assert_eq!((read.code, scratch.recorded("-short")), (Some(0), false));
    assert_eq!((handed.code, scratch.recorded("-long")), (Some(0), true));
    assert_eq!((refused.code, refused.out.as_str()), (Some(2), ""));
    assert_eq!(
        refused.err,
        "The guard could not start, so it refuses this line and does not pass it unjudged: the repository's tool is not built for this checkout. Its build could not be started: `cargo` is not on `PATH`. This call holds more than 8192 characters, and one that long is handed to the program unread, so it is refused while the program is missing. Give its long part in a file, or make the call in parts.\n"
    );
}

/// The shim runs no part of its input.
///
/// Scenario: with the machine's programs on `PATH`, six calls whose command
/// would each make a file if any part of it were run: in `$(…)`, in
/// backticks, by a redirection, in the body of a here-document, after `;`,
/// and as the whole line; then a stop and a write whose texts hold the same
/// `$(…)`.
///
/// Expected behavior:
/// - each run ends, with exit 0 or 2;
/// - no file that an input names exists afterwards.
#[test]
fn the_shim_runs_no_part_of_its_input() {
    let scratch = Scratch::new("runs-nothing").expect("the scratch folder is made");
    scratch.tool("exit 0").expect("the stand-in is written");
    let marker = |name: &str| scratch.path(name).display().to_string();
    let commands = [
        format!("git push $(touch {})", marker("m1")),
        format!("git push `touch {}`", marker("m2")),
        format!("git commit -m x > {}", marker("m3")),
        format!("git commit -F - <<EOF\n$(touch {})\nEOF", marker("m4")),
        format!("git status; touch {}", marker("m5")),
        format!("touch {}", marker("m6")),
    ];
    let mut calls: Vec<(&str, String)> = commands
        .iter()
        .map(|command| ("shell", shell_call(command)))
        .collect();
    calls.push((
        "stop",
        first_stop().replace("Done;", &format!("$(touch {})", marker("m7"))),
    ));
    calls.push((
        "edit",
        write_call(
            "dontAsk",
            Some(("note", &format!("$(touch {})", marker("m8")))),
        ),
    ));

    for (event, input) in calls {
        let ran = scratch
            .run(event, &input, &scratch.with_machine(), &[])
            .expect("the shim runs");

        assert!(matches!(ran.code, Some(0 | 2)), "{input}: {:?}", ran.code);
    }
    for name in ["m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8"] {
        assert!(!scratch.path(name).exists(), "{name} was made");
    }
}
