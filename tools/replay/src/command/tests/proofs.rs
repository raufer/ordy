// SPDX-License-Identifier: MIT OR Apache-2.0
//! The command end to end on made-up files whose oracle lists proofs: the direct imports held as a set both ways where each member is a file, no outcome where a member is a unit, a chain that is no chain, and the shortest proof of a pair as long on both sides.

use super::given::{Finding, compared, oracle, outcome, record};

/// The oracle's pair of `shop.domain` and `shop.clients`, proved by two direct imports: of `shop.clients.http` in `shop.domain.orders`, and of `shop.clients.soap` in `shop.domain.prices`.
const TWO_IMPORTS: &str = r#"{"importer": "shop.domain", "imported": "shop.clients", "direct": [["shop.domain.orders", "shop.clients.http", [3]], ["shop.domain.prices", "shop.clients.soap", [8, 9]]], "chains": []}"#;

/// The oracle's pair of `shop.domain` and `shop.clients`, proved by one chain of three imports and no direct import.
const ONE_CHAIN: &str = r#"{"importer": "shop.domain", "imported": "shop.clients", "direct": [], "chains": [{"links": [["shop.domain.prices", "shop.util", [2]], ["shop.util", "shop.wire", [5]], ["shop.wire", "shop.clients.grpc", [7]]], "firsts": [], "lasts": []}]}"#;

/// A comparison of one record: the record, the explanations when given, the lines that standard output holds, and the exit.
type Member<'a> = (String, Option<&'a str>, Vec<String>, u8);

/// A finding with its hops owned: its two names, and each hop's two files.
type Routed = ([&'static str; 2], Vec<[&'static str; 2]>);

/// The finding of `shop/domain/orders.py` and `shop/clients/http.py`, proved by the one hop between them.
const ORDERS: Finding<'static> = (
    ["shop/domain/orders.py", "shop/clients/http.py"],
    &[["shop/domain/orders.py", "shop/clients/http.py"]],
);

/// The finding of `shop/domain/prices.py` and `shop/clients/soap.py`, proved by the one hop between them.
const PRICES: Finding<'static> = (
    ["shop/domain/prices.py", "shop/clients/soap.py"],
    &[["shop/domain/prices.py", "shop/clients/soap.py"]],
);

/// Returns a file that explains the breach `fingerprint` of `no-clients`, a JSON list of two names.
fn explains(fingerprint: &str) -> String {
    format!(r#"{{"rule": "no-clients", "fingerprint": {fingerprint}, "reason": "Another route."}}"#)
}

/// The direct imports that the two sides list are the same set when each import of the oracle's is the one hop of a finding whose member is that file, or its stub.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by two direct imports; the record finds each as a finding of one hop, the first named by its two files, and the second by the stub `shop/domain/prices.pyi` and the file reached, with the hop from `shop/domain/prices.py`.
///
/// Expected behavior:
/// - standard output holds one line, `equal`, with 1 breach of the oracle against 2 findings of the records: a stub's path is a file's;
/// - the exit is `0`.
#[test]
fn the_direct_imports_are_the_same_when_each_is_the_one_hop_of_a_finding_of_its_file() {
    let by_stub: Finding<'_> = (["shop/domain/prices.pyi", "shop/clients/soap.py"], PRICES.1);

    let ran = compared(
        &oracle("forbidden", &[TWO_IMPORTS]),
        &record(&[ORDERS, by_stub]),
        None,
    );

    assert_eq!(ran.out, [outcome("equal", 1, 2)]);
    assert_eq!(ran.exit, 0);
}

/// A rule whose finding names its member by a unit's name gives no outcome where the oracle lists direct imports of the rule: one chain cannot carry every direct import of the unit's files.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by two direct imports, of `shop.clients.http` in `shop.domain.orders` and of `shop.clients.soap` in `shop.domain.prices`. The members are two records, each of one rule: one finding of the unit `shop/domain` and `shop/clients/http.py`, whose one hop goes from `shop/domain/orders.py`; and that finding beside a finding of the file `shop/domain/prices.py` and `shop/clients/soap.py`, proved by its one hop.
///
/// Expected behavior:
/// - each prints nothing on standard output, and on standard error the one line that names the records at `c1` on `no-clients` and says that direct imports are compared only where each member is a file;
/// - each exits `2`.
#[test]
fn a_rule_whose_member_is_a_unit_gives_no_outcome_where_the_oracle_lists_direct_imports() {
    let by_unit: Finding<'_> = (["shop/domain", "shop/clients/http.py"], ORDERS.1);
    let said = oracle("forbidden", &[TWO_IMPORTS]);

    for found in [record(&[by_unit]), record(&[by_unit, PRICES])] {
        let ran = compared(&said, &found, None);
        assert_eq!(
            (ran.out.len(), ran.err, ran.exit),
            (
                0,
                vec!["error: the records failed at c1 on no-clients: a finding names its member by a unit's name, and the oracle lists direct imports of the rule: one chain for each breach cannot carry every direct import of a unit's files, so the direct imports are compared only where each member is a file, as 8.22 of `docs/spec/record.md` states".to_owned()],
                2
            ),
            "{found}"
        );
    }
}

/// A unit's finding gives no outcome at whichever commit the oracle lists a direct import of its rule, and under whichever pair of the rule.
///
/// Scenario: at `c1` the oracle breaks `no-clients` by the pair of `shop.domain` and `shop.clients` and lists no proof, and the record's one finding is a file's, with no chain. At `c2` it breaks the rule by that pair, proved by a chain of three imports, and by the pair of `shop.web` and `shop.clients`, proved by one direct import; the record there finds the unit `shop/web` and `shop/clients/http.py`, by one hop from `shop/web/views.py`.
///
/// Expected behavior:
/// - standard output holds nothing, and standard error the one line that names the records at `c2` on `no-clients`;
/// - the exit is `2`.
#[test]
fn a_unit_s_finding_gives_no_outcome_at_a_later_commit_and_for_a_direct_import_of_another_pair() {
    let web = r#"{"importer": "shop.web", "imported": "shop.clients", "direct": [["shop.web.views", "shop.clients.http", [2]]]}"#;
    let bare = r#"{"importer": "shop.domain", "imported": "shop.clients"}"#;
    let later = |text: String| text.replace("c1", "c2");
    let said = format!(
        "{}{}",
        oracle("forbidden", &[bare]).replacen(
            r#""commits": 1, "lines": 2"#,
            r#""commits": 2, "lines": 4"#,
            1
        ),
        later(oracle("forbidden", &[ONE_CHAIN, web]))
            .split_once('\n')
            .unwrap()
            .1
    );
    let by_unit: Finding<'_> = (
        ["shop/web", "shop/clients/http.py"],
        &[["shop/web/views.py", "shop/clients/http.py"]],
    );
    let found = format!(
        "{}\n{}",
        record(&[(ORDERS.0, &[])]),
        later(record(&[by_unit]))
    );

    let ran = compared(&said, &found, None);

    assert_eq!(
        (ran.out.len(), ran.err, ran.exit),
        (
            0,
            vec!["error: the records failed at c2 on no-clients: a finding names its member by a unit's name, and the oracle lists direct imports of the rule: one chain for each breach cannot carry every direct import of a unit's files, so the direct imports are compared only where each member is a file, as 8.22 of `docs/spec/record.md` states".to_owned()],
            2
        )
    );
}

/// A direct import that the oracle does not list is an extra at its finding, whose names an explanation gives, and never at the import's own two modules.
///
/// Scenario: the oracle breaks `no-clients` by the pair of `shop.domain` and `shop.clients` and lists no proof; the record's one finding names the unit `shop/domain` and `shop/clients/soap.py`, and its one hop goes from the file `shop/domain/prices.py`; the command runs with an explanation of the finding's two names, and with an explanation of the import's two modules.
///
/// Expected behavior:
/// - with the finding explained, standard output holds the explained extra under the finding's names, `shop.domain` and `shop.clients.soap`, then `explained superset`, and the exit is `0`;
/// - with the import explained, it holds the finding as proved by one import that the oracle does not list, then the explanation as one that covers nothing, then `unexplained`, and the exit is `1`.
#[test]
fn an_unlisted_direct_import_is_an_extra_at_its_finding_and_not_at_the_import() {
    let by_unit: Finding<'_> = (["shop/domain", "shop/clients/soap.py"], PRICES.1);
    let said = oracle(
        "forbidden",
        &[r#"{"importer": "shop.domain", "imported": "shop.clients"}"#],
    );
    let found = record(&[by_unit]);

    let (of_finding, of_import) = (
        compared(
            &said,
            &found,
            Some(&explains(r#"["shop/domain", "shop/clients/soap.py"]"#)),
        ),
        compared(
            &said,
            &found,
            Some(&explains(r#"["shop.domain.prices", "shop.clients.soap"]"#)),
        ),
    );

    assert_eq!(
        (of_finding.out, of_finding.exit),
        (
            vec![
                r#"explained: c1 no-clients ["shop.domain","shop.clients.soap"]: Another route."#
                    .to_owned(),
                outcome("explained superset", 1, 1),
            ],
            0
        )
    );
    assert_eq!(
        (of_import.out, of_import.exit),
        (
            vec![
                r#"unexplained: c1 no-clients: the records' finding ["shop.domain","shop.clients.soap"] is proved by the one import ["shop.domain.prices","shop.clients.soap"], which the oracle does not list."#.to_owned(),
                r#"unexplained: the explanation of no-clients ["shop.domain.prices","shop.clients.soap"] covers nothing that the records find beyond the oracle."#.to_owned(),
                outcome("unexplained", 1, 1),
            ],
            1
        )
    );
}

/// A direct import of the oracle's that no finding has as its one hop is a proof that the records lack, which no explanation covers.
///
/// Scenario: the oracle proves the pair by two direct imports; the record finds the first by its one hop, and the second, `shop/domain/prices.py` to `shop/clients/soap.py`, by a chain of two hops through `shop/util.py`; the command runs with no explanation, and with an explanation of the second finding.
///
/// Expected behavior:
/// - with none, standard output holds the import of `shop.clients.soap` in `shop.domain.prices` as one that no finding has as its chain, then `unexplained`, and the exit is `1`;
/// - with the explanation, it holds the same line, then the explanation as one that names where the records say less, then `unexplained`, and the exit is `1`.
#[test]
fn a_direct_import_of_the_oracle_s_that_no_finding_has_as_its_one_hop_is_lacked() {
    let through: Finding<'_> = (
        PRICES.0,
        &[
            ["shop/domain/prices.py", "shop/util.py"],
            ["shop/util.py", "shop/clients/soap.py"],
        ],
    );
    let said = oracle("forbidden", &[TWO_IMPORTS]);
    let found = record(&[ORDERS, through]);

    let (bare, explained) = (
        compared(&said, &found, None),
        compared(
            &said,
            &found,
            Some(&explains(r#"["shop.domain.prices", "shop.clients.soap"]"#)),
        ),
    );

    let lacked = r#"unexplained: c1 no-clients: the oracle proves the breach ["shop.domain","shop.clients"] by the import ["shop.domain.prices","shop.clients.soap"], and no finding of the records has that one import as its chain."#;
    assert_eq!(
        (bare.out, bare.exit),
        (vec![lacked.to_owned(), outcome("unexplained", 1, 2)], 1)
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                lacked.to_owned(),
                r#"unexplained: the explanation of no-clients ["shop.domain.prices","shop.clients.soap"] names where the records say less than the oracle, which no explanation covers."#.to_owned(),
                outcome("unexplained", 1, 2),
            ],
            1
        )
    );
}

/// A direct import of a finding under a pair that the oracle does not list is an extra, unexplained alone and an explained superset with an explanation of the finding.
///
/// Scenario: the oracle proves the pair by two direct imports; the record finds both, and a third finding of one hop, `shop/domain/tax.py` to `shop/clients/http.py`; the command runs with no explanation, and with an explanation of the third finding.
///
/// Expected behavior:
/// - with none, standard output holds the third finding as proved by one import that the oracle does not list, then `unexplained` with 1 breach against 3 findings, and the exit is `1`;
/// - with the explanation, it holds the explained extra, then `explained superset`, and the exit is `0`.
#[test]
fn a_direct_import_that_the_oracle_does_not_list_is_an_extra_that_an_explanation_covers() {
    let tax: Finding<'_> = (
        ["shop/domain/tax.py", "shop/clients/http.py"],
        &[["shop/domain/tax.py", "shop/clients/http.py"]],
    );
    let said = oracle("forbidden", &[TWO_IMPORTS]);
    let found = record(&[ORDERS, PRICES, tax]);

    let (bare, explained) = (
        compared(&said, &found, None),
        compared(
            &said,
            &found,
            Some(&explains(r#"["shop.domain.tax", "shop.clients.http"]"#)),
        ),
    );

    assert_eq!(
        (bare.out, bare.exit),
        (
            vec![
                r#"unexplained: c1 no-clients: the records' finding ["shop.domain.tax","shop.clients.http"] is proved by the one import ["shop.domain.tax","shop.clients.http"], which the oracle does not list."#.to_owned(),
                outcome("unexplained", 1, 3),
            ],
            1
        )
    );
    assert_eq!(
        (explained.out, explained.exit),
        (
            vec![
                r#"explained: c1 no-clients ["shop.domain.tax","shop.clients.http"]: Another route."#.to_owned(),
                outcome("explained superset", 1, 3),
            ],
            0
        )
    );
}

/// A finding's chain that is no chain between its two names proves nothing, and the records say less there.
///
/// Scenario: the members are three records, each of one finding of `shop/domain/orders.py` and `shop/clients/http.py` against the oracle's pair, which lists no proof: its two hops do not join, the first going to `shop/util.py` and the second from `shop/wire.py`; its one hop goes from `shop/web/views.py`, which is not the finding's first name; its one hop goes to `shop/clients/soap.py`, which is not the finding's second name.
///
/// Expected behavior:
/// - each prints the finding's chain as no chain between its two names, then `unexplained` with 1 breach against 1 finding, and exits `1`.
#[test]
fn a_chain_that_is_no_chain_between_its_finding_s_two_names_proves_nothing() {
    let names = ["shop/domain/orders.py", "shop/clients/http.py"];
    let chains: [&[[&str; 2]]; 3] = [
        &[
            ["shop/domain/orders.py", "shop/util.py"],
            ["shop/wire.py", "shop/clients/http.py"],
        ],
        &[["shop/web/views.py", "shop/clients/http.py"]],
        &[["shop/domain/orders.py", "shop/clients/soap.py"]],
    ];
    let said = oracle(
        "forbidden",
        &[r#"{"importer": "shop.domain", "imported": "shop.clients"}"#],
    );

    for chain in chains {
        let ran = compared(&said, &record(&[(names, chain)]), None);
        assert_eq!(
            (ran.out, ran.exit),
            (
                vec![
                    r#"unexplained: c1 no-clients: the chain of the records' finding ["shop.domain.orders","shop.clients.http"] is no chain between its two names, and proves nothing."#.to_owned(),
                    outcome("unexplained", 1, 1),
                ],
                1
            ),
            "{chain:?}"
        );
    }
}

/// Returns a finding of `member` and `shop/clients/grpc.py`, proved by a chain from the one through each file of `through` to the other.
fn routed(member: &'static str, through: &[&'static str]) -> Routed {
    let reached = "shop/clients/grpc.py";
    let stops: Vec<&str> = [member]
        .into_iter()
        .chain(through.iter().copied())
        .chain([reached])
        .collect();
    let hops = stops.windows(2).map(|pair| [pair[0], pair[1]]).collect();
    ([member, reached], hops)
}

/// The shortest proof under a pair is as long on both sides, whichever chain each side lists: longer or absent in the records is less, and shorter is more.
///
/// Scenario: the oracle proves the pair of `shop.domain` and `shop.clients` by one chain of 3 imports, from `shop.domain.prices` through `shop.util` and `shop.wire`. The members are five records: a finding from `shop/domain/stock.py` by 3 hops through two other files, beside one of 4 hops; a finding by 4 hops alone; a finding with no hop; a finding by 2 hops; and that finding with an explanation of the oracle's pair.
///
/// Expected behavior:
/// - the first is `equal`, exit `0`, with 1 breach against 2 findings: neither the chain's files nor its ends are the oracle's;
/// - the second is `unexplained`, exit `1`: the oracle's shortest proof holds 3 imports, and the records' 4;
/// - the third is `unexplained`, exit `1`: the findings under the pair carry no valid chain;
/// - the fourth is `unexplained`, exit `1`: the records' shortest holds 2;
/// - the fifth is an `explained superset`, exit `0`, whose extra is the pair.
#[test]
fn the_shortest_proof_under_a_pair_is_as_long_on_both_sides_whichever_chain_is_listed() {
    let said = oracle("forbidden", &[ONE_CHAIN]);
    let three = routed("shop/domain/stock.py", &["shop/helpers.py", "shop/net.py"]);
    let four = routed(
        "shop/domain/prices.py",
        &["shop/util.py", "shop/wire.py", "shop/net.py"],
    );
    let two = routed("shop/domain/prices.py", &["shop/util.py"]);
    let differs = |found: &str| {
        format!(
            r#"unexplained: c1 no-clients: the oracle's shortest proof of the breach ["shop.domain","shop.clients"] holds 3 imports, and {found}."#
        )
    };
    let pair = explains(r#"["shop.domain", "shop.clients"]"#);
    let members: [Member<'_>; 5] = [
        (
            record(&[(three.0, &three.1), (four.0, &four.1)]),
            None,
            vec![outcome("equal", 1, 2)],
            0,
        ),
        (
            record(&[(four.0, &four.1)]),
            None,
            vec![
                differs("the records' shortest holds 4"),
                outcome("unexplained", 1, 1),
            ],
            1,
        ),
        (
            record(&[(four.0, &[])]),
            None,
            vec![
                differs("the findings of the records under it carry no valid chain"),
                outcome("unexplained", 1, 1),
            ],
            1,
        ),
        (
            record(&[(two.0, &two.1)]),
            None,
            vec![
                differs("the records' shortest holds 2"),
                outcome("unexplained", 1, 1),
            ],
            1,
        ),
        (
            record(&[(two.0, &two.1)]),
            Some(&pair),
            vec![
                r#"explained: c1 no-clients ["shop.domain","shop.clients"]: Another route."#
                    .to_owned(),
                outcome("explained superset", 1, 1),
            ],
            0,
        ),
    ];

    for (found, explained, lines, exit) in members {
        let ran = compared(&said, &found, explained);
        assert_eq!((ran.out, ran.exit), (lines.clone(), exit), "{lines:?}");
    }
}
