// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check`: it reads no file until `--compat` chooses the reading, the file that `--config` names reaches the engine whole, and a result fails only where a contract is not kept or an id is given twice.

use std::sync::Arc;

use ::run::compat::{Checked as Contract, Report, Verdict};
use ::run::{Checked, InMemory, Unchecked};
use formats::Outcome;
use serde_json::json;

use crate::check::command;
use crate::check::run::failing;
use crate::{Tree, answer};

/// Returns a check of `file` whose one contract is kept.
fn kept(file: &str) -> Checked {
    let contract = Contract {
        id: "alone".to_owned(),
        name: "Alone".to_owned(),
        kind: "independence".to_owned(),
        verdict: Verdict::Kept,
        pairs: Vec::new(),
        cycles: Vec::new(),
        ignored: 0,
        warnings: Vec::new(),
    };
    Checked {
        file: file.to_owned(),
        report: Report {
            files: 1,
            dependencies: 0,
            contracts: vec![contract],
            twice: Vec::new(),
        },
    }
}

/// Returns the tree of the leaf `check` over a stand-in that answers the current folder with `lint/contracts.ini` named, `pkg` with `setup.cfg` named, and refuses `odd.cfg`, named, as a file that does not read.
fn planted() -> Tree {
    let unread = Unchecked::Unread {
        file: "odd.cfg".to_owned(),
        why: "File contains no section headers.".to_owned(),
    };
    let engine = InMemory::new()
        .with_check(
            ".",
            Some("lint/contracts.ini"),
            Ok(kept("lint/contracts.ini")),
        )
        .with_check("pkg", Some("setup.cfg"), Ok(kept("setup.cfg")))
        .with_check(".", Some("odd.cfg"), Err(unread));
    Tree::new(vec![command(Arc::new(engine))])
}

/// Returns what `tree` tells of `line`: the file that a result read, or the reason of a refusal with its details; and the exit.
fn told(tree: &Tree, line: &[&str]) -> (serde_json::Value, u8) {
    let words: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
    let answered = answer(tree, &words, None, "1.2.3");
    let told = match answered.output().outcome() {
        Outcome::Result { result, .. } => result["file"].clone(),
        Outcome::Refusal { refusal, .. } => json!([refusal.reason(), refusal.details()]),
    };
    (told, answered.exit())
}

/// The file that `--config` names reaches the engine whole, in either spelling, and the folder with it, where `--compat` chooses the reading.
///
/// Scenario: on [`planted`], the leaf is asked `check --compat --config lint/contracts.ini`, `check pkg --config=setup.cfg --compat` and `check --compat --config odd.cfg`.
///
/// Expected behavior:
/// - the first two are results, which name `lint/contracts.ini` and `setup.cfg` as the file read, and exit `0`;
/// - the third is refused `invalid_contract_file`, and exits `6`.
#[test]
fn the_file_that_config_names_reaches_the_engine_whole() {
    let tree = planted();

    let told = [
        told(
            &tree,
            &["check", "--compat", "--config", "lint/contracts.ini"],
        ),
        told(&tree, &["check", "pkg", "--config=setup.cfg", "--compat"]),
        told(&tree, &["check", "--compat", "--config", "odd.cfg"]),
    ];

    assert_eq!(
        told,
        [
            (json!("lint/contracts.ini"), 0),
            (json!("setup.cfg"), 0),
            (
                json!(["invalid_contract_file", {"file": "odd.cfg", "why": "File contains no section headers."}]),
                6
            ),
        ]
    );
}

/// Without `--compat` the check chooses no reading and reads no file; the switch is given once, as its word alone.
///
/// Scenario: on [`planted`], whose stand-in would answer each folder that these lines name, the leaf is asked `check --config lint/contracts.ini`, `check pkg`, `check --compat --compat`, `check --compat=yes` and `check --compat --config lint/contracts.ini --human`.
///
/// Expected behavior:
/// - the first two are refused `no_reading`, which names `--compat`, and exit `2`, the engine not asked;
/// - the third is refused `invalid_option_use`, `--compat` given `twice`, and exits `2`;
/// - the fourth is refused `unknown_option`, the switch given a value being no option that the leaf takes, and exits `2`;
/// - the last, the switch beside another option and `--human`, is the result, and exits `0`.
#[test]
fn without_compat_the_check_chooses_no_reading_and_reads_no_file() {
    let tree = planted();

    let told = [
        told(&tree, &["check", "--config", "lint/contracts.ini"]),
        told(&tree, &["check", "pkg"]),
        told(&tree, &["check", "--compat", "--compat"]),
        told(&tree, &["check", "--compat=yes"]),
        told(
            &tree,
            &[
                "check",
                "--compat",
                "--config",
                "lint/contracts.ini",
                "--human",
            ],
        ),
    ];

    let no_reading = (json!(["no_reading", {"option": "--compat"}]), 2);
    assert_eq!(
        told,
        [
            no_reading.clone(),
            no_reading,
            (
                json!(["invalid_option_use", {"option": "--compat", "why": "twice"}]),
                2
            ),
            (json!(["unknown_option", {"option": "--compat=yes"}]), 2),
            (json!("lint/contracts.ini"), 0),
        ]
    );
}

/// A result fails, as import-linter exits 1, only where a contract is broken or not judged, or an id is given twice.
///
/// Scenario: five results: all kept; one broken; one not judged; all kept with one id given twice; and one that holds no count, as no check writes.
///
/// Expected behavior:
/// - the first and the last do not fail;
/// - the other three do.
#[test]
fn a_result_fails_only_where_a_contract_is_not_kept_or_an_id_is_given_twice() {
    let results = [
        json!({ "kept": 2, "broken": 0, "not_judged": 0, "twice": [] }),
        json!({ "kept": 1, "broken": 1, "not_judged": 0, "twice": [] }),
        json!({ "kept": 1, "broken": 0, "not_judged": 1, "twice": [] }),
        json!({ "kept": 2, "broken": 0, "not_judged": 0, "twice": ["one"] }),
        json!({}),
    ];

    let failed = results.map(|result| failing(&result));

    assert_eq!(failed, [false, true, true, true, false]);
}
