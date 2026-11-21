// SPDX-License-Identifier: MIT OR Apache-2.0
//! A guide's claims are resolved against what git holds, on the fake tree:
//! a file that git ignores answers no link, no path and no name of a guide,
//! and inside a repository a git that does not list what it ignores is a
//! failed tool.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, exits, heads, run, tool_lines};

/// The tool's hub, with a rule that links a page and names a file, and a
/// `## Language` that reads a code name from another part.
const HUB: &str = "The tool.\n\n## Rules\n\n- **A rule,** which [the notes](../.venv/lib/pkg/notes.md) and `tools/.venv/lib/pkg/mod.py` hold.\n\n## Language\n\nOwns: no word.\n\nReads from the package: `VenvOnlyName`.\n";

/// What git is asked for the paths that it ignores.
const LISTING: &str =
    "git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory";

/// The fake tree in git, where the one changed path is the tool's hub,
/// which is [`HUB`], and a virtual environment under `tools/.venv` holds the
/// page and the file that the hub names, the file defining the code name.
fn machine() -> Fake {
    Fake::clean()
        .with_file("/r/tools/xtask/AGENTS.md", HUB)
        .with_file("/r/tools/.venv/lib/pkg/notes.md", "Notes.\n")
        .with_file("/r/tools/.venv/lib/pkg/mod.py", "VenvOnlyName = 1\n")
        .in_git("M\0tools/xtask/AGENTS.md\0", "")
}

/// A link, a path and a code name that only a file that git ignores answers are findings, and the same three resolve where git ignores nothing.
///
/// Scenario: the tool's hub links a page, names a file in a code span, and reads a code name under `## Language`; all three are answered only by files of a virtual environment under `tools/.venv`. `verify --fast` runs in a repository where git names that folder among the paths it ignores, then in one where it names none.
///
/// Expected behavior:
/// - where git ignores the folder, three findings: the link and the path at the rule's line, which lead to nothing, and the code name at its line, which no source holds;
/// - where git ignores nothing, the run prints nothing.
#[test]
fn a_claim_that_only_an_ignored_file_answers_is_a_finding() {
    let ignoring = machine().answering(LISTING, exits(0, "tools/.venv/\0"));

    let ignored = run("verify --fast", &ignoring);
    let held = run("verify --fast", &machine());

    assert_eq!(
        heads(&ignored.out),
        [
            "[GUIDE-001] tools/xtask/AGENTS.md:5",
            "[GUIDE-001] tools/xtask/AGENTS.md:5",
            "[WORD-002] tools/xtask/AGENTS.md:11",
        ]
    );
    assert_eq!(held.out, Vec::<String>::new());
}

/// Inside a repository, a git that does not list what it ignores is a failed tool, and no guide is judged on a tree in which nothing is ignored.
///
/// Scenario: the same machine, where the listing of the ignored paths ends with code 128 and `fatal: index file corrupt`.
///
/// Expected behavior:
/// - the run prints no finding and exits 2;
/// - one line of a failed tool names `git`, the whole command, its last words, and the command to run alone.
#[test]
fn inside_a_repository_a_git_that_does_not_list_what_it_ignores_is_a_failed_tool() {
    let corrupt = Answer::Exits(128, String::new(), "fatal: index file corrupt\n".to_owned());
    let fake = machine().answering(LISTING, corrupt);

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `git` failed: `git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory` failed while the paths that git ignores were read. It printed: fatal: index file corrupt. — fix: Run `git -c core.ignoreCase=false ls-files -z --others --ignored --exclude-standard --directory` in the repository to read its error, and correct what stops it."
        ]
    );
}
