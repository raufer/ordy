// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on records whose paths stand under a root that is not the codebase's top: the roots that the command line gives, in the records and in the explanations, and a root that is refused.

use super::given::{oracle, outcome, ran, record};

/// The oracle's pair of `shop.domain` and `shop.clients`, which lists no proof.
const PAIR: &str = r#"{"importer": "shop.domain", "imported": "shop.clients"}"#;

/// Returns the oracle's file with its one pair, the record of the findings `findings`, and an explanation of the finding of `services/api/shop/web/views.py`, by their paths.
fn files(findings: &[[&'static str; 2]]) -> Vec<(&'static str, String)> {
    let findings: Vec<_> = findings.iter().map(|names| (*names, &[][..])).collect();
    vec![
        ("oracle.jsonl", oracle("forbidden", &[PAIR])),
        ("records.jsonl", format!("{}\n", record(&findings))),
        ("why.jsonl", r#"{"rule": "no-clients", "fingerprint": ["services/api/shop/web/views.py", "services/api/shop/clients/http.py"], "reason": "Another route."}"#.to_owned()),
    ]
}

/// A record's paths are read under the roots that the command line gives, and from the top alone where it gives none.
///
/// Scenario: the oracle breaks `no-clients` by the pair of `shop.domain` and `shop.clients`; the record's one finding names `services/api/shop/domain/orders.py` and `services/api/shop/clients/http.py`. The members are four command lines: `--root services/api`; `--root .` and `--root services/api`; those two in the other order; and no root.
///
/// Expected behavior:
/// - each of the three that give the root `services/api` prints `equal`, with 1 breach against 1 finding, and exits `0`;
/// - with no root, standard output holds the oracle's pair as one that the records lack, the finding as `services.api.shop.domain.orders` and `services.api.shop.clients.http`, which the oracle lacks, then `unexplained`, and the exit is `1`.
#[test]
fn a_record_s_paths_are_read_under_the_roots_that_the_command_line_gives() {
    let files = files(&[[
        "services/api/shop/domain/orders.py",
        "services/api/shop/clients/http.py",
    ]]);
    let rooted = [
        "verdicts oracle.jsonl records.jsonl --root services/api",
        "verdicts oracle.jsonl records.jsonl --root . --root services/api",
        "verdicts oracle.jsonl records.jsonl --root services/api --root .",
    ];

    for words in rooted {
        let ran = ran(words, &files);
        assert_eq!(
            (ran.out, ran.exit),
            (vec![outcome("equal", 1, 1)], 0),
            "{words}"
        );
    }
    let bare = ran("verdicts oracle.jsonl records.jsonl", &files);
    assert_eq!(
        (bare.out, bare.exit),
        (
            vec![
                r#"unexplained: c1 no-clients: the oracle finds the breach ["shop.domain","shop.clients"], and the records do not."#.to_owned(),
                r#"unexplained: c1 no-clients: the records find the breach ["services.api.shop.domain.orders","services.api.shop.clients.http"], and the oracle does not."#.to_owned(),
                outcome("unexplained", 1, 1),
            ],
            1
        )
    );
}

/// An explanation's paths are read under the same roots as the record's, in whichever order the two options stand.
///
/// Scenario: the record finds a file of `services/api/shop/domain` that reaches the clients, and a file of `services/api/shop/web` that does, which stands under no pair of the oracle's; the explanation names the second finding by its two paths. The command runs with `--root services/api` before `--explained`, and after it.
///
/// Expected behavior:
/// - each run prints the explained extra under the names `shop.web.views` and `shop.clients.http`, then `explained superset`, and exits `0`.
#[test]
fn an_explanation_s_paths_are_read_under_the_same_roots_as_the_record_s() {
    let files = files(&[
        [
            "services/api/shop/domain/orders.py",
            "services/api/shop/clients/http.py",
        ],
        [
            "services/api/shop/web/views.py",
            "services/api/shop/clients/http.py",
        ],
    ]);
    let lines = [
        "verdicts oracle.jsonl records.jsonl --root services/api --explained why.jsonl",
        "verdicts oracle.jsonl records.jsonl --explained why.jsonl --root services/api",
    ];

    for words in lines {
        let ran = ran(words, &files);
        assert_eq!(
            (ran.out, ran.exit),
            (
                vec![
                    r#"explained: c1 no-clients ["shop.web.views","shop.clients.http"]: Another route."#.to_owned(),
                    outcome("explained superset", 1, 2),
                ],
                0
            ),
            "{words}"
        );
    }
}

/// A root that is no folder's path from the top, or that is given twice, and a record's path that no root holds, each give no outcome.
///
/// Scenario: the members are four command lines over one record whose finding names two files under `services/api`: `--root services//api`; `--root ..`; `--root services/api` twice; and `--root tools`, which holds neither file.
///
/// Expected behavior:
/// - each prints nothing on standard output and exits `2`;
/// - the first two name the root as no path of a folder from the top, the third as given twice, and the fourth names the record's first path as one that no root holds.
#[test]
fn a_root_that_is_refused_and_a_path_that_no_root_holds_give_no_outcome() {
    let files = files(&[[
        "services/api/shop/domain/orders.py",
        "services/api/shop/clients/http.py",
    ]]);
    let misshapen = |folder: &str| {
        format!(
            "error: The root `{folder}` is not the path of a folder from the codebase's top, nor `.` for the top itself."
        )
    };
    let members = [
        ("--root services//api", misshapen("services//api")),
        ("--root ..", misshapen("..")),
        (
            "--root services/api --root services/api",
            "error: The root `services/api` is given twice.".to_owned(),
        ),
        (
            "--root tools",
            "error: `records.jsonl`, line 1: The record names `services/api/shop/domain/orders.py`, which is not read as a module: no root of the codebase holds the path.".to_owned(),
        ),
    ];

    for (options, line) in members {
        let ran = ran(
            &format!("verdicts oracle.jsonl records.jsonl {options}"),
            &files,
        );
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (0, vec![line.clone()], 2),
            "{line}"
        );
    }
}
