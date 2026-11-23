// SPDX-License-Identifier: MIT OR Apache-2.0
//! A made-up file of import-linter's verdicts, read; and each way in which a file is not of the format, refused at its line.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::read;
use crate::{Answer, Answers, Commit, Judged, Proof, Unread};

/// A made-up file of import-linter's verdicts, with every field that the oracle writes: two commits, the first with two contracts kept, the second with a broken one of two breaching pairs, one that import-linter does not judge and one whose options are invalid; and a third commit at which the oracle failed.
const VERDICTS: &str = r#"{"format": "import-linter.verdicts", "version": 1, "seed": "0", "set": "history", "commits": 3, "lines": 8}
{"checkout_seconds": 0.1, "commit": "c1", "error": null, "exit": 0, "graph_seconds": 0.1, "imports": 10, "kind": "commit", "modules": 5, "path_mismatch": [], "process_exit": 0, "process_seconds": 0.5, "seconds": 0.1, "seed": "0", "stops_at": null, "verdicts": {"kept": 2}}
{"breaches": [], "commit": "c1", "id": "layers", "ignored": 1, "kind": "contract", "message": null, "name": "Layers", "seconds": 0.01, "type": "layers", "undeclared": [], "verdict": "kept", "warnings": []}
{"breaches": [], "commit": "c1", "id": "no-client", "ignored": 0, "kind": "contract", "message": null, "name": "No client", "seconds": 0.01, "type": "forbidden", "undeclared": [], "verdict": "kept", "warnings": []}
{"checkout_seconds": 0.1, "commit": "c2", "error": null, "exit": 1, "graph_seconds": 0.1, "imports": 12, "kind": "commit", "modules": 5, "path_mismatch": [], "process_exit": 0, "process_seconds": 0.5, "seconds": 0.1, "seed": "0", "stops_at": "odd", "verdicts": {"broken": 1, "invalid": 1, "not_judged": 1}}
{"breaches": [{"chains": [{"firsts": [], "lasts": [], "links": [["app.a", "app.m", [3]], ["app.m", "app.client", [7]]]}], "direct": [], "imported": "app.client", "importer": "app.a"}, {"chains": [], "direct": [["app.b", "app.client", [1, 4]]], "imported": "app.client", "importer": "app.b"}], "commit": "c2", "id": "no-client", "ignored": 0, "kind": "contract", "message": null, "name": "No client", "seconds": 0.01, "type": "forbidden", "undeclared": [], "verdict": "broken", "warnings": []}
{"breaches": [], "commit": "c2", "id": "custom", "ignored": 0, "kind": "contract", "message": null, "name": "Custom", "seconds": 0.0, "type": "mine.Custom", "undeclared": [], "verdict": "not_judged", "warnings": []}
{"breaches": [], "commit": "c2", "id": "odd", "ignored": 0, "kind": "contract", "message": "{'layers': ['Missing data.']}", "name": "Odd", "seconds": 0.0, "type": "layers", "undeclared": [], "verdict": "invalid", "warnings": []}
{"checkout_seconds": 0.1, "commit": "c3", "error": "ImportError: no root", "kind": "commit", "path_mismatch": [], "process_exit": 0, "process_seconds": 0.5, "seconds": 0.1, "seed": "0", "stops_at": null}
"#;

/// Returns the fingerprint of the two names `pair`.
fn print(pair: [&str; 2]) -> Vec<String> {
    pair.map(str::to_owned).to_vec()
}

/// Returns a rule's answer of `verdict`, with each pair of `pairs` as a breach that lists no proof.
fn judged(verdict: Verdict, pairs: &[[&str; 2]]) -> Answer {
    proved(
        verdict,
        &pairs.iter().map(|pair| (*pair, vec![])).collect::<Vec<_>>(),
    )
}

/// Returns a rule's answer of `verdict`, with each pair of `pairs` as a breach, and the proofs listed for it.
fn proved(verdict: Verdict, pairs: &[([&str; 2], Vec<Proof>)]) -> Answer {
    Answer::Judged(Judged {
        verdict,
        breaches: pairs.iter().map(|(pair, _)| print(*pair)).collect(),
        proofs: pairs
            .iter()
            .filter(|(_, proofs)| !proofs.is_empty())
            .map(|(pair, proofs)| (print(*pair), proofs.iter().cloned().collect()))
            .collect(),
        units: BTreeSet::new(),
        acyclic: false,
    })
}

/// Returns a file whose header says that `commits` commits and `lines` lines follow it, and then holds the lines of `rest`.
fn counted(commits: u64, lines: usize, rest: &[String]) -> String {
    let header = format!(
        r#"{{"format": "import-linter.verdicts", "version": 1, "commits": {commits}, "lines": {lines}}}"#
    );
    [vec![header], rest.to_vec()].concat().join("\n")
}

/// Returns a file whose header counts `commits` commits and the lines of `rest`, which follow it.
fn headed(commits: u64, rest: &[String]) -> String {
    counted(commits, rest.len(), rest)
}

/// A file of the oracle's shape is read into each commit's answers, each contract's verdict read as the record's and each breaching pair as a fingerprint.
///
/// Scenario: the made-up file of this module, with every field that the oracle writes, is read.
///
/// Expected behavior:
/// - `c1` answers two rules, both kept;
/// - `c2` answers `no-client` broken with the two pairs `app.a` to `app.client`, proved by a chain of 2 imports, and `app.b` to `app.client`, proved by the direct import of `app.client` in `app.b`, `custom` not judged and `odd`, whose options are invalid, not judged;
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
            proved(
                Verdict::Broken,
                &[
                    (["app.a", "app.client"], vec![Proof::Chain(2)]),
                    (
                        ["app.b", "app.client"],
                        vec![Proof::Direct(print(["app.b", "app.client"]))],
                    ),
                ],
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
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 2, "lines": 3}"#,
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
/// Scenario: the members are sixteen files, each with one fault, and each but the first three under a header that counts the commits and the lines that the file holds: no line at all; a header of another format; a header of version 2; a line that is not JSON; a line that is a list; a line of another kind; a contract before its commit; a contract given twice; a commit given twice; a kept contract that lists a breach; a commit that counts three contracts with two that follow; a verdict that the format does not give; a contract with no list of breaches; a contract with no type; a commit whose counts add up past the largest whole number; and a contract of a commit at which the oracle failed.
///
/// Expected behavior:
/// - each is refused at its line, with the sentence that says what is wrong there.
#[test]
fn a_file_that_is_not_of_the_format_is_refused_at_its_line() {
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
    let not_of_the_format = "The first line is not the header of `import-linter.verdicts` at version 1, so the file is not a file of import-linter's verdicts that this reader reads.";
    let faults: [(String, Unread); 16] = [
        (String::new(), Unread::at(1, "The file holds no line, and so no header.")),
        (r#"{"format": "import-linter.commits", "version": 1}"#.to_owned(), Unread::at(1, not_of_the_format)),
        (r#"{"format": "import-linter.verdicts", "version": 2}"#.to_owned(), Unread::at(1, not_of_the_format)),
        (headed(0, &["nope".to_owned()]), Unread::at(2, "The line is not JSON: expected ident at line 1 column 2.")),
        (headed(0, &["[1]".to_owned()]), Unread::at(2, "The line is not a JSON object.")),
        (headed(0, &[r#"{"kind": "diff"}"#.to_owned()]), Unread::at(2, "`kind` is neither `commit` nor `contract`.")),
        (headed(0, &[contract("c1", "a")]), Unread::at(2, "The contract names the commit `c1`, which no line above answers for.")),
        (headed(1, &[commit("c1", 2), contract("c1", "a"), contract("c1", "a")]), Unread::at(4, "The contract `a` has a second line for the commit `c1`.")),
        (headed(2, &[commit("c1", 0), commit("c1", 0)]), Unread::at(3, "The commit `c1` has a second line.")),
        (
            headed(1, &[commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "type": "forbidden", "verdict": "kept", "breaches": [{"importer": "x", "imported": "y"}]}"#.to_owned()]),
            Unread::at(3, "The contract is kept, and its line lists a breach."),
        ),
        (headed(1, &[commit("c1", 3), contract("c1", "a"), contract("c1", "b")]), Unread::at(2, "The commit `c1` counts 3 contracts, and the file holds 2 for it.")),
        (
            headed(1, &[commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "verdict": "held", "breaches": []}"#.to_owned()]),
            Unread::at(3, "`verdict` is `held`, which no line of the format gives."),
        ),
        (
            headed(1, &[commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "verdict": "kept"}"#.to_owned()]),
            Unread::at(3, "`breaches` is not a list."),
        ),
        (
            headed(1, &[commit("c1", 1), r#"{"kind": "contract", "commit": "c1", "id": "a", "verdict": "kept", "breaches": []}"#.to_owned()]),
            Unread::at(3, "`type` is not a text that is not empty."),
        ),
        (
            headed(1, &[r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"kept": 18446744073709551615, "broken": 1}}"#.to_owned()]),
            Unread::at(2, "The counts of `verdicts` add up past the largest whole number that a count holds."),
        ),
        (
            headed(1, &[r#"{"kind": "commit", "commit": "c1", "error": "boom"}"#.to_owned(), contract("c1", "a")]),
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
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 1, "lines": 3}"#,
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
                proofs: BTreeMap::new(),
                units: BTreeSet::new(),
                acyclic: true,
            }),
        ),
        (
            "forbid".to_owned(),
            Answer::Judged(Judged {
                verdict: Verdict::Broken,
                breaches: pair("app.b", "app.a"),
                proofs: BTreeMap::new(),
                units: BTreeSet::new(),
                acyclic: false,
            }),
        ),
    ]);
    assert_eq!(read.get("c1"), Some(&Commit::Answered(expected)));
}

/// Returns the lines of a commit `c1` with one broken contract `no-clients` of the type `forbidden`, whose breaches are `breaches`, each a JSON object.
fn broken(breaches: &str) -> Vec<String> {
    vec![
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"broken": 1}}"#
            .to_owned(),
        format!(
            r#"{{"kind": "contract", "commit": "c1", "id": "no-clients", "type": "forbidden", "verdict": "broken", "breaches": [{breaches}]}}"#
        ),
    ]
}

/// A file holds exactly the commits and the lines that its header counts, or it is refused at its header.
///
/// Scenario: the members are nine files of one kept commit `c1` and its one contract, two lines after the header: the header counts 1 commit and 2 lines, which the file holds; then it counts 2 commits, 0 commits, 3 lines and 1 line; then it gives no `commits`, no `lines`, `lines` as a text, and `commits` as `1.0`.
///
/// Expected behavior:
/// - the file whose header counts what it holds is read, with its one commit;
/// - each of the four whose header counts another number of commits or of lines is refused at line 1, with both numbers counted and both held;
/// - each of the four whose header does not give both as whole numbers is refused at line 1, as one that does not say how much the file holds.
#[test]
fn a_file_holds_the_commits_and_the_lines_that_its_header_counts_or_is_refused() {
    let rest = [
        r#"{"kind": "commit", "commit": "c1", "error": null, "verdicts": {"kept": 1}}"#.to_owned(),
        r#"{"kind": "contract", "commit": "c1", "id": "a", "type": "forbidden", "verdict": "kept", "breaches": []}"#.to_owned(),
    ];
    let with = |header: &str| [vec![header.to_owned()], rest.to_vec()].concat().join("\n");
    let unsaid = "The header does not say how much the file holds: `commits` and `lines` are each a whole number.";
    let cut = [(2, 2), (0, 2), (1, 3), (1, 1)];
    let silent = [
        r#"{"format": "import-linter.verdicts", "version": 1, "lines": 2}"#,
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 1}"#,
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 1, "lines": "2"}"#,
        r#"{"format": "import-linter.verdicts", "version": 1, "commits": 1.0, "lines": 2}"#,
    ];

    let whole = read(&counted(1, 2, &rest));

    assert_eq!(whole.map(|answers| answers.len()), Ok(1));
    for (commits, lines) in cut {
        let refused = format!(
            "The header counts {commits} commits and {lines} lines after it, and the file holds 1 commits and 2 lines after it, so the file is not whole."
        );
        assert_eq!(
            read(&counted(commits, lines, &rest)),
            Err(Unread::at(1, refused.clone())),
            "{refused}"
        );
    }
    for header in silent {
        assert_eq!(read(&with(header)), Err(Unread::at(1, unsaid)), "{header}");
    }
}

/// The proofs that a pair lists are read as its direct imports and the lengths of its chains, and none is read of an acyclic pair.
///
/// Scenario: a file holds one commit with two broken contracts. `no-clients`, of the type `forbidden`, is broken by `shop.domain` to `shop.clients`, which lists one direct import, a chain of one import, and a chain of three imports with a further first and a further last import; and by `shop.web` to `shop.clients`, which lists no proof. `cycles`, of the type `acyclic_siblings`, is broken by `shop.b` and `shop.a`, and lists a direct import and a `chains` that is no list.
///
/// Expected behavior:
/// - the pair of `shop.domain` and `shop.clients` is proved by the two direct imports, each by its two modules, and by a chain of 3 imports, with nothing of the chain's modules, of `firsts` or of `lasts`;
/// - the pair of `shop.web` and `shop.clients` has no proof;
/// - the acyclic pair is `shop.a` then `shop.b`, with no proof read.
#[test]
fn the_proofs_of_a_pair_are_read_as_direct_imports_and_chain_lengths_and_none_of_an_acyclic_pair() {
    let listed = concat!(
        r#"{"importer": "shop.domain", "imported": "shop.clients", "#,
        r#""direct": [["shop.domain.orders", "shop.clients.http", [4, 9]]], "#,
        r#""chains": [{"links": [["shop.domain.tax", "shop.clients.soap", [2]]], "firsts": [], "lasts": []}, "#,
        r#"{"links": [["shop.domain.prices", "shop.util", [2]], ["shop.util", "shop.wire", [5]], ["shop.wire", "shop.clients.grpc", [7]]], "#,
        r#""firsts": [["shop.domain.stock", "shop.util", [3]]], "lasts": [["shop.wire", "shop.clients.http", [8]]]}]}, "#,
        r#"{"importer": "shop.web", "imported": "shop.clients"}"#,
    );
    let cycles = r#"{"kind": "contract", "commit": "c1", "id": "cycles", "type": "acyclic_siblings", "verdict": "broken", "breaches": [{"importer": "shop.b", "imported": "shop.a", "direct": [["shop.b.x", "shop.a.y", []]], "chains": "none"}]}"#;
    let mut rest = broken(listed);
    rest[0] = rest[0].replace(r#""broken": 1"#, r#""broken": 2"#);
    rest.push(cycles.to_owned());

    let read = read(&headed(1, &rest)).unwrap();

    let expected = BTreeMap::from([
        (
            "cycles".to_owned(),
            Answer::Judged(Judged {
                verdict: Verdict::Broken,
                breaches: BTreeSet::from([print(["shop.a", "shop.b"])]),
                proofs: BTreeMap::new(),
                units: BTreeSet::new(),
                acyclic: true,
            }),
        ),
        (
            "no-clients".to_owned(),
            proved(
                Verdict::Broken,
                &[
                    (
                        ["shop.domain", "shop.clients"],
                        vec![
                            Proof::Direct(print(["shop.domain.orders", "shop.clients.http"])),
                            Proof::Direct(print(["shop.domain.tax", "shop.clients.soap"])),
                            Proof::Chain(3),
                        ],
                    ),
                    (["shop.web", "shop.clients"], vec![]),
                ],
            ),
        ),
    ]);
    assert_eq!(read.get("c1"), Some(&Commit::Answered(expected)));
}

/// A proof that is not in the format's form, whose imports do not join, or that does not run under its pair, is refused at its line.
///
/// Scenario: the members are eleven files, each one commit whose contract `no-clients` is broken by `shop.domain` to `shop.clients` with one fault in the proofs that the pair lists: `direct` that is an object; an import of `direct` that is a text; one that holds one module; one whose second module is empty; `chains` that is an object; a chain that is a list; a chain with no `links`; a chain whose `links` is empty; a chain whose second import does not stand in the module that the first names; a direct import that stands in `shop.web.views`, outside the pair's first module; and a chain that ends in `shop.clients2.http`, which is not beneath the pair's second.
///
/// Expected behavior:
/// - each is refused at line 3, the contract's, with the sentence that says what is wrong there.
#[test]
fn a_proof_that_is_not_in_the_format_s_form_or_not_under_its_pair_is_refused_at_its_line() {
    let imports = |key: &str| {
        format!(
            "`{key}` is not a list of imports, each a list that opens with the module that imports and the module imported."
        )
    };
    let chains = "`chains` is not a list of chains, each an object.".to_owned();
    let faults: [(&str, String); 11] = [
        (r#""direct": {}"#, imports("direct")),
        (r#""direct": ["shop.domain.orders"]"#, imports("direct")),
        (r#""direct": [["shop.domain.orders"]]"#, imports("direct")),
        (r#""direct": [["shop.domain.orders", ""]]"#, imports("direct")),
        (r#""chains": {}"#, chains.clone()),
        (r#""chains": [[]]"#, chains),
        (r#""chains": [{}]"#, "A chain holds no import in `links`.".to_owned()),
        (r#""chains": [{"links": []}]"#, "A chain holds no import in `links`.".to_owned()),
        (
            r#""chains": [{"links": [["shop.domain.orders", "shop.util", [1]], ["shop.wire", "shop.clients.http", [2]]]}]"#,
            "A chain does not join: one import names `shop.util`, and the next stands in `shop.wire`.".to_owned(),
        ),
        (
            r#""direct": [["shop.web.views", "shop.clients.http", [1]]]"#,
            r#"A proof of the breach ["shop.domain","shop.clients"] runs between ["shop.web.views","shop.clients.http"], which do not stand under the pair that it proves."#.to_owned(),
        ),
        (
            r#""chains": [{"links": [["shop.domain.orders", "shop.util", [1]], ["shop.util", "shop.clients2.http", [2]]]}]"#,
            r#"A proof of the breach ["shop.domain","shop.clients"] runs between ["shop.domain.orders","shop.clients2.http"], which do not stand under the pair that it proves."#.to_owned(),
        ),
    ];

    for (proofs, refused) in faults {
        let breach =
            format!(r#"{{"importer": "shop.domain", "imported": "shop.clients", {proofs}}}"#);
        let text = headed(1, &broken(&breach));
        assert_eq!(
            read(&text),
            Err(Unread::at(3, refused.clone())),
            "{refused}"
        );
    }
}
