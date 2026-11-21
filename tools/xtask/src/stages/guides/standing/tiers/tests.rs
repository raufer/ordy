// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which command `GUIDE-007` holds a guide to, through the guard's own
//! judgment and with its own reason, and where in a guide a command is one
//! that the guide prescribes.

use super::{findings, refused};
use crate::hook::shell::Refusal;
use crate::stages::guides::roster::{Guide, Kind};

/// What every fix of the lint ends with.
const RULE: &str = "A guide prescribes what the guard passes; a rule that forbids a command names it in a code span of its prose, outside `## Commands`.";

/// The lines that `GUIDE-007` prints for a hub at `tools/AGENTS.md`.
fn printed(text: &str) -> Vec<String> {
    let guide = Guide {
        path: "tools/AGENTS.md".to_owned(),
        kind: Kind::Hub,
        text: text.to_owned(),
    };
    findings(&guide).iter().map(ToString::to_string).collect()
}

/// The start of each of `lines`, up to the command that the finding names.
fn heads(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .map(|line| line.split(", which").next().unwrap_or_default())
        .collect()
}

/// The guard's refusal of a run of every test, which names `command`.
fn every_test(command: &str) -> Refusal {
    Refusal::WholeTests(command.to_owned())
}

/// `cargo xtask verify` with `--all` is refused as a run of every stage, wherever the flag stands, and without it is passed.
///
/// Scenario: five command lines with `--all`: bare, with a base after it, with the flag last, with a comment after it, and the tool run through `cargo run`; and four without it, one of them with the flag in its comment alone and one that gives the flag to `gen`.
///
/// Expected behavior:
/// - each of the first five is refused as a run of every stage;
/// - each of the other four is passed.
#[test]
fn verify_with_all_is_refused_as_a_run_of_every_stage_and_without_it_is_passed() {
    for line in [
        "cargo xtask verify --all",
        "cargo xtask verify --all --base main",
        "cargo xtask verify --fast --base main --all",
        "cargo xtask verify --all  # every stage",
        "cargo run -p xtask -- verify --all",
    ] {
        assert_eq!(refused(line), Some(Refusal::WholeVerify), "{line}");
    }
    for line in [
        "cargo xtask verify",
        "cargo xtask verify --fast",
        "cargo xtask verify  # never with --all",
        "cargo xtask gen --all",
    ] {
        assert_eq!(refused(line), None, "{line}");
    }
}

/// A run of tests that names no crate is refused as a run of every test of the workspace, in each of the four spellings and however the line reaches cargo.
///
/// Scenario: `cargo test`, `cargo t`, `cargo nextest run` and `cargo nextest r`, each bare; then with a filter and no crate; with a toolchain; after a variable; after another command and `&&`; inside quotes after `sh -c`; after a wrapping word with a value; with `-p` given to the test program after `--`; after a prompt and closed by `;`; inside round brackets; and after or before `;`, `&&`, `|` and `||` with no space around them.
///
/// Expected behavior:
/// - each is refused as a run of every test, which names `cargo test` for the first two spellings and `cargo nextest run` for the other two.
#[test]
fn a_run_of_tests_that_names_no_crate_is_refused_as_a_run_of_every_test() {
    for line in [
        "cargo test",
        "cargo t",
        "cargo +stable test",
        "cargo fmt --all && cargo test",
        "sh -c 'cargo test'",
        "timeout 600 cargo test",
        "cargo test -- -p xtask",
        "$ cargo test;",
        "  $ cargo t",
        "(cd crates/formats && cargo test)",
        "cargo fmt;cargo test",
        "cargo build&&cargo t",
        "cargo test|tee log",
    ] {
        assert_eq!(refused(line), Some(every_test("cargo test")), "{line}");
    }
    for line in [
        "cargo nextest run",
        "cargo nextest r",
        "cargo nextest run -E 'test(/guides/)'",
        "GOLDENS=overwrite cargo nextest run",
        "true||cargo nextest run",
    ] {
        assert_eq!(
            refused(line),
            Some(every_test("cargo nextest run")),
            "{line}"
        );
    }
}

/// A run of tests that names a crate is passed, in each way of naming one, and `--workspace` or `--all` asks for every crate whatever is named.
///
/// Scenario: eight runs that name a crate: with `-p` and a name, with `--package` and a name, with `--package=`, with the name joined to `-p`, by its manifest's path, the doc tests of one crate, one crate's tests by a filter, and one crate's tests with every feature; then three runs with `--workspace` or `--all`, one of which names a crate too.
///
/// Expected behavior:
/// - each of the eight is passed;
/// - each of the three is refused as a run of every test.
#[test]
fn a_run_that_names_a_crate_is_passed_and_one_with_workspace_is_not() {
    for line in [
        "cargo nextest run -p xtask",
        "cargo test --package importa-cli",
        "cargo test --package=importa-cli",
        "cargo test -pxtask",
        "cargo test --manifest-path crates/formats/Cargo.toml",
        "cargo test --doc -p importa-formats",
        "GOLDENS=overwrite cargo nextest run -p importa-cli -E 'test(every_answer)'",
        "cargo nextest run -p xtask --all-features",
    ] {
        assert_eq!(refused(line), None, "{line}");
    }
    assert_eq!(
        refused("cargo nextest run --workspace"),
        Some(every_test("cargo nextest run"))
    );
    for line in ["cargo test --all", "cargo test -p xtask --workspace"] {
        assert_eq!(refused(line), Some(every_test("cargo test")), "{line}");
    }
}

/// A line that the guard passes is passed here: one that runs no tests through cargo, and a push or a setting of the hooks that the guard lets through.
///
/// Scenario: thirteen lines: other commands of cargo; `nextest` with another word after it; the Python member's tests; a comment that names the run; a program of another name; a program that only prints the words; a commit whose message holds the words; an empty line; a push that names no branch; a push of a named branch; and the one setting of `core.hooksPath` that the repository makes.
///
/// Expected behavior:
/// - each is passed.
#[test]
fn a_line_that_the_guard_passes_is_passed() {
    for line in [
        "cargo build",
        "cargo clippy --workspace --all-targets",
        "cargo nextest list",
        "cargo xtask doctor",
        "uv run pytest",
        "# cargo test runs everything",
        "mycargo test",
        "echo cargo test",
        "git commit -m 'cargo test passes'",
        "",
        "git push",
        "git push origin HEAD:topic",
        "git config core.hooksPath tools/xtask/hooks",
    ] {
        assert_eq!(refused(line), None, "{line}");
    }
}

/// A line that the guard refuses for another reason than a whole tier is refused here for that reason, and the first refusal of a line is the one given.
///
/// Scenario: a forced push; a push to `main`; a commit that skips the hooks; a commit with the hooks moved away; a status under a configuration that the guard does not read; a push through an alias made on the line; a forced push before a run of every test on one line; and a commit that skips the hooks before a run of every test.
///
/// Expected behavior:
/// - each of the first six is refused for its own reason, with the word that the guard names;
/// - the seventh is refused as a forced push and the eighth as a skipped hook, since the guard reads no further.
#[test]
fn a_line_that_the_guard_refuses_for_another_reason_is_refused_for_that_reason() {
    let forced = Some(Refusal::ForcedPush("--force".to_owned()));
    let skipped = Some(Refusal::SkippedHook("--no-verify".to_owned()));

    assert_eq!(refused("git push --force origin HEAD:topic"), forced);
    assert_eq!(refused("git push origin main"), Some(Refusal::PushToMain));
    assert_eq!(refused("git commit --no-verify -m x"), skipped);
    assert_eq!(
        refused("git -c core.hooksPath=/dev/null commit -m x"),
        Some(Refusal::MovedHooks)
    );
    assert_eq!(
        refused("env GIT_CONFIG_GLOBAL=/etc/other git status"),
        Some(Refusal::OwnConfig("GIT_CONFIG_GLOBAL".to_owned()))
    );
    assert_eq!(
        refused("git -c alias.p=push p -f"),
        Some(Refusal::Aliased("alias.p=push".to_owned()))
    );
    assert_eq!(
        refused("git push --force && cargo test --workspace"),
        forced
    );
    assert_eq!(
        refused("git commit --no-verify -m x; cargo nextest run"),
        skipped
    );
}

/// A command is prescribed on a line of a code block and in a code span under `## Commands`, and only named in a code span of prose elsewhere; a finding gives the guard's own reason.
///
/// Scenario: a hub whose rule forbids `cargo test` and `cargo xtask verify --all` in code spans of its prose; whose `## Commands` holds a fenced block with a run of one crate's tests, a run of every stage and a forced push, and a line of prose with `cargo nextest run --workspace` in a code span; and whose `## Pointers` names `cargo t` in a code span.
///
/// Expected behavior:
/// - three findings: the run of every stage at line 11 and the forced push at line 12, in the fenced block, and the run of every test at line 15, in the code span under `## Commands`;
/// - each says that the guard refuses the command to an agent, then the guard's own reason, and its fix is what the guard says to run instead and the rule on what a guide prescribes;
/// - the rule's two code spans, the run of one crate's tests and the code span under `## Pointers` give none.
#[test]
fn a_command_is_prescribed_in_a_code_block_and_under_commands_and_only_named_in_prose() {
    let hub = "A part.\n\n## Rules\n\n- **Run no whole tier:** never `cargo test`, and never `cargo xtask verify --all`.\n\n## Commands\n\n```sh\ncargo nextest run -p xtask  # this crate's tests\ncargo xtask verify --all  # everything\ngit push --force origin HEAD:topic\n```\n\nOr `cargo nextest run --workspace` by hand.\n\n## Pointers\n\n- `cargo t` is cargo's short form\n";

    assert_eq!(
        printed(hub),
        [
            format!(
                "[GUIDE-007] tools/AGENTS.md:11: The guide prescribes `cargo xtask verify --all # everything`, which the guard refuses to an agent. `cargo xtask verify --all` runs every stage over the whole workspace, which is CI's run. — fix: Run `cargo xtask verify`, which judges what the change affects. {RULE}"
            ),
            format!(
                "[GUIDE-007] tools/AGENTS.md:12: The guide prescribes `git push --force origin HEAD:topic`, which the guard refuses to an agent. `--force` forces the push, which rewrites commits that a review has read. — fix: Add a commit on top and run `git push` without it; to take in `main`, run `git merge origin/main`. {RULE}"
            ),
            format!(
                "[GUIDE-007] tools/AGENTS.md:15: The guide prescribes `cargo nextest run --workspace`, which the guard refuses to an agent. `cargo nextest run` here runs every test of the workspace, which is CI's run. — fix: Run `cargo xtask verify --tests`, which runs every test of each crate the change touches, or name one crate, as in `cargo nextest run -p xtask`. {RULE}"
            ),
        ]
    );
}

/// A code block prescribes its commands in any section, fenced or indented, and a line that ends with a backslash is read with the line after it.
///
/// Scenario: a hub with no `## Commands`. A fenced block under another heading holds `cargo test` after a prompt; then a run of one crate's tests written over two lines, the crate on the second; then a run written over two lines that names no crate. An indented block holds `cargo t`.
///
/// Expected behavior:
/// - three findings: the run after the prompt at line 6, the run that names no crate at line 9, where it starts, and the indented one at line 13;
/// - the run of one crate's tests, whose first line alone names no crate, gives none.
#[test]
fn a_code_block_prescribes_its_commands_in_any_section_and_a_line_may_go_on() {
    let hub = "# Running\n\n## How\n\n```console\n$ cargo test\ncargo nextest run \\\n  -p xtask\ncargo nextest run \\\n  --no-fail-fast\n```\n\n    cargo t\n";

    let lines = printed(hub);

    assert_eq!(
        heads(&lines),
        [
            "[GUIDE-007] tools/AGENTS.md:6: The guide prescribes `$ cargo test`",
            "[GUIDE-007] tools/AGENTS.md:9: The guide prescribes `cargo nextest run --no-fail-fast`",
            "[GUIDE-007] tools/AGENTS.md:13: The guide prescribes `cargo t`",
        ]
    );
}

/// A code block is commands when it states a shell that the guard reads, a name for a shell or its session, or no language, and an example when it states another.
///
/// Scenario: a hub of twenty-six code blocks, each holding the one line `cargo test`. Nineteen are commands: fences that state each of the six shells that the guard reads, `sh`, `bash`, `zsh`, `fish`, `ksh` and `dash`; each of the six names for a shell or its session, `shell`, `console`, `shell-session`, `shellsession`, `sh-session` and `zsh-session`; `Bash` with a capital and `SH` in capitals; `{.sh}` in pandoc's form, `sh` with an attribute in that form after it, and `bash` with an attribute after a comma; a bare fence; and a fence of tildes that states `sh`. Seven state another language: `text`, `markdown`, `toml`, `rust`, `yaml`, `powershell` and `terminal`.
///
/// Expected behavior:
/// - nineteen findings, one for the line of each block of commands, at every fourth line from 4 to 76;
/// - the seven blocks of another language give none, PowerShell's among them, which the guard does not read.
#[test]
fn a_code_block_is_commands_when_its_language_is_a_shell_s_or_none() {
    let fence = |open: &str, close: &str| format!("{open}\ncargo test\n{close}\n\n");
    let mut hub = "A part.\n\n".to_owned();
    for language in [
        "sh",
        "bash",
        "zsh",
        "fish",
        "ksh",
        "dash",
        "shell",
        "console",
        "shell-session",
        "shellsession",
        "sh-session",
        "zsh-session",
        "Bash",
        "SH",
        "{.sh}",
        "sh {.numberLines}",
        "bash,ignore",
        "",
    ] {
        hub.push_str(&fence(&format!("```{language}"), "```"));
    }
    hub.push_str(&fence("~~~sh", "~~~"));
    for language in [
        "text",
        "markdown",
        "toml",
        "rust",
        "yaml",
        "powershell",
        "terminal",
    ] {
        hub.push_str(&fence(&format!("```{language}"), "```"));
    }

    let lines = printed(&hub);

    assert_eq!(
        heads(&lines),
        [
            4, 8, 12, 16, 20, 24, 28, 32, 36, 40, 44, 48, 52, 56, 60, 64, 68, 72, 76
        ]
        .map(|line| format!(
            "[GUIDE-007] tools/AGENTS.md:{line}: The guide prescribes `cargo test`"
        ))
    );
}

/// A code span is a command under the section titled `Commands` and under no other: a title that only opens with the word, or differs in its letters' case, is another section.
///
/// Scenario: a hub with five second-level sections, each of one line of prose that holds `cargo test` in a code span: `## Commands`, `## Commands to run`, `## commands`, `## Running`, and `## Rules` with a third-level heading `### Commands` above the line.
///
/// Expected behavior:
/// - one finding, at line 5, under `## Commands`;
/// - the four other spans give none.
#[test]
fn a_code_span_is_a_command_under_the_section_titled_commands_alone() {
    let hub = "A part.\n\n## Commands\n\nRun `cargo test` here.\n\n## Commands to run\n\nRun `cargo test` here.\n\n## commands\n\nRun `cargo test` here.\n\n## Running\n\nRun `cargo test` here.\n\n## Rules\n\n### Commands\n\nRun `cargo test` here.\n";

    let lines = printed(hub);

    assert_eq!(
        heads(&lines),
        ["[GUIDE-007] tools/AGENTS.md:5: The guide prescribes `cargo test`"]
    );
}
