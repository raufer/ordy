// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files that a rule judges, and a forbid with `direct = true`, each against a statement of section 1 of `docs/spec/rules.md` and its tables.

use crate::graph::Certainty::Certain;
use crate::graph::{EVERY, Edge, Followed, Graph, IMPORT_STATEMENT, Kind, Loads, Point};
use crate::rules::{
    Breach, Forbids, Form, Identity, Member, Proof, Rule, Side, Universe, Verdict, judge,
};
use crate::selector::Selector;

use super::given::{files, of_files, of_units};

/// Returns the rule `rule` of `form`, following `followed`, judging `universe`.
fn rule(form: Form, followed: Followed, universe: Universe) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form,
        followed,
        universe,
    }
}

/// Returns a certain breach of a forbid by the rule `rule`: `member` and the
/// file `reached`, proved by `chain`.
fn forbidden(member: Member, reached: &str, chain: &[&str]) -> Breach {
    Breach {
        identity: Identity::Forbid {
            rule: "rule".to_owned(),
            member,
            reached: reached.to_owned(),
        },
        proof: Proof::Chain(files(chain)),
        certainty: Certain,
    }
}

/// Returns the graph of `files`, the test file `t` among them, with the certain `edges`, known by an import statement and loading at import or as given, and the unit `u` of `in_u` where it holds any.
fn graph(files: &[&str], edges: &[Edge], in_u: &[&str]) -> Graph {
    let units = if in_u.is_empty() {
        Vec::new()
    } else {
        vec![crate::graph::Unit::new("u", in_u)]
    };
    Graph::new(
        files.iter().map(|&file| file.to_owned()).collect(),
        edges.to_vec(),
        units,
    )
    .and_then(|graph| graph.with_tests(vec!["t".to_owned()]))
    .unwrap()
}

/// A rule that says nothing of tests judges its source files alone, of every form, and one that judges the tests too judges every file.
///
/// Scenario: on the files `a`, `b` and the test file `t`, `a` loads `t`, `t` loads `a` and `t` loads `b`. A forbid of `a` and `t` to `b`, an acyclic rule of all three files and a bound with no subject counting `kind:test`, at most none, each at the grain of files, are judged saying nothing of tests and then judging the tests too.
///
/// Expected behavior:
/// - saying nothing of tests, each of the three is kept: no route passes `t`, no pair holds it and the count holds no file;
/// - judging the tests too, the forbid is broken by `a` with `b`, by `a`, `t`, `b`, and by `t` with `b`, by `t`, `b`;
/// - judging the tests too, the acyclic rule is broken by `a` and `t`, and the bound by its count `t`.
#[test]
fn a_rule_that_says_nothing_of_tests_judges_its_source_files_alone() {
    let given = graph(
        &["a", "b", "t"],
        &[
            Edge::new("a", "t", Certain),
            Edge::new("t", "a", Certain),
            Edge::new("t", "b", Certain),
        ],
        &[],
    );
    let forms = [
        Form::Forbid {
            subject: of_files(&["a", "t"]),
            to: Selector::paths(&["b"]),
            forbids: Forbids::Reaching,
        },
        Form::Acyclic {
            subject: of_files(&["a", "b", "t"]),
        },
        Form::Bound {
            subject: None,
            count: Selector::kind(Kind::Test),
            side: Side::Upper,
            limit: 0,
        },
    ];
    let judged = |universe| {
        forms
            .clone()
            .map(|form| judge(&rule(form, EVERY.clone(), universe), &given).unwrap())
    };

    let [forbid, acyclic, bound] = judged(Universe::Sources);
    let [forbid_all, acyclic_all, bound_all] = judged(Universe::WithTests);

    assert_eq!(
        [forbid.verdict, acyclic.verdict, bound.verdict],
        [Verdict::Kept; 3]
    );
    assert_eq!(
        forbid_all.breaches,
        [
            forbidden(Member::File("a".to_owned()), "b", &["a", "t", "b"]),
            forbidden(Member::File("t".to_owned()), "b", &["t", "b"]),
        ]
    );
    assert_eq!(
        acyclic_all
            .breaches
            .iter()
            .map(|breach| &breach.identity)
            .collect::<Vec<_>>(),
        [&Identity::Acyclic {
            rule: "rule".to_owned(),
            first: Member::File("a".to_owned()),
            second: Member::File("t".to_owned()),
        }]
    );
    assert_eq!(
        bound_all
            .breaches
            .iter()
            .map(|breach| &breach.proof)
            .collect::<Vec<_>>(),
        [&Proof::Over {
            count: 1,
            counted: files(&["t"])
        }]
    );
}

/// A forbid with `direct = true` judges what its members name up to its rule's point, by one hop of an import statement, and the same forbid on loads what they reach.
///
/// Scenario: `a` names `b` later and `d` for types only, `b` names `c`, each by an import statement, and `a` loads `p` at import by a parent package. A forbid of `a` to `b`, `c`, `d` and `p` is judged with `direct = true` up to `loaded` and up to `mentioned`, and then on loads up to `at-import`.
///
/// Expected behavior:
/// - with `direct = true` up to `loaded` it is broken by `a` with `b` alone, by `a`, `b`: the name for types only is not followed, `c` is two hops away and `p` a parent package;
/// - with `direct = true` up to `mentioned` it is broken by `a` with `b` and `a` with `d`, by `a`, `d`;
/// - on loads, up to `at-import`, it is broken by `a` with `p` alone, by `a`, `p`.
#[test]
fn a_forbid_with_direct_judges_what_its_members_name_by_one_hop_up_to_its_point() {
    let given = graph(
        &["a", "b", "c", "d", "p", "t"],
        &[
            Edge::known("a", "b", Certain, Loads::Later, IMPORT_STATEMENT),
            Edge::known("a", "d", Certain, Loads::ForTypes, IMPORT_STATEMENT),
            Edge::new("b", "c", Certain),
            Edge::known("a", "p", Certain, Loads::AtImport, "parent package"),
        ],
        &[],
    );
    let forbid = |forbids, point| {
        rule(
            Form::Forbid {
                subject: of_files(&["a"]),
                to: Selector::paths(&["b", "c", "d", "p"]),
                forbids,
            },
            Followed::up_to(point),
            Universe::Sources,
        )
    };

    let loaded = judge(&forbid(Forbids::Naming, Point::Loaded), &given).unwrap();
    let mentioned = judge(&forbid(Forbids::Naming, Point::Mentioned), &given).unwrap();
    let on_loads = judge(&forbid(Forbids::Reaching, Point::AtImport), &given).unwrap();

    let a = || Member::File("a".to_owned());
    assert_eq!(loaded.breaches, [forbidden(a(), "b", &["a", "b"])]);
    assert_eq!(
        mentioned.breaches,
        [
            forbidden(a(), "b", &["a", "b"]),
            forbidden(a(), "d", &["a", "d"])
        ]
    );
    assert_eq!(on_loads.breaches, [forbidden(a(), "p", &["a", "p"])]);
}

/// A rule whose subject holds no file of its universe has no member and is kept, on nothing.
///
/// Scenario: on the files `a` and the test file `t`, `t` loading `a`, a forbid of `kind:test` to `a` and an acyclic rule of `kind:test`, each at the grain of files, are judged saying nothing of tests.
///
/// Expected behavior:
/// - each is kept, and lists no breach.
#[test]
fn a_rule_whose_subject_holds_no_file_of_its_universe_is_kept_on_nothing() {
    let given = graph(&["a", "t"], &[Edge::new("t", "a", Certain)], &[]);
    let tests = || crate::rules::Subject {
        set: Selector::kind(Kind::Test),
        grain: crate::rules::Grain::Files,
    };
    let forms = [
        Form::Forbid {
            subject: tests(),
            to: Selector::paths(&["a"]),
            forbids: Forbids::Reaching,
        },
        Form::Acyclic { subject: tests() },
    ];

    let judged =
        forms.map(|form| judge(&rule(form, EVERY.clone(), Universe::Sources), &given).unwrap());

    assert!(
        judged
            .iter()
            .all(|judgment| (judgment.verdict, judgment.breaches.len()) == (Verdict::Kept, 0)),
        "{judged:?}"
    );
}

/// A forbid with `direct = true` at the grain of units is proved by the first of the member's files that names the file reached, and a member's own file that none of them names is no breach.
///
/// Scenario: the unit `u` holds `a1`, `a2` and `a3`; `a1` and `a2` each name `x` by an import statement, and `a3` names nothing. A forbid with `direct = true` of the unit's files, at the grain of units, to `x` and `a3`, is judged; then the same with `a2` alone naming `x`.
///
/// Expected behavior:
/// - with both naming `x`, it is broken by `u` with `x` alone, proved by `a1`, `x`;
/// - with `a2` alone naming it, by `u` with `x`, proved by `a2`, `x`.
#[test]
fn a_forbid_with_direct_of_units_is_proved_by_the_first_file_that_names() {
    let units = ["a1", "a2", "a3"];
    let forbid = rule(
        Form::Forbid {
            subject: of_units(&units),
            to: Selector::paths(&["x", "a3"]),
            forbids: Forbids::Naming,
        },
        EVERY.clone(),
        Universe::Sources,
    );
    let on = |edges: &[Edge]| {
        judge(
            &forbid,
            &graph(&["a1", "a2", "a3", "t", "x"], edges, &units),
        )
        .unwrap()
    };

    let both = on(&[Edge::new("a1", "x", Certain), Edge::new("a2", "x", Certain)]);
    let second = on(&[Edge::new("a2", "x", Certain)]);

    let u = || Member::Unit("u".to_owned());
    assert_eq!(both.breaches, [forbidden(u(), "x", &["a1", "x"])]);
    assert_eq!(second.breaches, [forbidden(u(), "x", &["a2", "x"])]);
}
