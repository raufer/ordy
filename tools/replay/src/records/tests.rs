// SPDX-License-Identifier: MIT OR Apache-2.0
//! A made-up file of records, read; and a line that is no record, and a second record of a commit, refused at their lines.

use std::collections::{BTreeMap, BTreeSet};

use formats::Verdict;

use super::{module, read};
use crate::{Answer, Answers, Commit, Judged, Proof, Unread};

/// A made-up file of two records and a line that holds nothing: `c1` keeps a rule, and `c2` breaks it by two findings and does not judge a second rule.
const RECORDS: &str = concat!(
    r#"{"format_version":0,"producer":"importa 0.1.0","commit":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"kept"}],"findings":[]}"#,
    "\n\n",
    r#"{"format_version":0,"producer":"importa 0.1.0","commit":"c2","base":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"broken"},{"id":"custom","mode":"report","verdict":"not_judged"}],"findings":["#,
    r#"{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"app.a can now load app.client.","span":{"file":"app/a.py","line":3},"chain":[],"fingerprint":["app.a","app.client"]},"#,
    r#"{"code":"no-client","mode":"hold","verdict":"possibly_broken","state":"new","message":"app.b may load app.client.","span":{"file":"app/b.py","line":1},"chain":[],"fingerprint":["app.b","app.client"]}]}"#,
    "\n",
);

/// A file of records is read into each commit's answers: each rule's verdict, with the fingerprint of each of its findings.
///
/// Scenario: the made-up file of this module, whose two records stand on lines one and three with a line between them that holds nothing, is read.
///
/// Expected behavior:
/// - `c1` answers `no-client` kept, with no breach;
/// - `c2` answers `no-client` broken by the two fingerprints of its findings, and `custom` not judged.
#[test]
fn a_file_of_records_is_read_into_each_commit_s_answers() {
    let read = read(RECORDS);

    let judged = |verdict, pairs: &[[&str; 2]]| {
        let breaches = pairs
            .iter()
            .map(|pair| pair.map(str::to_owned).to_vec())
            .collect();
        Answer::Judged(Judged {
            verdict,
            breaches,
            proofs: BTreeMap::new(),
            acyclic: false,
        })
    };
    let expected: Answers = BTreeMap::from([
        (
            "c1".to_owned(),
            Commit::Answered(BTreeMap::from([(
                "no-client".to_owned(),
                judged(Verdict::Kept, &[]),
            )])),
        ),
        (
            "c2".to_owned(),
            Commit::Answered(BTreeMap::from([
                ("custom".to_owned(), judged(Verdict::NotJudged, &[])),
                (
                    "no-client".to_owned(),
                    judged(
                        Verdict::Broken,
                        &[["app.a", "app.client"], ["app.b", "app.client"]],
                    ),
                ),
            ])),
        ),
    ]);
    assert_eq!(read, Ok(expected));
}

/// A line that is no record of version 0, and a second record of a commit, are refused at their lines with the reader's words.
///
/// Scenario: the made-up file gains, after its two records, a third line that is a record of version 1; then, in place of that, a second record of `c1`; then a record whose finding names no rule.
///
/// Expected behavior:
/// - the record of version 1 is refused at line 4, with the record reader's sentence on its version;
/// - the second record of `c1` is refused at line 4 as a second record of the commit;
/// - the record that does not hold together is refused at line 4, with the statement that it fails.
#[test]
fn a_line_that_is_no_record_and_a_second_record_of_a_commit_are_refused_at_their_lines() {
    let first = RECORDS.lines().next().unwrap();
    let with = |line: &str| format!("{RECORDS}{line}\n");
    let unlisted = first.replace(r#""findings":[]"#, r#""findings":[{"code":"elsewhere","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{"file":"a.py","line":1},"chain":[],"fingerprint":[]}]"#).replace("\"c1\"", "\"c3\"");

    let (versioned, twice, apart) = (
        read(&with(
            &first.replace("\"format_version\":0", "\"format_version\":1"),
        )),
        read(&with(first)),
        read(&with(&unlisted)),
    );

    assert_eq!(
        versioned,
        Err(Unread::at(
            4,
            "The record states `format_version` 1, and this reader reads version 0. Read the record with a reader of its own version."
        ))
    );
    assert_eq!(
        twice,
        Err(Unread::at(4, "The commit `c1` has a second record."))
    );
    assert_eq!(
        apart,
        Err(Unread::at(
            4,
            "The record does not hold statement 6.2 of `docs/spec/record.md`, at `elsewhere`. Give the reader a record that holds together."
        ))
    );
}

/// Each name of a fingerprint is read as the module that it names, as 4.4 of the record page states.
///
/// Scenario: the members are nine names given to the mapping: a file, its stub, a package's `__init__.py` and its stub `__init__.pyi`, a unit's name, a file at the top, a name with no folder, a module's dotted name, and a dotted name that ends in `.py`; then a record whose finding names a unit and a file is read.
///
/// Expected behavior:
/// - `billing/client.py`, `billing/client.pyi`, `billing/client/__init__.py`, `billing/client/__init__.pyi` and `billing/client` each name `billing.client`, `ledger.py` names `ledger`, and `httpx` names itself;
/// - the dotted name `billing.client` names itself, and `billing.client.py`, which has the ending, is read as a path and names `billing.client`;
/// - the record's breach is read as the fingerprint `billing.ledger` and `billing.client`.
#[test]
fn each_name_of_a_fingerprint_is_read_as_the_module_that_it_names() {
    let names = [
        ("billing/client.py", "billing.client"),
        ("billing/client.pyi", "billing.client"),
        ("billing/client/__init__.py", "billing.client"),
        ("billing/client/__init__.pyi", "billing.client"),
        ("billing/client", "billing.client"),
        ("ledger.py", "ledger"),
        ("httpx", "httpx"),
        ("billing.client", "billing.client"),
        ("billing.client.py", "billing.client"),
    ];
    let record = KEPT_WITH_FINDING;

    let read = read(record).unwrap();

    for (name, named) in names {
        assert_eq!(module(name), named, "{name}");
    }
    let Some(Commit::Answered(rules)) = read.get("c1") else {
        panic!("the record of `c1` is read");
    };
    let expected = BTreeSet::from([vec![
        "billing.ledger".to_owned(),
        "billing.client".to_owned(),
    ]]);
    assert_eq!(
        rules.get("no-client"),
        Some(&Answer::Judged(Judged {
            verdict: Verdict::Broken,
            breaches: expected,
            proofs: BTreeMap::new(),
            acyclic: false
        }))
    );
}

/// A record whose one finding names a unit and a file by their paths.
const KEPT_WITH_FINDING: &str = r#"{"format_version":0,"producer":"importa 0.1.0","commit":"c1","rules":[{"id":"no-client","mode":"hold","verdict":"broken"}],"findings":[{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{"file":"billing/ledger/post.py","line":3},"chain":[],"fingerprint":["billing/ledger","billing/client.py"]}]}"#;

/// Two findings of one rule that name one pair of modules, as a file and its stub do, are read as one breach.
///
/// Scenario: a record whose broken rule has two findings, one naming `app/b` and `app/client.py`, the other `app/b` and `app/client.pyi`, each pair the modules `app.b` and `app.client`.
///
/// Expected behavior:
/// - the rule's answer at `c1` is broken by the one pair `app.b` and `app.client`.
#[test]
fn two_findings_that_name_one_pair_of_modules_are_read_as_one_breach() {
    let finding = |two: &str| {
        format!(
            r#"{{"code":"no-client","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{{"file":"app/b.py","line":1}},"chain":[],"fingerprint":["app/b","{two}"]}}"#
        )
    };
    let record = format!(
        r#"{{"format_version":0,"producer":"importa 0.1.0","commit":"c1","rules":[{{"id":"no-client","mode":"hold","verdict":"broken"}}],"findings":[{},{}]}}"#,
        finding("app/client.py"),
        finding("app/client.pyi")
    );

    let read = read(&record).unwrap();

    let one = BTreeSet::from([vec!["app.b".to_owned(), "app.client".to_owned()]]);
    let expected = Answer::Judged(Judged {
        verdict: Verdict::Broken,
        breaches: one,
        proofs: BTreeMap::new(),
        acyclic: false,
    });
    let Some(Commit::Answered(rules)) = read.get("c1") else {
        panic!("the record of `c1` is read");
    };
    assert_eq!(rules.get("no-client"), Some(&expected));
}

/// Returns a record of `c1` whose rule `no-clients` is broken by one finding for each member of `findings`: its two names, and each hop of its chain as the file that the hop goes from and the file that it goes to.
fn chained(findings: &[([&str; 2], &[[&str; 2]])]) -> String {
    let findings: Vec<String> = findings
        .iter()
        .map(|([member, reached], hops)| {
            let chain: Vec<String> = hops
                .iter()
                .map(|[file, imports]| {
                    format!(r#"{{"file":"{file}","line":1,"imports":"{imports}","edge":"certain"}}"#)
                })
                .collect();
            format!(
                r#"{{"code":"no-clients","mode":"hold","verdict":"broken","state":"new","message":"m.","span":{{"file":"a.py","line":1}},"chain":[{}],"fingerprint":["{member}","{reached}"]}}"#,
                chain.join(",")
            )
        })
        .collect();
    format!(
        r#"{{"format_version":0,"producer":"importa 0.1.0","commit":"c1","rules":[{{"id":"no-clients","mode":"hold","verdict":"broken"}}],"findings":[{}]}}"#,
        findings.join(",")
    )
}

/// Returns the record of ten findings that the test of a finding's chain reads, one for each form of a chain, the last two of one pair of modules.
fn every_form_of_a_chain() -> String {
    chained(&[
        (
            ["shop/domain/a.py", "shop/clients/a.py"],
            &[["shop/domain/a.py", "shop/clients/a.py"]],
        ),
        (
            ["shop/domain", "shop/clients/b.py"],
            &[["shop/domain/b.py", "shop/clients/b.py"]],
        ),
        (
            ["shop/domain/c.py", "shop/clients/c.py"],
            &[
                ["shop/domain/c.py", "shop/util.pyi"],
                ["shop/util.py", "shop/wire.py"],
                ["shop/wire.py", "shop/clients/c.py"],
            ],
        ),
        (
            ["shop/domain/d.py", "shop/clients/d.py"],
            &[
                ["shop/domain/d.py", "shop/util.py"],
                ["shop/wire.py", "shop/clients/d.py"],
            ],
        ),
        (
            ["shop/domain/e.py", "shop/clients/e.py"],
            &[["shop/web/e.py", "shop/clients/e.py"]],
        ),
        (
            ["shop/domain", "shop/clients/f.py"],
            &[["shop/domain2/a.py", "shop/clients/f.py"]],
        ),
        (
            ["shop/domain/g.py", "shop/clients/g.py"],
            &[["shop/domain/g.py", "shop/clients/other.py"]],
        ),
        (["shop/domain/h.py", "shop/clients/h.py"], &[]),
        (
            ["shop/domain/i.py", "shop/clients/i.py"],
            &[["shop/domain/i.py", "shop/clients/i.py"]],
        ),
        (
            ["shop/domain/i.py", "shop/clients/i.pyi"],
            &[
                ["shop/domain/i.py", "shop/util.py"],
                ["shop/util.py", "shop/clients/i.pyi"],
            ],
        ),
    ])
}

/// A finding's chain is read as the proof that it is: a direct import for one valid hop, a chain by its length for more, hops that are no chain, or no proof for no hop.
///
/// Scenario: the members are nine findings of one record, each of another pair of names: one hop between the finding's two files; one hop from a file of the unit that the finding names first; three hops that join, the second going to a stub and the third from its file; two hops that do not join; one hop from a file outside the finding's first name; one hop from `shop/domain2/a.py` where the first name is `shop/domain`; one hop that does not end at the finding's second name; no hop; and two findings of one pair of modules, a file and its stub, the first with one hop and the second with two.
///
/// Expected behavior:
/// - the first two are the direct imports of the hop's two modules, the second from the file `shop.domain.b` and not from the unit;
/// - the third is a chain of 3 imports;
/// - the next four are hops that are no chain;
/// - the finding with no hop has no proof;
/// - the pair of modules that two findings name has both proofs, a direct import and a chain of 2.
#[test]
fn a_finding_s_chain_is_read_as_the_proof_that_it_is() {
    let record = every_form_of_a_chain();

    let read = read(&record).unwrap();

    let print = |pair: [&str; 2]| pair.map(str::to_owned).to_vec();
    let Some(Commit::Answered(rules)) = read.get("c1") else {
        panic!("the record of `c1` is read");
    };
    let Some(Answer::Judged(judged)) = rules.get("no-clients") else {
        panic!("the rule of `c1` is read");
    };
    let proofs = |pair: [&str; 2]| judged.proofs.get(&print(pair)).cloned().unwrap_or_default();
    let direct = |pair: [&str; 2]| BTreeSet::from([Proof::Direct(print(pair))]);
    assert_eq!(
        proofs(["shop.domain.a", "shop.clients.a"]),
        direct(["shop.domain.a", "shop.clients.a"])
    );
    assert_eq!(
        proofs(["shop.domain", "shop.clients.b"]),
        direct(["shop.domain.b", "shop.clients.b"])
    );
    assert_eq!(
        proofs(["shop.domain.c", "shop.clients.c"]),
        BTreeSet::from([Proof::Chain(3)])
    );
    for broken in [
        ["shop.domain.d", "shop.clients.d"],
        ["shop.domain.e", "shop.clients.e"],
        ["shop.domain", "shop.clients.f"],
        ["shop.domain.g", "shop.clients.g"],
    ] {
        assert_eq!(
            proofs(broken),
            BTreeSet::from([Proof::Broken]),
            "{broken:?}"
        );
    }
    assert_eq!(proofs(["shop.domain.h", "shop.clients.h"]), BTreeSet::new());
    assert_eq!(
        proofs(["shop.domain.i", "shop.clients.i"]),
        BTreeSet::from([
            Proof::Direct(print(["shop.domain.i", "shop.clients.i"])),
            Proof::Chain(2)
        ])
    );
}
