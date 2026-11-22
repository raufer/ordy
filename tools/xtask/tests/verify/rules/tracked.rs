// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `tracked`, which judges the tracked files of the whole tree: a
//! tracked file that git ignores (`TREE-001`) and a tracked path with a part
//! that opens with `-` (`TREE-002`), on a recorded branch of a scratch
//! repository and on its control; what git is asked, when the stage runs,
//! what it judges where git names no repository, and a git that fails.

use xtask::changed::Change;
use xtask::context::Context;
use xtask::finding::Exit;
use xtask::rules::tracked::Tracked;
use xtask::stage::Stage;

use crate::fake::{Answer, Fake, exits, heads, run, tool_lines};
use crate::known::replayed;

/// What git is asked for the tracked files that a rule of the tree names.
const IGNORED: &str = "git -c core.ignoreCase=false ls-files -z --cached --ignored --exclude-per-directory=.gitignore";

/// What git is asked for every tracked path.
const TRACKED: &str = "git ls-files -z --cached";

/// The finding of the tracked file `p/__pycache__/a.py`, which a rule names.
const IGNORED_FINDING: &str = "[TREE-001] p/__pycache__/a.py:1: The file is tracked, and a rule of a `.gitignore` names it, so a tool that follows git's ignore rules does not read it. — fix: Remove the file from the index with `git rm --cached`, or narrow the rule so that it does not name the file; `git check-ignore -v --no-index` shows the rule.";

/// The finding of the tracked path `-x`.
const OPTION_FINDING: &str = "[TREE-002] -x:1: The part `-x` of the tracked path opens with `-`, so a program that is handed that name takes it for an option. — fix: Rename `-x` so that it opens with another character.";

/// The recorded branch that holds the two faults, as each was found.
const FAULTY: &str = include_str!("../cases/rules/tracked-faulty.txt");
/// The recorded control, which holds neither.
const CONTROL: &str = include_str!("../cases/rules/tracked-control.txt");

/// The note of `tracked` once it ran and found nothing, before what it adds.
const RAN: &str = "note: `tracked` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).";

/// The machine in git, with `change` as its change against `main`, where
/// git lists `p/__pycache__/a.py` as the one tracked file that a rule names,
/// and that file, `-x` and `README.md` as the tracked paths.
fn faulty(change: &str) -> Fake {
    Fake::clean()
        .in_git(change, "")
        .answering(TRACKED, exits(0, "-x\0README.md\0p/__pycache__/a.py\0"))
        .answering(IGNORED, exits(0, "p/__pycache__/a.py\0"))
}

/// The note of the stage `tracked`, from the notes of a run.
fn note(notes: &[String]) -> &str {
    notes
        .iter()
        .find(|note| note.starts_with("note: `tracked` "))
        .map_or("", String::as_str)
}

/// The paths that git answered `command` with in a recorded case, or `None`
/// when the case holds no answer to it.
fn answered<'c>(case: &'c str, command: &str) -> Option<Vec<&'c str>> {
    let (_, rest) = case.split_once(&format!("=== $ {command}\nexit 0\n"))?;
    let (listed, _) = rest.split_once('\n')?;
    Some(
        listed
            .split("\\0")
            .filter(|path| !path.is_empty())
            .collect(),
    )
}

/// Each lint of the tracked files finds its planted fault in the recorded
/// run.
///
/// Scenario: a branch of a scratch clone of the repository adds a Python
/// file under a folder that the root `.gitignore` names, added by force,
/// and a file named `-t200001010000` at the root. `verify --fast` is
/// replayed with what git answered the real run.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: with findings;
/// - the two findings are `TREE-002` at line 1 of `-t200001010000`, and
///   `TREE-001` at line 1 of the Python file;
/// - git's recorded answers are what the findings say: the Python file is
///   the one ignored file that git listed, and both files are among the
///   tracked paths that it listed.
#[test]
fn each_lint_of_the_tracked_files_finds_its_planted_fault_in_the_recorded_run() {
    let planted = "python/src/importa/__pycache__/planted.py";

    let (run, printed, exited) = replayed(FAULTY);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(
        heads(&run.out),
        [
            "[TREE-002] -t200001010000:1".to_owned(),
            format!("[TREE-001] {planted}:1"),
        ]
    );
    assert_eq!(answered(FAULTY, IGNORED), Some(vec![planted]));
    let tracked = answered(FAULTY, TRACKED).expect("the case holds the listing");
    assert!(tracked.contains(&"-t200001010000") && tracked.contains(&planted));
}

/// The recorded control gives nothing.
///
/// Scenario: the control branch adds six tracked files under `x/`: three
/// whose names hold a `-` at no part's front; one under `__PyCache__/`,
/// which the rule `__pycache__/` names only where a clone ignores case; and
/// two that only the machine's own rules named, the clone's
/// `.git/info/exclude` and the ignore file of a person's configuration. An
/// ignored file beside them is not tracked. `verify --fast` is replayed
/// with what git answered the real run.
///
/// Expected behavior:
/// - the run prints and exits as the real run did: clean;
/// - no finding;
/// - git listed no ignored file;
/// - the six files are among the tracked paths that git listed, and the
///   ignored file that is not tracked is not.
#[test]
fn the_recorded_control_of_the_tracked_files_gives_nothing() {
    let (run, printed, exited) = replayed(CONTROL);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(run.exit.code(), exited);
    assert_eq!(heads(&run.out), Vec::<String>::new());
    assert_eq!(answered(CONTROL, IGNORED), Some(Vec::new()));
    let tracked = answered(CONTROL, TRACKED).expect("the case holds the listing");
    for path in [
        "x/a-b.md",
        "x/y-/z",
        "x/y/z-",
        "x/__PyCache__/note.md",
        "x/named-by-the-machine.md",
        "x/also-named-by-the-machine.md",
    ] {
        assert!(tracked.contains(&path), "{path}");
    }
    assert!(!tracked.contains(&"x/__pycache__/cached.pyc"));
}

/// The tracked files are judged whatever the change holds.
///
/// Scenario: git lists one tracked file that a rule names and one tracked
/// path that opens with `-`, and the change holds neither. `verify --fast`
/// runs three times: the one changed path is a document outside every crate,
/// then a file of the tool, then the document again under `--all`.
///
/// Expected behavior:
/// - each run prints the two findings, `TREE-002` and `TREE-001`, exactly as
///   the two lines below, and exits with findings;
/// - each time the note of `tracked` says that it ran, counts the two, and
///   adds nothing.
#[test]
fn the_tracked_files_are_judged_whatever_the_change_holds() {
    for (line, change) in [
        ("verify --fast", "M\0README.md\0"),
        ("verify --fast", "M\0tools/xtask/src/lib.rs\0"),
        ("verify --fast --all", "M\0README.md\0"),
    ] {
        let fake = faulty(change);

        let run = run(line, &fake);

        assert_eq!(
            run.out,
            [OPTION_FINDING, IGNORED_FINDING],
            "{line} {change}"
        );
        assert_eq!(run.exit, Exit::Findings, "{line} {change}");
        assert_eq!(
            note(&run.err),
            "note: `tracked` ran in 0.00 s, with 2 finding(s) and 0 failed tool(s).",
            "{line} {change}"
        );
    }
}

/// The stage is a lint, and does not run when nothing changed.
///
/// Scenario: in git, where git's listings would give the two faults, the
/// members are two runs: `verify --fast` with no path changed against
/// `main`, and `verify --tests` with one document changed.
///
/// Expected behavior:
/// - each run prints nothing and exits clean;
/// - with nothing changed, the note of `tracked` is that it did not run,
///   since nothing changed against `main`;
/// - under `--tests`, that it did not run, since the tests alone run;
/// - git is asked for no listing of the index.
#[test]
fn the_stage_is_a_lint_and_does_not_run_when_nothing_changed() {
    for (line, change, said) in [
        (
            "verify --fast",
            "",
            "note: `tracked` did not run. Nothing changed against `main`.",
        ),
        (
            "verify --tests",
            "M\0README.md\0",
            "note: `tracked` did not run. `--tests` runs the tests alone.",
        ),
    ] {
        let fake = faulty(change);

        let run = run(line, &fake);

        assert_eq!(run.out, Vec::<String>::new(), "{line}");
        assert_eq!(run.exit, Exit::Clean, "{line}");
        assert_eq!(note(&run.err), said, "{line}");
        assert_eq!(fake.lines("--cached"), Vec::<String>::new(), "{line}");
    }
}

/// The stage's note stands after that of `sizes`, and before the tests'.
///
/// Scenario: `verify --fast` runs on the clean machine, and the notes of the
/// stages are read in the order they are shown.
///
/// Expected behavior:
/// - the note of `sizes` comes before the note of `tracked`, which comes
///   before the note of `nextest`.
#[test]
fn the_stage_s_note_stands_after_that_of_sizes_and_before_the_tests() {
    let run = run("verify --fast", &Fake::clean());

    let at = |stage: &str| {
        let opening = format!("note: `{stage}` ");
        run.err.iter().position(|note| note.starts_with(&opening))
    };
    let (sizes, tracked, nextest) = (at("sizes"), at("tracked"), at("nextest"));
    assert!(sizes.is_some() && sizes < tracked && tracked < nextest);
}

/// A tree with no fault gives no finding, in git.
///
/// Scenario: in git, with one document changed, git lists no tracked file
/// that a rule names, and four tracked paths that hold a `-` at no part's
/// front: `a-b.rs`, `x/y-/z`, `x/y/z-` and `README.md`.
///
/// Expected behavior:
/// - the run prints nothing and exits clean;
/// - the note of `tracked` says that it ran, counts no finding, and adds
///   nothing.
#[test]
fn a_tree_with_no_fault_gives_no_finding_in_git() {
    let fake = Fake::clean()
        .in_git("M\0README.md\0", "")
        .answering(TRACKED, exits(0, "README.md\0a-b.rs\0x/y-/z\0x/y/z-\0"))
        .answering(IGNORED, exits(0, ""));

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(note(&run.err), RAN);
}

/// An untracked file is no tracked path: its name is not judged.
///
/// Scenario: in git, one document is changed and one file, `-x`, is
/// untracked; the machine tracks no path, as the fake machine in git does
/// until a test gives it some. `verify --fast` runs.
///
/// Expected behavior:
/// - the run prints nothing and exits clean;
/// - the note of `tracked` says that it ran, and counts no finding.
#[test]
fn an_untracked_file_is_no_tracked_path_and_its_name_is_not_judged() {
    let fake = Fake::clean().in_git("M\0README.md\0", "-x\0");

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(note(&run.err), RAN);
}

/// Git is asked for the tree's own rules alone, as they are spelled, and for
/// every tracked path, each once and at the root.
///
/// Scenario: in git, with one document changed, `NOTES.md`, which no stage
/// that reads the tree's guides reads, `verify --fast` runs, and the command
/// lines that the machine was given are read.
///
/// Expected behavior:
/// - the run exits clean;
/// - one command asks for the ignored files: `ls-files` of the index with
///   `--ignored`, the rules of each folder's `.gitignore` and of no other
///   source, and `core.ignoreCase` set to `false`;
/// - the commands that list the index are that one and `git ls-files -z
///   --cached`, in that order, and no other;
/// - both run at the root, `/r`.
#[test]
fn git_is_asked_for_the_tree_s_own_rules_alone_and_for_every_tracked_path() {
    let fake = Fake::clean().in_git("M\0NOTES.md\0", "");

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        fake.lines("--ignored"),
        [
            "git -c core.ignoreCase=false ls-files -z --cached --ignored --exclude-per-directory=.gitignore"
        ]
    );
    assert_eq!(
        fake.lines("--cached"),
        [
            "git -c core.ignoreCase=false ls-files -z --cached --ignored --exclude-per-directory=.gitignore",
            "git ls-files -z --cached"
        ]
    );
    let root = std::path::PathBuf::from("/r");
    assert_eq!(fake.folders("--cached"), [root.clone(), root]);
}

/// Where git names no repository, the stage runs, judges nothing, and its
/// note says why.
///
/// Scenario: the members are two machines on which each listing, if it were
/// asked, would give a finding: the clean machine, where git answers that
/// `/r` is in no repository, and a machine with no `git` on `PATH`.
/// `verify --fast` runs on each.
///
/// Expected behavior:
/// - each run prints nothing and exits clean;
/// - the note of `tracked` is exactly the line below: it ran, and judged
///   nothing, with the command that names no repository at `/r`;
/// - git is asked for no listing.
#[test]
fn where_git_names_no_repository_the_stage_judges_nothing_and_its_note_says_why() {
    for (member, answer) in [
        ("in no repository", None),
        ("no git", Some(Answer::Missing)),
    ] {
        let mut fake = Fake::clean().answering("ls-files", exits(0, "-x\0"));
        if let Some(answer) = answer {
            fake = fake.answering("git rev-parse --show-toplevel", answer);
        }

        let run = run("verify --fast", &fake);

        assert_eq!(run.out, Vec::<String>::new(), "{member}");
        assert_eq!(run.exit, Exit::Clean, "{member}");
        assert_eq!(
            note(&run.err),
            format!(
                "{RAN} It judged nothing: `git rev-parse --show-toplevel` names no repository at `/r`."
            ),
            "{member}"
        );
        assert!(!fake.ran("ls-files"), "{member}");
    }
}

/// Inside a repository, a git that fails is a failed tool, and never a tree
/// with nothing to find.
///
/// Scenario: in git, with one document changed, the members are three
/// faults of git: the listing of the ignored files ends with code 128 and
/// `fatal: index file corrupt`; the listing of every tracked path ends so;
/// and `git` cannot be started for either listing.
///
/// Expected behavior:
/// - each run prints no finding and exits 2;
/// - the first names `git`, its code, its last words, and the whole command
///   to run alone;
/// - the second names `git ls-files` the same way;
/// - the third says once that `git` was not found, with how to install it.
#[test]
fn inside_a_repository_a_git_that_fails_is_a_failed_tool() {
    let corrupt = || Answer::Exits(128, String::new(), "fatal: index file corrupt\n".to_owned());
    for (key, answer, failed) in [
        (
            IGNORED,
            corrupt(),
            "tool `git` failed: `git` ended with code 128 and reported no finding. It printed: fatal: index file corrupt. — fix: Run `git -c core.ignoreCase=false ls-files -z --cached --ignored --exclude-per-directory=.gitignore` alone to read the whole of its output, and correct what stops it.",
        ),
        (
            TRACKED,
            corrupt(),
            "tool `git` failed: `git ls-files` ended with code 128 and reported no finding. It printed: fatal: index file corrupt. — fix: Run `git ls-files -z --cached` alone to read the whole of its output, and correct what stops it.",
        ),
        (
            "--cached",
            Answer::Missing,
            "tool `git` failed: The program `git` was not found on `PATH`. — fix: Install git, and put `git` on `PATH`.",
        ),
    ] {
        let fake = Fake::clean()
            .in_git("M\0README.md\0", "")
            .answering(key, answer);

        let run = run("verify --fast", &fake);

        assert_eq!(run.out, Vec::<String>::new(), "{key}");
        assert_eq!(run.exit, Exit::ToolFailed, "{key}");
        assert_eq!(tool_lines(&run.err), [failed], "{key}");
    }
}

/// A listing that fails does not hide what the other listing finds.
///
/// Scenario: in git, with one document changed, the listing of the ignored
/// files ends with code 128, and the listing of every tracked path gives
/// `-x`.
///
/// Expected behavior:
/// - the finding of `-x` is printed, and the run exits with findings;
/// - the failed listing is one line of a failed tool, beside it.
#[test]
fn a_listing_that_fails_does_not_hide_what_the_other_finds() {
    let fake = Fake::clean()
        .in_git("M\0README.md\0", "")
        .answering(TRACKED, exits(0, "-x\0"))
        .answering(
            IGNORED,
            Answer::Exits(128, String::new(), "fatal: index file corrupt\n".to_owned()),
        );

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, [OPTION_FINDING]);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(tool_lines(&run.err).len(), 1);
}

/// A table of `known.toml` for either lint admits nothing.
///
/// Scenario: in git, `known.toml` is the one changed path, and holds a table
/// for `TREE-001` on line 1 and one for `TREE-002` on line 3, each with a
/// row for the finding that git's listings give.
///
/// Expected behavior:
/// - both findings are still printed;
/// - each table is a `[known]` finding at its own line, 1 and 3.
#[test]
fn a_table_of_the_known_findings_for_either_lint_admits_nothing() {
    let fake = faulty("M\0known.toml\0").with_file(
        "/r/known.toml",
        "[TREE-001]\n\"p/__pycache__/a.py: import os\" = \"kept\"\n[TREE-002]\n\"-x: x\" = \"kept\"\n",
    );

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [
            "[TREE-002] -x:1",
            "[known] known.toml:1",
            "[known] known.toml:3",
            "[TREE-001] p/__pycache__/a.py:1",
        ]
    );
}

/// The stage asks git itself whether the root lies in a repository, and
/// does not read it from the changed set.
///
/// Scenario: in git, where git's listings give the two faults, the stage
/// alone is run with a context whose changed set is unknown and which holds
/// no change against a base, as a wrapper that widens a stage's change would
/// hand it.
///
/// Expected behavior:
/// - the stage finds `TREE-001` and `TREE-002`, and no tool fails;
/// - its note adds nothing: it does not say that it judged nothing.
#[test]
fn the_stage_asks_git_itself_and_not_the_changed_set_whether_a_repository_is_there() {
    let fake = faulty("M\0README.md\0");
    let mut context = Context::load(&fake).expect("the fake answers cargo metadata");
    context.change = Change::Unknown("The change is hidden from the stage.".to_owned());
    let stage = Tracked::default();

    let outcome = stage.run(&context, &fake);

    let found: Vec<(&str, &str)> = outcome
        .findings
        .iter()
        .map(|finding| (finding.lint.as_str(), finding.path.as_str()))
        .collect();
    assert_eq!(
        found,
        [("TREE-001", "p/__pycache__/a.py"), ("TREE-002", "-x")]
    );
    assert_eq!(outcome.failures, []);
    assert_eq!(stage.detail(&context), None);
}
