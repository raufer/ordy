// SPDX-License-Identifier: MIT OR Apache-2.0
//! What no recorded run of `UPSTREAM-001` reaches, on the fake machine
//! alone: what ast-grep is asked and given, a tool that fails, a file that
//! does not read, a copy that is deeper than a copy is, a repository with no
//! base, and `verify --all`.

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use xtask::finding::Exit;
use xtask::system::{Invocation, Output, RunError, System};
use xtask::upstream::reader::RULES;

use super::recorded;
use crate::fake::{Answer, Fake, Run, exits, heads, run, tool_lines};

/// A commit that reads as one: 40 characters of hexadecimal.
const COMMIT: &str = "0123456789abcdef0123456789abcdef01234567";

/// Where the copy of a file of the tree is kept for ast-grep.
fn copy_of(path: &str) -> String {
    format!("/r/target/xtask/upstream/{path}")
}

/// What ast-grep prints for a Python file that holds the test `name` on its
/// second line: the match of the file, and the match of the function.
fn answer(path: &str, name: &str) -> String {
    let file = copy_of(path);
    format!(
        r#"{{"file":"{file}","range":{{"byteOffset":{{"end":40,"start":0}},"start":{{"line":0}}}},"ruleId":"python-file"}}
{{"file":"{file}","metaVariables":{{"single":{{"NAME":{{"text":"{name}"}}}}}},"range":{{"byteOffset":{{"end":40,"start":10}},"start":{{"line":1}}}},"ruleId":"python-def"}}
"#
    )
}

/// A machine outside git whose `upstream/` holds one copy, `grimp`, with a
/// pin and one test file that holds `test_a` under words that tell ast-grep
/// to disregard it, and a ledger with the row of that test; ast-grep is not
/// answered for yet.
fn one_copy() -> Fake {
    let marker = ["ast-grep", "ignore"].join("-");
    Fake::clean()
        .with_file(
            "/r/upstream/ledger.toml",
            "[grimp.\"tests/test_a.py\"]\ntest_a = { state = \"not yet covered\" }\n",
        )
        .with_file(
            "/r/upstream/grimp/PIN.toml",
            &format!(
                "repository = \"https://example.org/grimp\"\ntag = \"v1.0\"\ncommit = \"{COMMIT}\"\n"
            ),
        )
        .with_file(
            "/r/upstream/grimp/tests/test_a.py",
            &format!("# {marker}\ndef test_a():\n    pass\n"),
        )
}

/// The same machine, on which ast-grep answers for the one test file.
fn one_copy_read() -> Fake {
    one_copy().answering(
        "ast-grep scan",
        exits(0, &answer("upstream/grimp/tests/test_a.py", "test_a")),
    )
}

/// The commit that a recorded case was measured from, as the tool names it
/// to git.
fn from(case: &str) -> &str {
    case.split("=== $ git ls-tree -z --name-only ")
        .nth(1)
        .and_then(|rest| rest.split(' ').next())
        .unwrap_or_default()
}

/// A machine that is `fake` but for what it records and refuses: it keeps
/// every text written, and reads no file of `unreadable`.
struct Watching<'f> {
    fake: &'f Fake,
    written: Mutex<Vec<(PathBuf, String)>>,
    unreadable: Vec<PathBuf>,
}

impl<'f> Watching<'f> {
    fn over(fake: &'f Fake) -> Self {
        Self {
            fake,
            written: Mutex::new(Vec::new()),
            unreadable: Vec::new(),
        }
    }

    /// The text written at `path`, if any was.
    fn written_at(&self, path: &str) -> Option<String> {
        let written = self.written.lock().ok()?;
        written
            .iter()
            .find(|(at, _)| at == Path::new(path))
            .map(|(_, text)| text.clone())
    }
}

impl System for Watching<'_> {
    fn run(&self, invocation: &Invocation) -> Result<Output, RunError> {
        self.fake.run(invocation)
    }

    fn read(&self, path: &Path) -> Result<String, String> {
        if self.unreadable.iter().any(|refused| refused == path) {
            return Err("stream did not contain valid UTF-8".to_owned());
        }
        self.fake.read(path)
    }

    fn remove(&self, path: &Path) -> Result<(), String> {
        self.fake.remove(path)
    }

    fn write(&self, path: &Path, text: &str) -> Result<(), String> {
        if let Ok(mut written) = self.written.lock() {
            written.push((path.to_path_buf(), text.to_owned()));
        }
        Ok(())
    }

    fn list(&self, directory: &Path) -> Vec<PathBuf> {
        self.fake.list(directory)
    }

    fn var(&self, name: &str) -> Option<String> {
        self.fake.var(name)
    }

    fn now(&self) -> Instant {
        self.fake.now()
    }
}

/// Runs `line` on `system`, as `fake::run` runs it on a fake machine.
fn run_on(line: &str, system: &dyn System) -> Run {
    let args: Vec<String> = line.split_whitespace().map(str::to_owned).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let exit = xtask::run(&args, system, &mut out, &mut err);
    let lines = |bytes: Vec<u8>| {
        String::from_utf8_lossy(&bytes)
            .lines()
            .map(str::to_owned)
            .collect()
    };
    Run {
        exit,
        out: lines(out),
        err: lines(err),
    }
}

/// ast-grep reads a copy of each text, under the tool's own configuration,
/// and the copies follow `--`.
///
/// Scenario: one copy with one test file, whose test stands under words
/// that tell ast-grep to disregard it; `verify --fast` runs outside git.
///
/// Expected behavior:
/// - the run is clean: the row of the test is accounted for;
/// - ast-grep is started once, with the tool's own configuration, the
///   reader's rules, and after `--` the copy under the target directory,
///   never the file of the tree;
/// - the configuration written names no folder of rules;
/// - the copy written holds the file's text with those words spelt
///   otherwise, and nothing else changed.
#[test]
fn ast_grep_reads_a_copy_under_the_tool_s_own_configuration_after_two_dashes() {
    let fake = one_copy_read();
    let watching = Watching::over(&fake);

    let run = run_on("verify --fast", &watching);

    assert_eq!((run.exit, &run.out), (Exit::Clean, &Vec::new()));
    assert_eq!(
        fake.lines("ast-grep scan"),
        [format!(
            "ast-grep scan --config /r/target/xtask/upstream/sgconfig.yml --inline-rules {RULES} --json=stream -- /r/target/xtask/upstream/upstream/grimp/tests/test_a.py"
        )]
    );
    assert_eq!(
        watching.written_at("/r/target/xtask/upstream/sgconfig.yml"),
        Some("ruleDirs: []\n".to_owned())
    );
    assert_eq!(
        watching.written_at("/r/target/xtask/upstream/upstream/grimp/tests/test_a.py"),
        Some("# ast-grep-ign0re\ndef test_a():\n    pass\n".to_owned())
    );
}

/// A file that ast-grep gives no answer for is ast-grep's failure, never
/// "no tests".
///
/// Scenario: one copy with one test file. ast-grep exits 0 and prints
/// nothing; then it prints the function of the file and no match of the
/// file itself.
///
/// Expected behavior:
/// - each run exits with a failed tool and no finding;
/// - the one line names ast-grep and the file it gave no answer for.
#[test]
fn a_file_that_ast_grep_gives_no_answer_for_is_its_failure() {
    let function_alone = answer("upstream/grimp/tests/test_a.py", "test_a")
        .lines()
        .nth(1)
        .unwrap_or_default()
        .to_owned();
    for printed in [String::new(), function_alone] {
        let fake = one_copy().answering("ast-grep scan", exits(0, &printed));

        let run = run("verify --fast", &fake);

        assert_eq!(run.exit, Exit::ToolFailed, "{printed}");
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(
            tool_lines(&run.err),
            [
                "tool `ast-grep` failed: `ast-grep scan` gave no answer for `upstream/grimp/tests/test_a.py`, so its tests cannot be read. — fix: Run `ast-grep scan` over the file alone to read what stops it; ast-grep passes over a file that is too large for it."
            ]
        );
    }
}

/// ast-grep that is missing, or that fails, is a failed tool.
///
/// Scenario: one copy with one test file. ast-grep is not on `PATH`; then it
/// is, and exits 2 with a line on standard error.
///
/// Expected behavior:
/// - the first run names ast-grep and how to install it at its pin;
/// - the second names its exit and what it printed;
/// - neither prints a finding.
#[test]
fn ast_grep_that_is_missing_or_that_fails_is_a_failed_tool() {
    let fake = one_copy().answering("ast-grep scan", Answer::Missing);

    let missing = run("verify --fast", &fake);

    assert_eq!(missing.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&missing.err),
        [
            "tool `ast-grep` failed: The program `ast-grep` was not found on `PATH`. — fix: Install it with `cargo install --locked ast-grep --version 0.51.3`."
        ]
    );

    let broken = Answer::Exits(
        2,
        String::new(),
        "error: a rule does not parse\n".to_owned(),
    );
    let fake = one_copy().answering("ast-grep scan", broken);

    let failed = run("verify --fast", &fake);

    assert_eq!(failed.exit, Exit::ToolFailed);
    assert_eq!(failed.out, Vec::<String>::new());
    let lines = tool_lines(&failed.err);
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].starts_with(
            "tool `ast-grep` failed: `ast-grep scan` ended with code 2 and reported no finding. It printed: error: a rule does not parse."
        ),
        "{lines:?}"
    );
}

/// A test file of a copy that does not read as text is the tool's failure,
/// never "no tests".
///
/// Scenario: one copy with one test file, which the machine cannot read as
/// UTF-8.
///
/// Expected behavior:
/// - the run exits with a failed tool and no finding;
/// - the one line names the file, and ast-grep is not started.
#[test]
fn a_test_file_that_does_not_read_as_text_is_a_failure_and_never_no_tests() {
    let fake = one_copy_read();
    let mut watching = Watching::over(&fake);
    watching
        .unreadable
        .push(PathBuf::from("/r/upstream/grimp/tests/test_a.py"));

    let run = run_on("verify --fast", &watching);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The upstream test file `upstream/grimp/tests/test_a.py` cannot be read as text, so its tests cannot be read. — fix: Read the file by hand to see what stops it; the tool reads the tests of a file in UTF-8."
        ]
    );
    assert!(!fake.ran("ast-grep scan"));
}

/// A test file with no text holds no test, and is not given to ast-grep.
///
/// Scenario: one copy whose one test file holds a newline alone, and a
/// ledger with no row.
///
/// Expected behavior:
/// - the run is clean;
/// - ast-grep is not started.
#[test]
fn a_test_file_with_no_text_holds_no_test_and_is_not_given_to_ast_grep() {
    let fake = one_copy()
        .with_file("/r/upstream/grimp/tests/test_a.py", "\n")
        .with_file("/r/upstream/ledger.toml", "");

    let run = run("verify --fast", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    assert!(!fake.ran("ast-grep scan"));
}

/// The files of a copy that are no test files are not read for tests.
///
/// Scenario: beside its test file, the copy holds a fixture written in
/// Python, a `conftest.py` and a file of data.
///
/// Expected behavior:
/// - the run is clean, and ast-grep is given the one test file alone.
#[test]
fn the_files_of_a_copy_that_are_no_test_files_are_not_read_for_tests() {
    let fake = one_copy_read()
        .with_file(
            "/r/upstream/grimp/tests/assets/pkg/one.py",
            "def test_x(): pass\n",
        )
        .with_file(
            "/r/upstream/grimp/tests/conftest.py",
            "def test_y(): pass\n",
        )
        .with_file("/r/upstream/grimp/tests/assets/graph.json", "{}\n");

    let run = run("verify --fast", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    let lines = fake.lines("ast-grep scan");
    assert_eq!(lines.len(), 1);
    assert!(
        lines[0].ends_with("-- /r/target/xtask/upstream/upstream/grimp/tests/test_a.py"),
        "{lines:?}"
    );
}

/// A copy is read 64 folders deep, and no deeper.
///
/// Scenario: beside its test file, the copy holds one test file 63 folders
/// below the copy's own, and one 64 folders below it.
///
/// Expected behavior:
/// - ast-grep is given the copy's test file and the one 63 folders down, so
///   that the walk reaches the 64th level of entries;
/// - it is not given the one a level further.
#[test]
fn a_copy_is_read_sixty_four_folders_deep_and_no_deeper() {
    let folders = |count: usize| vec!["d"; count].join("/");
    let (reached, beyond) = (
        format!("upstream/grimp/{}/test_deep.py", folders(63)),
        format!("upstream/grimp/{}/test_deeper.py", folders(64)),
    );
    let answers = format!(
        "{}{}",
        answer("upstream/grimp/tests/test_a.py", "test_a"),
        answer(&reached, "test_deep")
    );
    let fake = one_copy()
        .with_file(&format!("/r/{reached}"), "def test_deep(): pass\n")
        .with_file(&format!("/r/{beyond}"), "def test_deeper(): pass\n")
        .answering("ast-grep scan", exits(0, &answers));

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [format!("[UPSTREAM-001] {reached}:2")],
        "the test 63 folders down is read, and has no row"
    );
    let lines = fake.lines("ast-grep scan");
    assert_eq!(lines.len(), 1);
    assert!(lines[0].contains(&copy_of(&reached)), "{lines:?}");
    assert!(!lines[0].contains("test_deeper.py"), "{lines:?}");
}

/// The copies go to ast-grep a hundred at a time.
///
/// Scenario: a copy with 101 test files, each with one test, and a ledger
/// with a row for each; ast-grep answers for every file whatever it is
/// given.
///
/// Expected behavior:
/// - the run is clean: every file was answered for;
/// - ast-grep is started twice, with 100 copies and then with 1.
#[test]
fn the_copies_go_to_ast_grep_a_hundred_at_a_time() {
    let names: Vec<String> = (0..101)
        .map(|at| format!("tests/test_{at:03}.py"))
        .collect();
    let mut fake = one_copy();
    let (mut answers, mut ledger) = (String::new(), Vec::new());
    for name in &names {
        fake = fake.with_file(
            &format!("/r/upstream/grimp/{name}"),
            "\ndef test_a():\n    pass\n",
        );
        answers.push_str(&answer(&format!("upstream/grimp/{name}"), "test_a"));
        ledger.push(format!(
            "[grimp.\"{name}\"]\ntest_a = {{ state = \"does not apply\", reason = \"Why.\" }}\n"
        ));
    }
    let fake = fake
        .with_file("/r/upstream/grimp/tests/test_a.py", "")
        .with_file("/r/upstream/ledger.toml", &ledger.concat())
        .answering("ast-grep scan", exits(0, &answers));

    let run = run("verify --fast", &fake);

    assert_eq!((run.exit, run.out), (Exit::Clean, Vec::new()));
    let given: Vec<usize> = fake
        .lines("ast-grep scan")
        .iter()
        .map(|line| {
            line.split_once(" -- ")
                .map_or(0, |(_, copies)| copies.split(' ').count())
        })
        .collect();
    assert_eq!(given, [100, 1]);
}

/// Outside a git repository the ledger is held to the copies alone, and the
/// stage's note says so.
///
/// Scenario: the recorded case of two rows gone back to `not yet covered`,
/// and the recorded case of a test with no row, each on a machine that is
/// outside git, where no base is known.
///
/// Expected behavior:
/// - the first run is clean: a row that went back is known only against a
///   base, and the note of the stage says that no base is known;
/// - the second still prints its one finding, which needs no base.
#[test]
fn outside_git_the_ledger_is_held_to_the_copies_alone_and_the_note_says_so() {
    let outside = |case: &str| {
        let fake = recorded(case).fake.answering(
            "git rev-parse --show-toplevel",
            Answer::Exits(128, String::new(), crate::fake::NOT_A_REPOSITORY.to_owned()),
        );
        run("verify --fast", &fake)
    };

    let went_back = outside(include_str!("../cases/upstream/row-went-back.txt"));

    assert_eq!((went_back.exit, &went_back.out), (Exit::Clean, &Vec::new()));
    assert!(
        went_back.err.contains(
            &"note: `upstream` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s). No base is known, so the ledger and the copies were held to each other, and not to what they were."
                .to_owned()
        ),
        "{:?}",
        went_back.err
    );

    let no_row = outside(include_str!("../cases/upstream/test-without-row.txt"));

    assert_eq!(
        heads(&no_row.out),
        ["[UPSTREAM-001] upstream/grimp/tests/test_graph.py:38"]
    );
}

/// Under `--all` the change is still held to its base.
///
/// Scenario: the recorded case of two rows gone back to `not yet covered`,
/// run as `verify --all --fast --base main`: every stage runs over the whole
/// workspace, and the changed set is unknown to those that choose by it.
///
/// Expected behavior:
/// - the run prints the two findings that the recorded run printed;
/// - the note of the stage adds nothing: a base is known.
#[test]
fn under_all_the_change_is_still_held_to_its_base() {
    let recorded = recorded(include_str!("../cases/upstream/row-went-back.txt"));

    let run = run("verify --all --fast --base main", &recorded.fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(run.out, recorded.printed);
    assert!(
        run.err.contains(
            &"note: `upstream` ran in 0.00 s, with 2 finding(s) and 0 failed tool(s).".to_owned()
        ),
        "{:?}",
        run.err
    );
}

/// A base that names no commit, or that holds no ledger, holds no row.
///
/// Scenario: the recorded case of two rows gone back to `not yet covered`.
/// First the commit that the change is measured from names no commit, as in
/// a repository without one; then it does, and holds no ledger.
///
/// Expected behavior:
/// - in the first, git is asked for nothing more, and the run prints the
///   same as with a base that holds no ledger;
/// - in both, the ledger at the base is not shown, and each of the seven
///   rows not yet covered, at lines 5 to 9, 12 and 13, is a row that the
///   change adds without its pin: no row went back, since the base held
///   none.
#[test]
fn a_base_that_names_no_commit_or_holds_no_ledger_holds_no_row() {
    let case = include_str!("../cases/upstream/row-went-back.txt");
    let added =
        [5, 6, 7, 8, 9, 12, 13].map(|line| format!("[UPSTREAM-001] upstream/ledger.toml:{line}"));

    let fake = recorded(case)
        .fake
        .answering(&format!("--quiet {}^{{commit}}", from(case)), exits(1, ""));
    let no_commit = run("verify --fast --base main", &fake);

    assert_eq!(heads(&no_commit.out), added);
    assert!(!fake.ran("git ls-tree") && !fake.ran("git show"));
    assert!(
        no_commit.out[0]
            .contains("adds the row `test_finds_the_shortest_chain` as `not yet covered`")
    );

    let fake = recorded(case).fake.answering("git ls-tree", exits(0, ""));
    let no_ledger = run("verify --fast --base main", &fake);

    assert_eq!(heads(&no_ledger.out), added);
    assert!(fake.ran("git ls-tree") && !fake.ran("git show"));
}

/// A base that git cannot read is git's failure.
///
/// Scenario: the recorded control, where `git ls-tree` then exits 128 with
/// a line on standard error; then `git ls-tree` answers and `git show`
/// fails so.
///
/// Expected behavior:
/// - each run exits with a failed tool and no finding;
/// - the one line names the git command that failed, what it printed, and
///   how to read its error.
#[test]
fn a_base_that_git_cannot_read_is_git_s_failure() {
    let case = include_str!("../cases/upstream/control.txt");
    let broken = || Answer::Exits(128, String::new(), "fatal: not a tree object\n".to_owned());
    for command in ["ls-tree", "show"] {
        let fake = recorded(case)
            .fake
            .answering(&format!("git {command}"), broken());

        let run = run("verify --fast --base main", &fake);

        assert_eq!(run.exit, Exit::ToolFailed, "{command}");
        assert_eq!(run.out, Vec::<String>::new());
        assert_eq!(
            tool_lines(&run.err),
            [format!(
                "tool `git` failed: `git {command}` failed while the ledger at the base was read. It printed: fatal: not a tree object. — fix: Run `git {command}` in the repository to read its error, and correct what stops it."
            )]
        );
    }
}

/// A ledger that is missing is one finding, and nothing is read by it.
///
/// Scenario: one copy with one test file, and no ledger.
///
/// Expected behavior:
/// - one finding at the ledger's first line, which says that it is missing
///   or is not text;
/// - ast-grep is not started.
#[test]
fn a_ledger_that_is_missing_is_one_finding_and_nothing_is_read_by_it() {
    let mut fake = one_copy_read();
    fake.files
        .retain(|(path, _)| path != Path::new("/r/upstream/ledger.toml"));

    let run = run("verify --fast", &fake);

    assert_eq!(
        run.out,
        [
            "[UPSTREAM-001] upstream/ledger.toml:1: The ledger, `upstream/ledger.toml`, is missing or is not UTF-8 text. — fix: Restore `upstream/ledger.toml`, which holds one row for each test function of the copies."
        ]
    );
    assert!(!fake.ran("ast-grep scan"));
}

/// The stage wakes for a file under `upstream/` and for a Rust or a Python
/// file, and sleeps for any other.
///
/// Scenario: in git, the one changed path is in turn the ledger, a Python
/// file outside `upstream/`, and a hub.
///
/// Expected behavior:
/// - the stage runs for the first two;
/// - for the hub it does not, and its note says what it watches.
#[test]
fn the_stage_wakes_for_upstream_and_for_rust_and_python_files() {
    let ran = "note: `upstream` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).";
    for path in ["upstream/ledger.toml", "python/tests/test_reach.py"] {
        let fake = Fake::clean().in_git(&format!("M\0{path}\0"), "");

        let run = run("verify --fast", &fake);

        assert!(run.err.contains(&ran.to_owned()), "{path}: {:?}", run.err);
    }
    let fake = Fake::clean().in_git("M\0tools/AGENTS.md\0", "");

    let run = run("verify --fast", &fake);

    assert!(
        run.err.contains(
            &"note: `upstream` did not run. The change touches nothing under `upstream/` and no Rust or Python file."
                .to_owned()
        ),
        "{:?}",
        run.err
    );
}
