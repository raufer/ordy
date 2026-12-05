// SPDX-License-Identifier: MIT OR Apache-2.0
//! The leaf `check`: the file that `--config` names reaches the engine whole, and a result fails only where a contract is not kept or an id is given twice.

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

/// The file that `--config` names reaches the engine whole, in either spelling, and the folder with it.
///
/// Scenario: a stand-in answers the current folder with `lint/contracts.ini` named, `pkg` with `setup.cfg` named, and refuses `odd.cfg`, named, as a file that does not read; the leaf is asked `check --config lint/contracts.ini`, `check pkg --config=setup.cfg` and `check --config odd.cfg`.
///
/// Expected behavior:
/// - the first two are results, which name `lint/contracts.ini` and `setup.cfg` as the file read, and exit `0`;
/// - the third is refused `invalid_contract_file`, and exits `6`.
#[test]
fn the_file_that_config_names_reaches_the_engine_whole() {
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
    let tree = Tree::new(vec![command(Arc::new(engine))]);
    let asked = |line: &[&str]| {
        let words: Vec<String> = line.iter().map(|word| (*word).to_owned()).collect();
        let answered = answer(&tree, &words, None, "1.2.3");
        let told = match answered.output().outcome() {
            Outcome::Result { result, .. } => result["file"].clone(),
            Outcome::Refusal { refusal, .. } => json!(refusal.reason()),
        };
        (told, answered.exit())
    };

    let told = [
        asked(&["check", "--config", "lint/contracts.ini"]),
        asked(&["check", "pkg", "--config=setup.cfg"]),
        asked(&["check", "--config", "odd.cfg"]),
    ];

    assert_eq!(
        told,
        [
            (json!("lint/contracts.ini"), 0),
            (json!("setup.cfg"), 0),
            (json!("invalid_contract_file"), 6),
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
