// SPDX-License-Identifier: MIT OR Apache-2.0
//! A made-up file of import-linter's verdicts, read; and each way in which a file is not of the format, refused at its line.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::read;
use crate::{Answer, Answers, Commit, Judged, Unread};

/// A made-up file of import-linter's verdicts, with every field that the oracle writes: two commits, the first with two contracts kept, the second with a broken one of two breaching pairs, one that import-linter does not judge and one whose options are invalid; and a third commit at which the oracle failed.
const VERDICTS: &str = r#"{"format": "import-linter.verdicts", "version": 1, "seed": "0", "set": "history"}
{"checkout_seconds": 0.1, "commit": "c1", "error": null, "exit": 0, "graph_seconds": 0.1, "imports": 10, "kind": "commit", "modules": 5, "path_mismatch": [], "process_exit": 0, "process_seconds": 0.5, "seconds": 0.1, "seed": "0", "stops_at": null, "verdicts": {"kept": 2}}
{"breaches": [], "commit": "c1", "id": "layers", "ignored": 1, "kind": "contract", "message": null, "name": "Layers", "seconds": 0.01, "type": "layers", "undeclared": [], "verdict": "kept", "warnings": []}
{"breaches": [], "commit": "c1", "id": "no-client", "ignored": 0, "kind": "contract", "message": null, "name": "No client", "seconds": 0.01, "type": "forbidden", "undeclared": [], "verdict": "kept", "warnings": []}
{"checkout_seconds": 0.1, "commit": "c2", "error": null, "exit": 1, "graph_seconds": 0.1, "imports": 12, "kind": "commit", "modules": 5, "path_mismatch": [], "process_exit": 0, "process_seconds": 0.5, "seconds": 0.1, "seed": "0", "stops_at": "odd", "verdicts": {"broken": 1, "invalid": 1, "not_judged": 1}}
{"breaches": [{"chains": [{"firsts": [], "lasts": [], "links": [["app.a", "app.m", [3]], ["app.m", "app.client", [7]]]}], "direct": [], "imported": "app.client", "importer": "app.a"}, {"chains": [], "direct": [["app.b", "app.client", [1, 4]]], "imported": "app.client", "importer": "app.b"}], "commit": "c2", "id": "no-client", "ignored": 0, "kind": "contract", "message": null, "name": "No client", "seconds": 0.01, "type": "forbidden", "undeclared": [], "verdict": "broken", "warnings": []}
{"breaches": [], "commit": "c2", "id": "custom", "ignored": 0, "kind": "contract", "message": null, "name": "Custom", "seconds": 0.0, "type": "mine.Custom", "undeclared": [], "verdict": "not_judged", "warnings": []}
{"breaches": [], "commit": "c2", "id": "odd", "ignored": 0, "kind": "contract", "message": "{'layers': ['Missing data.']}", "name": "Odd", "seconds": 0.0, "type": "layers", "undeclared": [], "verdict": "invalid", "warnings": []}
{"checkout_seconds": 0.1, "commit": "c3", "error": "ImportError: no root", "kind": "commit", "path_mismatch": [], "process_exit": 0, "process_seconds": 0.5, "seconds": 0.1, "seed": "0", "stops_at": null}
"#;

/// Returns a rule's answer of `verdict`, with each pair of `pairs` as a breach.
fn judged(verdict: Verdict, pairs: &[[&str; 2]]) -> Answer {
    let breaches: BTreeSet<Vec<String>> = pairs
        .iter()
        .map(|pair| pair.iter().map(|name| (*name).to_owned()).collect())
        .collect();
    Answer::Judged(Judged {
        verdict,
        breaches,
        acyclic: false,
    })
}

/// A file of the oracle's shape is read into each commit's answers, each contract's verdict read as the record's and each breaching pair as a fingerprint.
///
/// Scenario: the made-up file of this module, with every field that the oracle writes, is read.
///
/// Expected behavior:
/// - `c1` answers two rules, both kept;
/// - `c2` answers `no-client` broken with the two pairs `app.a` to `app.client` and `app.b` to `app.client`, `custom` not judged and `odd`, whose options are invalid, not judged;
/// - `c3` is a commit at which the oracle failed, with its error.
#[test]
fn a_file_of_the_oracle_s_shape_is_read_into_each_commit_s_answers() {
    let read = read(VERDICTS);

    let c1 = BTreeMap::from([
        ("layers".to_owned(), judged(Verdict::Kept, &[])),
        ("no-client".to_owned(), judged(Verdict::Kept, &[])),
    ]);
    let c2 = BTreeMap::from([
        ("custom".to_owned(), judged(Verdict::NotJudged, &[])),
        (
            "no-client".to_owned(),
            judged(
                Verdict::Broken,
                &[["app.a", "app.client"], ["app.b", "app.client"]],
            ),
        ),
        ("odd".to_owned(), judged(Verdict::NotJudged, &[])),
    ]);
    let expected: Answers = BTreeMap::from([
        ("c1".to_owned(), Commit::Answered(c1)),
        ("c2".to_owned(), Commit::Answered(c2)),
        (
            "c3".to_owned(),
            Commit::Failed("ImportError: no root".to_owned()),
        ),
    ]);
    assert_eq!(read, Ok(expected));
}

/// A process of the oracle that exited otherwise than 0, and a contract whose check raised, are read as failures.
///
/// Scenario: a file holds a commit `c1` whose `error` is null and whose process exited `1`, and a commit `c2` with one contract whose verdict is `error`.
///
/// Expected behavior:
/// - `c1` is a commit at which the oracle failed: its process exited with `1`;
/// - at `c2` the rule `boom` is a failure, with import-linter's message.
#[test]
fn a_process_that_exited_otherwise_and_a_contract_that_raised_are_read_as_failures() {
    let text = concat!(
        r#"{"format": "import-linter.verdicts", "version": 1}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c1", "error": null, "process_exit": 1, "stderr": "Traceback"}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c2", "error": null, "process_exit": 0, "verdicts": {"error": 1}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c2", "id": "boom", "type": "forbidden", "verdict": "error", "message": "KeyError: 'x'", "breaches": []}"#,
        "\n",
    );

    let read = read(text);

    let expected: Answers = BTreeMap::from([
        (
            "c1".to_owned(),
            Commit::Failed("the oracle's process exited with 1".to_owned()),
        ),
        (
            "c2".to_owned(),
            Commit::Answered(BTreeMap::from([(
                "boom".to_owned(),
                Answer::Failed("import-linter failed on the contract: KeyError: 'x'".to_owned()),
            )])),
        ),
    ]);
    assert_eq!(read, Ok(expected));
}

/// A file that is not of the format is refused at the line where it stops being so.
///
/// Scenario: the members are sixteen files, each the made-up file of this module, or its header, with one fault: no line at all; a header of another format; a header of version 2; a line that is not JSON; a line that is a list; a line of another kind; a contract before its commit; a contract given twice; a commit given twice; a kept contract that lists a breach; a commit that counts three contracts with two that follow; a verdict that the format does not give; a contract with no list of breaches; a contract with no type; a commit whose counts add up past the largest whole number; and a contract of a commit at which the oracle failed.
///
/// Expected behavior:
/// - each is refused at its line, with the sentence that says what is wrong there.
#[test]
fn a_file_that_is_not_of_the_format_is_refused_at_its_line() {
    let header = r#"{"format": "import-linter.verdicts", "version": 1}"#;
    let commit = |name: &str, kept: u64| {
        format!(
            r#"{{"kind": "commit", "commit": "{name}", "error": null, "verdicts": {{"kept": {kept}}}}}"#
        )
    };
    let contract = |name: &str, id: &str| {
        format!(
            r#"{{"kind": "contract", "commit": "{name}", "id": "{id}", "type": "forbidden", "verdict": "kept", "breaches": []}}"#
        )
    };
    let file = |lines: &[String]| lines.join("\n");
    let not_of_the_format = "The first line is not the header of `import-linter.verdicts` at version 1, so the file is not a file of import-linter's verdicts that this reader reads.";
    let faults: [(String, Unread); 16] = [
        (String::new(), Unread::at(1, "The file holds no line, and so no header.")),
        (r#"{"format": "import-linter.commits", "version": 1}"#.to_owned(), Unread::at(1, not_of_the_format)),
        (r#"{"format": "import-linter.verdicts", "version": 2}"#.to_owned(), Unread::at(1, not_of_the_format)),
        (file(&[header.to_owned(), "nope".to_owned()]), Unread::at(2, "The line is not JSON: expected ident at line 1 column 2.")),
        (file(&[header.to_owned(), "[1]".to_owned()]), Unread::at(2, "The line is not a JSON object.")),
        (file(&[header.to_owned(), r#"{"kind": "diff"}"#.to_owned()]), Unread::at(2, "`kind` is neither `commit` nor `contract`.")),
        (file(&[header.to_owned(), contract("c1", "a")]), Unread::at(2, "The contract names the commit `c1`, which no line above answers for.")),
        (file(&[header.to_owned(), commit("c1", 2), contract("c1", "a"), contract("c1", "a")]), Unread::at(4, "The contract `a` has a second line for the commit `c1`.")),
        (file(&[header.to_owned(), commit("c1", 0), commit("c1", 0)]), Unread::at(3, "The commit `c1` has a second line.")),
        (
            file(&[header.to_owned(), commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "type": "forbidden", "verdict": "kept", "breaches": [{"importer": "x", "imported": "y"}]}"#.to_owned()]),
            Unread::at(3, "The contract is kept, and its line lists a breach."),
        ),
        (file(&[header.to_owned(), commit("c1", 3), contract("c1", "a"), contract("c1", "b")]), Unread::at(2, "The commit `c1` counts 3 contracts, and the file holds 2 for it.")),
        (
            file(&[header.to_owned(), commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "verdict": "held", "breaches": []}"#.to_owned()]),
            Unread::at(3, "`verdict` is `held`, which no line of the format gives."),
        ),
        (
            file(&[header.to_owned(), commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "verdict": "kept"}"#.to_owned()]),
            Unread::at(3, "`breaches` is not a list."),
        ),
        (
            file(&[header.to_owned(), commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "verdict": "kept", "breaches": []}"#.to_owned()]),
            Unread::at(3, "`type` is not a text that is not empty."),
        ),
        (
            file(&[header.to_owned(), r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"kept": 18446744073709551615, "broken": 1}}"#.to_owned()]),
            Unread::at(2, "The counts of `verdicts` add up past the largest whole number that a count holds."),
        ),
        (
            file(&[header.to_owned(), r#"{"kind": "commit", "commit": "c1", "error": "boom"}"#.to_owned(), contract("c1", "a")]),
            Unread::at(3, "The contract names the commit `c1`, at which the line above says the oracle failed."),
        ),
    ];

    for (text, refused) in faults {
        assert_eq!(read(&text), Err(refused.clone()), "{refused}");
    }
}

/// A breaching pair of an acyclic contract is read in the order of its names, and a pair of any other contract in the oracle's order.
///
/// Scenario: a file holds one commit with a contract of the type `acyclic_siblings` and one of the type `forbidden`, each broken by the pair whose importer is `app.b` and whose imported is `app.a`.
///
/// Expected behavior:
/// - the acyclic contract's answer is marked acyclic, and its pair is `app.a` then `app.b`;
/// - the forbidden contract's answer is not, and its pair is `app.b` then `app.a`.
#[test]
fn an_acyclic_contract_s_pair_is_read_in_the_order_of_its_names_and_another_s_as_given() {
    let text = concat!(
        r#"{"format": "import-linter.verdicts", "version": 1}"#,
        "\n",
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"broken": 2}}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "cycles", "type": "acyclic_siblings", "verdict": "broken", "breaches": [{"importer": "app.b", "imported": "app.a", "package": "app", "count": 1}]}"#,
        "\n",
        r#"{"kind": "contract", "commit": "c1", "id": "forbid", "type": "forbidden", "verdict": "broken", "breaches": [{"importer": "app.b", "imported": "app.a"}]}"#,
        "\n",
    );

    let read = read(text).unwrap();

    let pair = |one: &str, two: &str| BTreeSet::from([vec![one.to_owned(), two.to_owned()]]);
    let expected = BTreeMap::from([
        (
            "cycles".to_owned(),
            Answer::Judged(Judged {
                verdict: Verdict::Broken,
                breaches: pair("app.a", "app.b"),
                acyclic: true,
            }),
        ),
        (
            "forbid".to_owned(),
            Answer::Judged(Judged {
                verdict: Verdict::Broken,
                breaches: pair("app.b", "app.a"),
                acyclic: false,
            }),
        ),
    ]);
    assert_eq!(read.get("c1"), Some(&Commit::Answered(expected)));
}
