// SPDX-License-Identifier: MIT OR Apache-2.0
//! Each character that a terminal reads otherwise than the shells' `-c`, each half of a run's failure, and what a second layer waits for, planted.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use model::Model;

use super::given::{pages, planted};
use crate::case::checked;
use crate::pages::numbers;
use crate::second::{Line, SHELLS, handed};

/// Each line that a terminal reads otherwise, as a TOML string, and the
/// character that the failure names, as the failure escapes it.
const READ_OTHERWISE: [(&str, &str); 17] = [
    ("'importa why a.py; c.py'", ";"),
    ("'importa why a.py | c.py'", "|"),
    ("'importa why a.py & c.py'", "&"),
    ("'importa why `a.py`'", "`"),
    ("'importa why $HOME'", "$"),
    ("'importa why < a.py'", "<"),
    ("'importa why > a.py'", ">"),
    ("\"importa why\\na.py\"", "\\n"),
    ("'importa check # a note'", "#"),
    ("'importa why a!b'", "!"),
    ("'importa why \"a!b\"'", "!"),
    ("'importa why \"a\\!b\"'", "!"),
    ("'importa why a{1,2}'", "{"),
    ("'importa why a}'", "}"),
    ("'importa why a.py \\'", "\\\\"),
    ("\"importa why 'a' #b\"", "#"),
    ("\"importa why \\\"a\\\" #b\"", "#"),
];

/// Each character that a terminal reads otherwise than the shells' `-c`, or that starts a second call, is refused at its line.
///
/// Scenario: the members are the lines of `READ_OTHERWISE`, in this file, each put in place of the planted case's line: `;`, `|`, `&`, a backtick, `$`, `<`, `>` and a line feed anywhere; `#`, `{` and `}` outside quotes; `!` outside quotes and inside double quotes, there escaped as well; a `\` that ends the line; and `#` after a quote in single quotes and after one in double quotes, each closed. Beside them, three lines are put in its place: `#`, `{`, `}` and `!` inside single quotes with `#` inside double quotes; `#` after an escaped quote inside double quotes; and `#` escaped outside quotes.
///
/// Expected behavior:
/// - each member gives one failure at the line's line, 34, which names its character;
/// - none of the three lines that hold those characters quoted or escaped gives a failure.
#[test]
fn each_character_that_a_terminal_reads_otherwise_is_refused() {
    for (typed, character) in READ_OTHERWISE {
        let text = planted(
            "line = 'importa why a.py --to c.py'",
            &format!("line = {typed}"),
        );

        let found = checked("planted.md", &text, &Model, &pages())
            .err()
            .unwrap_or_default();

        assert_eq!(
            found,
            [format!(
                "planted.md:34: A line is one call of `importa` that a terminal reads as the shells' `-c` does, and `{character}` is read otherwise here."
            )],
            "{typed}"
        );
    }
    for typed in [
        "'''importa query 'a#b{c}!d' \"e#f\"'''",
        "'''importa why \"a\\\"#b\"'''",
        "'importa why a\\#b'",
    ] {
        let text = planted(
            "line = 'importa why a.py --to c.py'",
            &format!("line = {typed}"),
        );
        assert!(
            checked("planted.md", &text, &Model, &pages()).is_ok(),
            "{typed}"
        );
    }
}

/// A line handed to the shells directly is refused as a case's reading refuses it, and run under no shell.
///
/// Scenario: the lines `importa check # a note` and `importa query "a!b"`, each stating the words that `-c` would hand, are handed to the two shells of `SHELLS` directly, with a stand-in that does not exist.
///
/// Expected behavior:
/// - each gives one failure, at its line, which names `#` and `!`, and none for the missing stand-in, since no shell runs it.
#[test]
fn a_line_handed_directly_is_refused_as_reading_refuses_it() {
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty");
    let lines = [
        ("importa check # a note", vec!["check"]),
        ("importa query \"a!b\"", vec!["query", "a!b"]),
    ];

    let found: Vec<Vec<String>> = lines
        .iter()
        .map(|(typed, words)| {
            let line = Line {
                typed: (*typed).to_owned(),
                words: words.iter().map(|&word| word.to_owned()).collect(),
                at: 3,
            };
            handed(
                "planted.md",
                &line,
                &SHELLS,
                Path::new("/no/such/stand-in"),
                &empty,
            )
        })
        .collect();

    assert_eq!(
        found,
        [
            vec!["planted.md:3: A line is one call of `importa` that a terminal reads as the shells' `-c` does, and `#` is read otherwise here.".to_owned()],
            vec!["planted.md:3: A line is one call of `importa` that a terminal reads as the shells' `-c` does, and `!` is read otherwise here.".to_owned()],
        ]
    );
}

/// Returns a program at `name`, in the tests' own folder, whose text is `body` after a line that names `sh`.
fn program(name: &str, body: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cases/{name}"));
    let _ = std::fs::create_dir_all(Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty"));
    let _ = std::fs::write(&path, format!("#!/bin/sh\n{body}\n"));
    let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755));
    path
}

/// A run that exits otherwise than `0` is a failure though it writes nothing, and one that writes to standard error is a failure though it exits `0`.
///
/// Scenario: the line `importa check` is run under bash, once with a stand-in that exits `1` and writes nothing, and once with one that writes `a note` to standard error and then hands its words to `words`.
///
/// Expected behavior:
/// - the first gives one failure, with the exit status `1` and nothing written;
/// - the second gives one failure, with the exit status `0` and `a note`.
#[test]
fn an_exit_and_a_note_on_standard_error_are_each_a_failure() {
    let silent = program("silent.sh", "exit 1");
    let noting = program(
        "noting.sh",
        &format!(
            "echo a note >&2\nexec \"{}\" \"$@\"",
            env!("CARGO_BIN_EXE_words")
        ),
    );
    let line = Line {
        typed: "importa check".to_owned(),
        words: vec!["check".to_owned()],
        at: 3,
    };
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cases/empty");

    let exited = handed("planted.md", &line, &SHELLS[..1], &silent, &empty);
    let noted = handed("planted.md", &line, &SHELLS[..1], &noting, &empty);

    assert_eq!(
        exited,
        ["planted.md:3: under `bash` the line fails, exit status: 1: "]
    );
    assert_eq!(
        noted,
        ["planted.md:3: under `bash` the line fails, exit status: 0: a note"]
    );
}

/// A second layer waits only for a section or a statement that a page gives.
///
/// Scenario: the planted page gives section 2 and its statements 2.1 and 2.6, read from its ordered lists, the second of which starts at 6, with a list of two items nested in 2.1 and a heading `### 3.` before 2.6; the planted case's `waits_for` is made `graph.md 2.7`, `rules.md 9` and `graph.md`, and then `graph.md 2`.
///
/// Expected behavior:
/// - the page's numbers are exactly 2, 2.1 and 2.6;
/// - each of the first three fails at its line, 30, as naming no section or statement;
/// - `graph.md 2` holds.
#[test]
fn a_second_layer_waits_only_for_what_a_page_gives() {
    let wrong = planted(
        r#"waits_for = ["graph.md 2.6"]"#,
        r#"waits_for = ["graph.md 2.7", "rules.md 9", "graph.md"]"#,
    );
    let section = planted(
        r#"waits_for = ["graph.md 2.6"]"#,
        r#"waits_for = ["graph.md 2"]"#,
    );
    let failure = |named: &str| {
        format!(
            "planted.md:30: `{named}` names no section or statement of a page of `docs/spec/`: a page's file, a space, and a number that the page gives, as `graph.md 2.6`."
        )
    };

    assert_eq!(
        numbers(super::given::PAGE).into_iter().collect::<Vec<_>>(),
        ["2", "2.1", "2.6"]
    );
    assert_eq!(
        checked("planted.md", &wrong, &Model, &pages())
            .err()
            .unwrap_or_default(),
        [
            failure("graph.md 2.7"),
            failure("rules.md 9"),
            failure("graph.md")
        ]
    );
    assert!(checked("planted.md", &section, &Model, &pages()).is_ok());
}
