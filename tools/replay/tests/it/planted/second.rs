// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each fault of a second layer, and of what the shells hand over, planted in the planted case, is a failure at its line.

use std::path::Path;

use model::Model;

use super::given::{PLANTED, pages, planted};
use crate::case::checked;
use crate::second::{Line, SHELLS, handed};

/// Returns each failure of the line `typed`, stating `words`, under `shells`.
fn run(typed: &str, words: &[&str], shells: &[(&str, &[&str])]) -> Vec<String> {
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/planted");
    // A folder that cannot be made is a failure of each run below.
    let _ = std::fs::create_dir_all(&empty);
    let line = Line {
        typed: typed.to_owned(),
        words: words.iter().map(|&word| word.to_owned()).collect(),
        at: 34,
    };
    handed(
        "planted.md",
        &line,
        shells,
        Path::new(env!("CARGO_BIN_EXE_words")),
        &empty,
    )
}

/// The planted case's line hands the words it states under bash and under zsh.
///
/// Scenario: the planted case's one line, `importa why a.py --to c.py`, is read from its second layer and run under the two shells of `SHELLS`.
///
/// Expected behavior:
/// - the layer gives the one line, at line 34, with its four words;
/// - neither shell gives a failure.
#[test]
fn the_planted_line_hands_its_words_under_both_shells() {
    let (_, lines) = checked("planted.md", PLANTED, &Model, &pages()).unwrap();

    assert_eq!(
        lines,
        [Line {
            typed: "importa why a.py --to c.py".to_owned(),
            words: ["why", "a.py", "--to", "c.py"].map(str::to_owned).to_vec(),
            at: 34,
        }]
    );
    assert_eq!(
        run(&lines[0].typed, &["why", "a.py", "--to", "c.py"], &SHELLS),
        Vec::<String>::new()
    );
}

/// A selector typed with no quotes fails under both shells, and quoted hands one word.
///
/// Scenario: `importa query dependents(a.py)` is run unquoted, and then with the selector in single quotes, each stating the words `query` and `dependents(a.py)`.
///
/// Expected behavior:
/// - unquoted, each shell fails at line 34, bash for its syntax and zsh for its own reading of the parentheses;
/// - quoted, neither shell gives a failure.
#[test]
fn a_selector_typed_with_no_quotes_fails_under_both_shells() {
    let words = ["query", "dependents(a.py)"];

    let unquoted = run("importa query dependents(a.py)", &words, &SHELLS);
    let quoted = run("importa query 'dependents(a.py)'", &words, &SHELLS);

    assert_eq!(unquoted.len(), 2, "{unquoted:?}");
    assert!(
        unquoted[0].starts_with("planted.md:34: under `bash` the line fails, exit status: 2: "),
        "{unquoted:?}"
    );
    assert!(
        unquoted[1].starts_with("planted.md:34: under `zsh` the line fails, exit status: 1: "),
        "{unquoted:?}"
    );
    assert_eq!(quoted, Vec::<String>::new());
}

/// A pattern typed with no quotes hands bash's word and fails under zsh.
///
/// Scenario: `importa check src/*.py`, which matches no file of the empty folder, is run stating the words `check` and `src/*.py`.
///
/// Expected behavior:
/// - bash hands the pattern as it is, and gives no failure;
/// - zsh fails at line 34, since a pattern that matches nothing is an error of its own.
#[test]
fn a_pattern_typed_with_no_quotes_fails_under_zsh() {
    let found = run("importa check src/*.py", &["check", "src/*.py"], &SHELLS);

    assert_eq!(found.len(), 1, "{found:?}");
    assert!(
        found[0].starts_with("planted.md:34: under `zsh` the line fails, exit status: 1: "),
        "{found:?}"
    );
}

/// Words that the case states otherwise than a shell hands them are a failure under each shell.
///
/// Scenario: `importa why a.py --to c.py` is run stating the three words `why`, `a.py --to` and `c.py`.
///
/// Expected behavior:
/// - each shell fails at line 34, giving the four words it handed and the three that the case states.
#[test]
fn words_stated_otherwise_than_handed_are_a_failure_under_each_shell() {
    let found = run(
        "importa why a.py --to c.py",
        &["why", "a.py --to", "c.py"],
        &SHELLS,
    );

    assert_eq!(
        found,
        [
            r#"planted.md:34: under `bash` the line hands ["why","a.py","--to","c.py"] where the case states ["why","a.py --to","c.py"]."#,
            r#"planted.md:34: under `zsh` the line hands ["why","a.py","--to","c.py"] where the case states ["why","a.py --to","c.py"]."#,
        ]
    );
}

/// A shell that is not on the machine is a failure that names it, never a pass.
///
/// Scenario: the planted line is run under bash and under a shell named `no-such-shell`, which no folder of the path holds.
///
/// Expected behavior:
/// - one failure, at line 34, that names the shell missing; bash gives none.
#[test]
fn a_shell_that_is_not_on_the_machine_is_a_failure() {
    let shells: [(&str, &[&str]); 2] = [SHELLS[0], ("no-such-shell", &["-c"])];

    let found = run(
        "importa why a.py --to c.py",
        &["why", "a.py", "--to", "c.py"],
        &shells,
    );

    assert_eq!(
        found,
        [
            "planted.md:34: `no-such-shell` is not on this machine, and each line of a case is run under bash and under zsh."
        ]
    );
}

/// A second layer that waits for nothing, gives a line that does not open with `importa`, or gives no line, is a failure at its line.
///
/// Scenario: the planted case's `waits_for` is made empty; its line is made `rm a.py`; and its one command is taken out.
///
/// Expected behavior:
/// - the layer that waits for nothing fails at its first line, 30;
/// - the line that opens otherwise fails at its line, 34;
/// - the layer with no line fails at its first line, 30.
#[test]
fn a_second_layer_that_waits_for_nothing_or_opens_otherwise_or_gives_no_line_is_a_failure() {
    let nothing = planted(r#"waits_for = ["graph.md 2.6"]"#, "waits_for = []");
    let other = planted("line = 'importa why a.py --to c.py'", "line = 'rm a.py'");
    let (head, _) = PLANTED.split_once("[[commands]]").unwrap();
    let (_, sketch) = PLANTED.rsplit_once("```\n").unwrap();
    let none = format!("{head}commands = []\n```\n{sketch}");

    let failed = |text: &str| {
        checked("planted.md", text, &Model, &pages())
            .err()
            .unwrap_or_default()
    };

    assert_eq!(
        failed(&nothing),
        ["planted.md:30: The second layer names no section of a page that its answers wait for."]
    );
    assert_eq!(
        failed(&other),
        ["planted.md:34: A line is one call of `importa`, and opens with its name."]
    );
    assert_eq!(
        failed(&none),
        ["planted.md:30: The second layer gives no command line."]
    );
}
