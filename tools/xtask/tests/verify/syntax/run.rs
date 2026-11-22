// SPDX-License-Identifier: MIT OR Apache-2.0
//! One run of the reader, for a Rust text and a Python text together.

use xtask::syntax::found::{Match, read};
use xtask::syntax::{python, rust, set};

use super::asked::{FOLDER, asked, copy, read_at, text};
use crate::fake::{Fake, exits};

/// The reader writes its own configuration and a copy of each text, and
/// starts ast-grep once with the rules given and the copies after two
/// dashes.
///
/// Scenario: a Rust text that holds ast-grep's own word in a comment and a
/// Python text; the rules of a file of each language; ast-grep answers for
/// both copies.
///
/// Expected behavior:
/// - the configuration holds no folder of rules, and lies in the folder
///   that the part named;
/// - each copy lies there under the path given, with ast-grep's word spelt
///   otherwise and nothing else changed;
/// - ast-grep is started once: its own configuration, the rules as joined,
///   the stream of JSON, two dashes, then the two copies in their order;
/// - each text has its one match, and nothing failed.
#[test]
fn the_reader_writes_its_configuration_and_copies_and_starts_ast_grep_once() {
    let word = ["ast-grep", "ignore"].join("-");
    let rust_text = format!("// {word}\nfn a() {{}}\n");
    let texts = [
        text("crates/a/src/lib.rs", &rust_text),
        text("python/tests/test_a.py", "def test_a():\n    pass\n"),
    ];
    let (first, second) = (copy("crates/a/src/lib.rs"), copy("python/tests/test_a.py"));
    let answer = [read_at(&first, "rust"), read_at(&second, "python")].join("\n");
    let fake = Fake::clean().answering("ast-grep scan", exits(0, &answer));
    let rules = set(&[rust::FILE, python::FILE]);

    let scanned = asked(&fake, &rules, &texts).expect("ast-grep answers");

    let config = format!("/r/target/{FOLDER}/sgconfig.yml");
    assert_eq!(fake.written(&config).as_deref(), Some("ruleDirs: []\n"));
    assert_eq!(
        fake.written(&first).as_deref(),
        Some("// ast-grep-ign0re\nfn a() {}\n")
    );
    assert_eq!(
        fake.written(&second).as_deref(),
        Some("def test_a():\n    pass\n")
    );
    assert_eq!(
        fake.lines("ast-grep scan"),
        [format!(
            "ast-grep scan --config {config} --inline-rules {rules} --json=stream -- {first} {second}"
        )]
    );
    let rules_read: Vec<Vec<&str>> = scanned
        .read
        .iter()
        .map(|matches| {
            let matches = matches.as_deref().unwrap_or_default();
            matches.iter().map(|found| found.rule.as_str()).collect()
        })
        .collect();
    assert_eq!(rules_read, [vec!["rust-file"], vec!["python-file"]]);
    assert_eq!(scanned.failures, Vec::new());
}

/// A text with no answer is a failed tool for that text, beside the texts
/// that were read, and a text of white space alone owes no answer.
///
/// Scenario: three texts: a Python text that ast-grep answers for, a Rust
/// text of 12 bytes that it gives no answer for, and a text of white space
/// alone that it gives no answer for.
///
/// Expected behavior:
/// - the first has its match, the second has none, and the third has no
///   match and is read all the same;
/// - one failure, of ast-grep, which names the second text as the part
///   showed it, its size, and what the part wanted of it.
#[test]
fn a_text_with_no_answer_is_a_failed_tool_for_that_text_and_white_space_owes_none() {
    let texts = [
        text("python/tests/test_a.py", "def test_a():\n    pass\n"),
        text("crates/a/src/lib.rs", "fn main() {}"),
        text("crates/a/src/blank.rs", " \n\t\n"),
    ];
    let answer = read_at(&copy("python/tests/test_a.py"), "python");
    let fake = Fake::clean().answering("ast-grep scan", exits(0, &answer));

    let scanned = asked(&fake, python::FILE, &texts).expect("ast-grep answers");

    let read: Vec<Option<usize>> = scanned
        .read
        .iter()
        .map(|matches| matches.as_ref().map(Vec::len))
        .collect();
    assert_eq!(read, [Some(1), None, Some(0)]);
    let failures: Vec<(&str, &str)> = scanned
        .failures
        .iter()
        .map(|failure| (failure.tool.as_str(), failure.message.as_str()))
        .collect();
    assert_eq!(
        failures,
        [(
            "ast-grep",
            "`ast-grep scan` gave no answer for `crates/a/src/lib.rs`, a file of 12 bytes, so its tests cannot be read."
        )]
    );
}

/// With no text, the reader writes nothing and starts nothing.
///
/// Scenario: no text is given, on a machine where the folder of the copies
/// cannot be written.
///
/// Expected behavior:
/// - nothing is read and nothing failed;
/// - ast-grep is not started.
#[test]
fn with_no_text_the_reader_writes_nothing_and_starts_nothing() {
    let fake = Fake::clean().unwritable("/r/target/xtask");

    let scanned = asked(&fake, rust::FILE, &[]).expect("nothing is asked of the machine");

    assert_eq!((scanned.read.len(), scanned.failures.len()), (0, 0));
    assert!(!fake.ran("ast-grep scan"));
}

/// The rules go to ast-grep as one text, each after a line of three dashes.
///
/// Scenario: two rules joined, then one rule alone, then none.
///
/// Expected behavior:
/// - two rules are the first, a line of three dashes, and the second;
/// - one rule is itself, and no rule is the empty text.
#[test]
fn the_rules_go_to_ast_grep_as_one_text_each_after_a_line_of_three_dashes() {
    assert_eq!(set(&["id: a\n", "id: b\n"]), "id: a\n---\nid: b\n");
    assert_eq!(set(&["id: a\n"]), "id: a\n");
    assert_eq!(set(&[]), "");
}

/// A match is read with its rule, its place, its line and what its rule
/// names, and a file is answered for only by the rule `file`.
///
/// Scenario: what ast-grep prints for two files: for the first, the match
/// of `rust-file` and a match that names `$NAME`, `$ITEM` and `$VALUE`; for
/// the second, a match of a test alone; and a line that is no JSON.
///
/// Expected behavior:
/// - the first file has its two matches, in the order printed: the match
///   of the file, from byte 0 to byte 90 on line 1, which names nothing;
///   then the match of `rust-path`, from byte 0 to byte 19, with its line
///   counted from 1, its name and its two places;
/// - the second file, which no rule `file` matched, is not answered for.
#[test]
fn a_match_is_read_with_what_its_rule_names_and_a_file_is_answered_for_by_the_rule_file() {
    let printed = [
        r#"{"file":"a.rs","range":{"byteOffset":{"end":90,"start":0},"start":{"line":0}},"ruleId":"rust-file"}"#,
        r#"{"file":"a.rs","metaVariables":{"single":{"ITEM":{"range":{"byteOffset":{"end":40,"start":20}}},"NAME":{"text":"t"},"VALUE":{"range":{"byteOffset":{"end":18,"start":9}}}}},"range":{"byteOffset":{"end":19,"start":0},"start":{"line":4}},"ruleId":"rust-path"}"#,
        "not a line of JSON",
        r#"{"file":"b.rs","metaVariables":{"single":{"NAME":{"text":"t"}}},"range":{"byteOffset":{"end":30,"start":10},"start":{"line":1}},"ruleId":"rust-test"}"#,
    ]
    .join("\n");

    let files = read(&printed);

    let file = Match {
        rule: "rust-file".to_owned(),
        start: 0,
        end: 90,
        line: 1,
        name: String::new(),
        item: None,
        value: None,
    };
    let path = Match {
        rule: "rust-path".to_owned(),
        start: 0,
        end: 19,
        line: 5,
        name: "t".to_owned(),
        item: Some((20, 40)),
        value: Some((9, 18)),
    };
    assert_eq!(
        files.get("a.rs").map(Vec::as_slice),
        Some([file, path].as_slice())
    );
    assert_eq!(files.keys().collect::<Vec<_>>(), ["a.rs"]);
}

/// A match answers to its fact, the rule's name without its language, and
/// holds the places inside it.
///
/// Scenario: a match of the rule `rust-path`, from byte 0 to byte 19.
///
/// Expected behavior:
/// - it is of the fact `path`, and neither of `rust-path` nor of `file`;
/// - it holds its own two ends and a place between them, and not a place
///   that ends past its end.
#[test]
fn a_match_answers_to_its_fact_and_holds_the_places_inside_it() {
    let path = Match {
        rule: "rust-path".to_owned(),
        start: 0,
        end: 19,
        line: 5,
        name: String::new(),
        item: None,
        value: None,
    };

    assert!(path.is("path") && !path.is("rust-path") && !path.is("file"));
    assert!(path.holds(0, 19) && path.holds(3, 9) && !path.holds(3, 20));
}
