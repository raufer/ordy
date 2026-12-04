// SPDX-License-Identifier: MIT OR Apache-2.0
//! A forbid whose second set names an external package, against 1.30 and 1.31, the tables of sections 2 and 3, and 6.6 of `docs/spec/rules.md`.

use crate::graph::Certainty::{Certain, Possible};
use crate::graph::{EVERY, Edge, External, Followed, Graph, IMPORT_STATEMENT, Loads, Point};
use crate::rules::{
    Breach, Forbids, Form, Identity, Member, OnUnits, Proof, Rule, Universe, Verdict, judge,
    on_units,
};
use crate::selector::{Node, Selector};

use super::given::{files, of_files, of_units};

/// Returns the edge into `package` from `file`, whose target `loads` so.
fn into(file: &str, package: &str, loads: Loads) -> External {
    External {
        file: file.to_owned(),
        package: package.to_owned(),
        loads,
    }
}

/// Returns the graph of the files `a`, `b`, `c` and `d`, with the unit `u`
/// of `a` and `d`: `a` loads `b` at import, certainly, and `b` loads `c`
/// later, possibly, each by an import statement; `b` names `google.cloud`
/// at import, `c` names `httpx` at import, and `d` names `httpx` for types
/// only.
fn written() -> Graph {
    Graph::new(
        files(&["a", "b", "c", "d"]),
        vec![
            Edge::known("a", "b", Certain, Loads::AtImport, IMPORT_STATEMENT),
            Edge::known("b", "c", Possible, Loads::Later, IMPORT_STATEMENT),
        ],
        vec![crate::graph::Unit::new("u", &["a", "d"])],
    )
    .and_then(|graph| {
        graph.with_externals(vec![
            into("b", "google.cloud", Loads::AtImport),
            into("c", "httpx", Loads::AtImport),
            into("d", "httpx", Loads::ForTypes),
        ])
    })
    .unwrap()
}

/// Returns the forbid of the files `a` and `d` to `to`, saying `forbids`
/// and following every edge up to `up_to`.
fn forbid(to: Selector, forbids: Forbids, up_to: Point) -> Rule {
    Rule {
        id: "pure".to_owned(),
        form: Form::Forbid {
            subject: of_files(&["a", "d"]),
            to,
            forbids,
        },
        followed: Followed::up_to(up_to),
        universe: Universe::Sources,
    }
}

/// Returns the breach of the forbid `pure` by the file `member` of the
/// package `package`, proved by `chain`, of `certainty`.
fn of_package(
    member: &str,
    package: &str,
    chain: &[&str],
    certainty: crate::graph::Certainty,
) -> Breach {
    Breach {
        identity: Identity::Forbid {
            rule: "pure".to_owned(),
            member: Member::File(member.to_owned()),
            reached: Node::External(package.to_owned()),
        },
        proof: Proof::Chain(files(chain)),
        certainty,
    }
}

/// A forbid breaches where a member reaches an external package that its second set names, proved by the chain whose last hop is the edge into the package, and `ext:google` names `google.cloud` too.
///
/// Scenario: on the graph written by hand, the files `a` and `d` are forbidden to reach `ext:google`, and then `ext:httpx`, up to `mentioned`; then `ext:httpx` up to `at-import`, and `ext:requests`, which no file names.
///
/// Expected behavior:
/// - `ext:google` is broken by `a` with `google.cloud`, by `a`, `b` and the package, certain;
/// - `ext:httpx` is broken by `a` with `httpx`, by `a`, `b`, `c` and the package, possible as the edge from `b` to `c` is, and by `d` with `httpx`, by `d` and the package, certain;
/// - up to `at-import`, the route to `c` and the edge from `d` for types are not followed, and the forbid is kept; and so is the forbid of `ext:requests`.
#[test]
fn a_forbid_breaches_where_a_member_reaches_a_package_of_its_second_set() {
    let graph = written();
    let judged = |to: &str, up_to| {
        judge(
            &forbid(Selector::external(to), Forbids::Reaching, up_to),
            &graph,
        )
        .unwrap()
    };

    let google = judged("google", Point::Mentioned);
    let httpx = judged("httpx", Point::Mentioned);
    let at_import = judged("httpx", Point::AtImport);
    let requests = judged("requests", Point::Mentioned);

    assert_eq!(
        (google.verdict, google.breaches),
        (
            Verdict::Broken,
            vec![of_package(
                "a",
                "google.cloud",
                &["a", "b", "google.cloud"],
                Certain
            )]
        )
    );
    assert_eq!(
        (httpx.verdict, httpx.breaches),
        (
            Verdict::Broken,
            vec![
                of_package("a", "httpx", &["a", "b", "c", "httpx"], Possible),
                of_package("d", "httpx", &["d", "httpx"], Certain),
            ]
        )
    );
    assert_eq!(
        [at_import.verdict, requests.verdict],
        [Verdict::Kept, Verdict::Kept]
    );
}

/// A forbid with `direct = true` breaches where a member's file names a package of its second set up to the rule's point, by the one edge into it, and no route reaches past a package.
///
/// Scenario: on the graph written by hand, `a` and `d` are forbidden to name `ext:google` and `ext:httpx`, up to `mentioned` and up to `loaded`; then `b` is forbidden to reach `c`, which no route through `google.cloud` could reach either.
///
/// Expected behavior:
/// - naming `ext:google`, the forbid is kept: `a` reaches `google.cloud` and does not name it;
/// - naming `ext:httpx` up to `mentioned`, it is broken by `d` with `httpx`, by `d` and the package, and up to `loaded` it is kept, the edge being for types only;
/// - the reach of `ext:google` holds the package alone, so a forbid of `b` to that reach finds the package and no file.
#[test]
fn a_forbid_names_a_package_by_one_edge_and_no_route_passes_one() {
    let graph = written();
    let named = |to: &str, up_to| {
        judge(
            &forbid(Selector::external(to), Forbids::Naming, up_to),
            &graph,
        )
        .unwrap()
    };
    let through = Rule {
        form: Form::Forbid {
            subject: of_files(&["b"]),
            to: Selector::reach(Selector::external("google")),
            forbids: Forbids::Reaching,
        },
        ..forbid(
            Selector::external("google"),
            Forbids::Reaching,
            Point::Mentioned,
        )
    };

    let google = named("google", Point::Mentioned);
    let httpx = named("httpx", Point::Mentioned);
    let loaded = named("httpx", Point::Loaded);
    let past = judge(&through, &graph).unwrap();

    assert_eq!(google.verdict, Verdict::Kept);
    assert_eq!(
        httpx.breaches,
        [of_package("d", "httpx", &["d", "httpx"], Certain)]
    );
    assert_eq!(loaded.verdict, Verdict::Kept);
    assert_eq!(
        past.breaches,
        [Breach {
            identity: Identity::Forbid {
                rule: "pure".to_owned(),
                member: Member::File("b".to_owned()),
                reached: Node::External("google.cloud".to_owned()),
            },
            proof: Proof::Chain(files(&["b", "google.cloud"])),
            certainty: Certain,
        }]
    );
}

/// The unit graph holds the edges into external packages, so that it shows no forbid of a package kept that the graph breaks.
///
/// Scenario: on the graph written by hand, a forbid of the unit `u`, by its file `a`, to `ext:httpx`, and a forbid of the file `b` to `ext:requests`, which no file names, are each asked of the unit graph, and the first is judged on the graph.
///
/// Expected behavior:
/// - the forbid of `u` to `ext:httpx` is not shown kept on the unit graph, and the graph breaks it by `u` with `httpx`, by `a`, `b`, `c` and the package, possibly;
/// - the forbid of `b` to `ext:requests` is shown kept.
#[test]
fn the_unit_graph_holds_the_edges_into_packages() {
    let graph = written();
    let of_u = Rule {
        form: Form::Forbid {
            subject: of_units(&["a"]),
            to: Selector::external("httpx"),
            forbids: Forbids::Reaching,
        },
        followed: EVERY.clone(),
        ..forbid(
            Selector::external("httpx"),
            Forbids::Reaching,
            Point::Mentioned,
        )
    };
    let of_b = Rule {
        form: Form::Forbid {
            subject: of_files(&["b"]),
            to: Selector::external("requests"),
            forbids: Forbids::Reaching,
        },
        ..of_u.clone()
    };

    let shown = [on_units(&of_u, &graph), on_units(&of_b, &graph)];
    let broken = judge(&of_u, &graph).unwrap();

    assert_eq!(shown, [Ok(OnUnits::NotShown), Ok(OnUnits::Kept)]);
    assert_eq!(
        broken.breaches,
        [Breach {
            identity: Identity::Forbid {
                rule: "pure".to_owned(),
                member: Member::Unit("u".to_owned()),
                reached: Node::External("httpx".to_owned()),
            },
            proof: Proof::Chain(files(&["a", "b", "c", "httpx"])),
            certainty: Possible,
        }]
    );
}
