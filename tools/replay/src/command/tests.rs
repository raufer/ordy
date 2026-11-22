// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on made-up files: what it prints and its exit for each outcome, and a failed comparer for a file it cannot read, inputs reversed, an empty side and a command line it does not take.

use std::collections::BTreeMap;

use super::{Ran, run};

/// A made-up file of import-linter's verdicts: `c1` keeps `no-client`, and `c2` breaks it by one pair.
const ORACLE: &str = concat!(
    r#"{"format": "import-linter.verdicts", "version": 1, "seed": "0"}"#,
    "\n",
    r#"{"kind": "commit", "commit": "c1", "error": null, "process_exit": 0, "verdicts": {"kept": 1}}"#,
    "\n",
    r#"{"kind": "contract", "commit": "c1", "id": "no-client", "verdict": "kept", "breaches": []}"#,
    "\n",
    r#"{"kind": "commit", "commit": "c2", "error": null, "process_exit": 0, "verdicts": {"broken": 1}}"#,
    "\n",
    r#"{"kind": "contract", "commit": "c2", "id": "no-client", "verdict": "broken", "breaches": [{"importer": "app.a", "imported": "app.client", "direct": [], "chains": []}]}"#,
    "\n",
);

/// The record of `c1` that answers as the oracle does.
const KEPT: &str = r#"{"format_version":0,"producer":"importa 0.1.0","commit":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"kept"}],"findings":[]}"#;

/// Returns the record of `c2`, its rule `verdict`, with a finding of each pair of `pairs`.
fn broken(verdict: &str, pairs: &[[&str; 2]]) -> String {
    let findings: Vec<String> = pairs
        .iter()
        .map(|[importer, imported]| format!(r#"{{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"A file can now load the client.","span":{{"file":"app/a.py","line":3}},"chain":[],"fingerprint":["{importer}","{imported}"]}}"#))
        .collect();
    format!(
        r#"{{"format_version":0,"producer":"importa 0.1.0","commit":"c2","rules":[{{"id":"no-client","mode":"hold","verdict":"{verdict}"}}],"findings":[{}]}}"#,
        findings.join(",")
    )
}

/// Returns what the command gives for the words `words`, each file read from `files` by its path, and any other path not read.
fn ran(words: &str, files: &[(&str, String)]) -> Ran {
    let files: BTreeMap<&str, &str> = files
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
    let words: Vec<String> = words.split_whitespace().map(str::to_owned).collect();
    run(&words, &|path| {
        files
            .get(path)
            .map(|text| (*text).to_owned())
            .ok_or_else(|| "No such file or directory (os error 2)".to_owned())
    })
}

/// Returns the oracle's file, and the records of `c1` as kept and of `c2` as `c2` gives, by their paths.
fn sides(c2: &str) -> Vec<(&'static str, String)> {
    vec![
        ("oracle.jsonl", ORACLE.to_owned()),
        ("records.jsonl", format!("{KEPT}\n{c2}\n")),
    ]
}

/// Records that answer as the oracle does print `equal`, and exit `0`.
///
/// Scenario: `replay verdicts oracle.jsonl records.jsonl`, the records answering `c1` and `c2` as the oracle does.
///
/// Expected behavior:
/// - standard output holds one line: `equal`, 2 commits and 2 rules compared, none in one side alone;
/// - standard error holds nothing, and the exit is `0`.
#[test]
fn records_that_answer_as_the_oracle_does_print_equal_and_exit_0() {
    let ran = ran(
        "verdicts oracle.jsonl records.jsonl",
        &sides(&broken("broken", &[["app.a", "app.client"]])),
    );

    assert_eq!(
        ran.out,
        [
            "equal: 2 commits and 2 rules compared; 0 commits of the oracle and 0 of the records stand in one side alone."
        ]
    );
    assert_eq!((ran.err.len(), ran.exit), (0, 0));
}

/// A planted difference is printed on its own line, and the comparison exits `1`.
///
/// Scenario: the records of `c2` drop the oracle's breach and keep the rule.
///
/// Expected behavior:
/// - standard output holds the missing breach, then the verdict that differs, then the outcome `unexplained`;
/// - the exit is `1`.
#[test]
fn a_planted_difference_is_printed_and_the_comparison_exits_1() {
    let ran = ran(
        "verdicts oracle.jsonl records.jsonl",
        &sides(&broken("kept", &[])),
    );

    assert_eq!(
        ran.out,
        [
            r#"unexplained: c2 no-client: the oracle finds the breach ["app.a","app.client"], and the records do not."#,
            "unexplained: c2 no-client: the oracle's verdict is `broken` and the records' `kept`, and no breach that the records add accounts for it.",
            "unexplained: 2 commits and 2 rules compared; 0 commits of the oracle and 0 of the records stand in one side alone.",
        ]
    );
    assert_eq!(ran.exit, 1);
}

/// A breach that the records add is unexplained with no explanation, exit `1`, and an explained superset with one, exit `0`.
///
/// Scenario: the records of `c2` add the pair `app.b` to `app.client`; the command runs once with no explanations, and once with `--explained` and a file that explains the pair.
///
/// Expected behavior:
/// - with none, standard output names the extra breach, then the outcome `unexplained`, and the exit is `1`;
/// - with the file, it names the explained extra with its reason, then the outcome `explained superset`, and the exit is `0`.
#[test]
fn an_added_breach_is_unexplained_alone_and_an_explained_superset_with_its_explanation() {
    let mut files = sides(&broken(
        "broken",
        &[["app.a", "app.client"], ["app.b", "app.client"]],
    ));
    files.push(("why.jsonl", r#"{"rule": "no-client", "fingerprint": ["app.b", "app.client"], "reason": "The engine counts the parent package."}"#.to_owned()));

    let (bare, explained) = (
        ran("verdicts oracle.jsonl records.jsonl", &files),
        ran(
            "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
            &files,
        ),
    );

    assert_eq!(
        (bare.out, bare.exit),
        (
            vec![
                r#"unexplained: c2 no-client: the records find the breach ["app.b","app.client"], and the oracle does not."#.to_owned(),
                "unexplained: 2 commits and 2 rules compared; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
            ],
            1
        )
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                r#"explained: c2 no-client ["app.b","app.client"]: The engine counts the parent package."#.to_owned(),
                "explained superset: 2 commits and 2 rules compared; 0 commits of the oracle and 0 of the records stand in one side alone.".to_owned(),
            ],
            0
        )
    );
}

/// A file that cannot be read, or is not of its format, is a failed comparer: one line on standard error, and exit `2`.
///
/// Scenario: the members are three runs: the records' path names no file; the explanations' file holds a line that is not JSON; the records' file holds a record of version 1.
///
/// Expected behavior:
/// - each prints nothing on standard output, and on standard error the one line beside it, which names the file and, for a file read, the line;
/// - each exits `2`.
#[test]
fn a_file_that_cannot_be_read_or_is_not_of_its_format_is_a_failed_comparer() {
    let good = broken("broken", &[["app.a", "app.client"]]);
    let mut explained = sides(&good);
    explained.push(("why.jsonl", "nope".to_owned()));
    let runs = [
        (
            ran("verdicts oracle.jsonl missing.jsonl", &sides(&good)),
            "error: the file `missing.jsonl` cannot be read: No such file or directory (os error 2)",
        ),
        (
            ran(
                "verdicts oracle.jsonl records.jsonl --explained why.jsonl",
                &explained,
            ),
            "error: `why.jsonl`, line 1: The line is not JSON: expected ident at line 1 column 2.",
        ),
        (
            ran(
                "verdicts oracle.jsonl records.jsonl",
                &sides(&good.replace("\"format_version\":0", "\"format_version\":1")),
            ),
            "error: `records.jsonl`, line 2: The record states `format_version` 1, and this reader reads version 0. Read the record with a reader of its own version.",
        ),
    ];

    for (ran, line) in runs {
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.to_owned()], 2),
            "{line}"
        );
    }
}

/// Inputs given the wrong way round are a failed comparer, and never a pass.
///
/// Scenario: `replay verdicts records.jsonl oracle.jsonl`: the records are given where the oracle's file goes, and the oracle's where the records go.
///
/// Expected behavior:
/// - standard error names the records' first line as no header of import-linter's verdicts;
/// - nothing is printed on standard output, and the exit is `2`.
#[test]
fn inputs_given_the_wrong_way_round_are_a_failed_comparer() {
    let ran = ran(
        "verdicts records.jsonl oracle.jsonl",
        &sides(&broken("broken", &[["app.a", "app.client"]])),
    );

    assert_eq!(
        ran.err,
        [
            "error: `records.jsonl`, line 1: The first line is not the header of `import-linter.verdicts` at version 1, so the file is not a file of import-linter's verdicts that this reader reads."
        ]
    );
    assert_eq!((ran.out.len(), ran.exit), (0, 2));
}

/// An empty side compares nothing, and is a failed comparer, never a pass.
///
/// Scenario: the members are two runs: the records' file is empty; the oracle's file holds its header alone.
///
/// Expected behavior:
/// - each prints on standard error that the two sides share no commit, nothing on standard output, and exits `2`.
#[test]
fn an_empty_side_compares_nothing_and_is_a_failed_comparer() {
    let runs = [
        ran(
            "verdicts oracle.jsonl records.jsonl",
            &[
                ("oracle.jsonl", ORACLE.to_owned()),
                ("records.jsonl", String::new()),
            ],
        ),
        ran(
            "verdicts oracle.jsonl records.jsonl",
            &[
                ("oracle.jsonl", ORACLE.lines().next().unwrap().to_owned()),
                ("records.jsonl", format!("{KEPT}\n")),
            ],
        ),
    ];

    for ran in runs {
        assert_eq!(
            ran.err,
            ["error: the two sides share no commit, so nothing is compared."]
        );
        assert_eq!((ran.out.len(), ran.exit), (0, 2));
    }
}

/// A command line that the comparer does not take is a failed comparer, with its usage.
///
/// Scenario: the members are four command lines: none; `verdicts` with one file; another command with two files; and `--explained` with no file.
///
/// Expected behavior:
/// - each prints on standard error the one line that says so and gives the usage, and exits `2`.
#[test]
fn a_command_line_that_the_comparer_does_not_take_is_a_failed_comparer_with_its_usage() {
    let lines = [
        "",
        "verdicts oracle.jsonl",
        "selections a b",
        "verdicts a b --explained",
    ];

    for words in lines {
        let ran = ran(words, &sides(KEPT));
        assert_eq!(
            (ran.err, ran.exit),
            (vec!["error: the command line is not one that the comparer takes; usage: replay verdicts <import-linter's verdicts> <records> [--explained <explanations>]".to_owned()], 2),
            "{words}"
        );
    }
}
