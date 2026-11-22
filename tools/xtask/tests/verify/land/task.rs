// SPDX-License-Identifier: MIT OR Apache-2.0
//! The eighth, ninth and tenth reasons, on the recorded answers of pull
//! request 83 made by hand into one that may land: what becomes the
//! squashed commit's message, its title, the text of `## Task`, and the
//! trailers that git's own parser reads back from the message that `land`
//! composes.

use xtask::finding::Exit;

use super::{MESSAGE, answering, assert_edited, assert_may_land};
use crate::fake::{Run, exits, run};

/// Runs `land --check 83` over `case`.
fn checked(case: &str) -> Run {
    run("land --check 83", &answering(case))
}

/// A title that is no conventional one is a finding of the eighth reason.
///
/// Scenario: the title of the pull request that may land is made to open
/// `fix: ` with no scope.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly one finding, which quotes the title and
///   gives the command that retitles the pull request.
#[test]
fn a_title_that_is_no_conventional_one_is_a_finding() {
    let run = checked(&assert_edited(
        &assert_may_land(),
        "\"title\":\"fix(xtask): ",
        "\"title\":\"fix: ",
    ));

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: The title `fix: a stop that leaves nothing behind, a call judged by its command, one lock for the program's build, and a guard that reads behind a subcommand of cargo` is not a conventional one, `type(scope): summary`. — fix: Retitle it with `gh pr edit 83 --title '<type>(<scope>): <summary>'`: the title becomes the squashed commit's subject."
        ]
    );
}

/// A description with no section `## Task`, or one that holds a comment
/// alone, is a finding of the ninth reason.
///
/// Scenario: the heading `## Task` of the pull request that may land is
/// made `## Tasks`; then, as it was, the text under it is made the
/// template's comment alone.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - each exits with findings, with exactly one finding;
/// - the first says that the description holds no section `## Task`;
/// - the second says that the section holds no text;
/// - both say that its text is the squashed commit's body, and tell the
///   caller what to write there.
#[test]
fn a_description_with_no_task_or_an_empty_one_is_a_finding() {
    let unsectioned = checked(&assert_edited(
        &assert_may_land(),
        "## Task\\n",
        "## Tasks\\n",
    ));
    let empty = checked(&assert_edited(
        &assert_may_land(),
        MESSAGE[2],
        "<!-- What this change does and why. -->",
    ));

    let fix = "— fix: Write under `## Task` what holds on `main` once the change lands, and why, in the present tense, then run `cargo xtask land --check 83` again.";
    assert_eq!(unsectioned.exit, Exit::Findings);
    assert_eq!(
        unsectioned.out,
        [format!(
            "[land] pull/83:1: The description holds no section `## Task`, and its text is the squashed commit's body. {fix}"
        )]
    );
    assert_eq!(empty.exit, Exit::Findings);
    assert_eq!(
        empty.out,
        [format!(
            "[land] pull/83:1: The section `## Task` of the description holds no text, and its text is the squashed commit's body. {fix}"
        )]
    );
}

/// A line of `## Task` that git reads as a trailer no commit carries is a
/// finding of the tenth reason, which names the line.
///
/// Scenario: the pull request that may land is made to keep no trailer,
/// each of its commits said to have two parents, and its `## Task` to end
/// with the paragraph `Fixes: the stop`; git's parser reads that line back
/// from the composed message.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that names the line of
///   `## Task` that git reads as a trailer.
#[test]
fn a_line_of_the_task_that_git_reads_as_a_trailer_is_a_finding_that_names_it() {
    let case = assert_edited(
        &assert_may_land(),
        MESSAGE[2],
        "It mends the stop.\\n\\nFixes: the stop",
    )
    .replace("\"parents\":1,", "\"parents\":2,");
    let fake = answering(&case).answering("land/83/message.txt", exits(0, "Fixes: the stop\n"));

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: Git reads `Fixes: the stop` from the squashed commit's message as a trailer that no commit of the branch carries: it is the line `Fixes: the stop` of `## Task`. — fix: Reword that line so that it is no `Key: value` line, or end `## Task` with a sentence after it, then run `cargo xtask land --check 83` again."
        ]
    );
}

/// Trailers read back that differ from those `land` wrote, with no line of
/// `## Task` to name, are a finding of the tenth reason.
///
/// Scenario: git's parser reads back no trailer from the composed message
/// of the pull request that may land, where `land` wrote its two.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that git reads none,
///   where `land` wrote the `Test-Change` and the co-author.
#[test]
fn trailers_read_back_that_differ_from_those_written_are_a_finding() {
    let fake = answering(&assert_may_land()).answering("land/83/message.txt", exits(0, ""));

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[land] pull/83:1: The trailers that git reads from the squashed commit's message are none, and those that `land` wrote are `{}` and `{}`. — fix: Read the message that `cargo xtask land --check 83` composes with `git interpret-trailers --parse`, and mend `## Task` so that the trailers are the ones that `land` wrote.",
            MESSAGE[4], MESSAGE[5]
        )]
    );
}

/// A line of `## Task` that git rewrites as it reads it as a trailer is
/// still named, as the Task writes it.
///
/// Scenario: the pull request that may land keeps no trailer, each of its
/// commits said to have two parents, and its `## Task` ends with the
/// paragraph `Test-Change:a::b reason`, with no space after the colon; git's
/// parser reads it back as `Test-Change: a::b reason`.
///
/// Expected behavior:
/// - each text that the scenario changes stands once in the recorded answers;
/// - it exits with findings;
/// - standard output holds exactly the one finding that names what git read
///   and the line as `## Task` writes it.
#[test]
fn a_line_of_the_task_that_git_rewrites_as_a_trailer_is_named_as_the_task_writes_it() {
    let case = assert_edited(
        &assert_may_land(),
        MESSAGE[2],
        "It mends the stop.\\n\\nTest-Change:a::b reason",
    )
    .replace("\"parents\":1,", "\"parents\":2,");
    let fake = answering(&case).answering(
        "land/83/message.txt",
        exits(0, "Test-Change: a::b reason\n"),
    );

    let run = run("land --check 83", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[land] pull/83:1: Git reads `Test-Change: a::b reason` from the squashed commit's message as a trailer that no commit of the branch carries: it is the line `Test-Change:a::b reason` of `## Task`. — fix: Reword that line so that it is no `Key: value` line, or end `## Task` with a sentence after it, then run `cargo xtask land --check 83` again."
        ]
    );
}
