// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sign of a rule, from where it reads the graph (section 4 of `docs/spec/rules.md`).

use crate::rules::{Form, Grain, Holds, Rule, Side, Subject, holds};
use crate::selector::Selector;

use super::given::{of_files, of_units};

/// Returns the rule `rule` of `form`.
fn rule(form: Form) -> Rule {
    Rule {
        id: "rule".to_owned(),
        form,
    }
}

/// Returns a bound of each file of `a` on `count`, on `side`.
fn bound(count: Selector, side: Side) -> Rule {
    rule(Form::Bound {
        subject: Some(of_files(&["a"])),
        count,
        side,
        limit: 1,
    })
}

/// Each rule's sign is read from the signs of the places where it reads the graph.
///
/// Scenario: the members are nine rules, each beside the sign that the page gives it: a forbid and an acyclic rule of plain paths; a bound's upper side on the reach of `self`; its lower side on the same; a bound with no subject on plain paths; a forbid whose subject is paths less a reach; a lower side whose count is paths less a reach; a forbid whose subject is a reach at the grain of units and whose second set is paths less `siblings(self)`; and the same with `self` in place of `siblings(self)` and paths for its subject.
///
/// Expected behavior:
/// - the plain forbid and the plain acyclic rule hold on smaller graphs, since each reads the graph where its members reach (4.3);
/// - the upper side on a reach holds on smaller graphs, and the lower side on larger ones (4.2, 4.6);
/// - the bound that reads no graph holds on both;
/// - the forbid of paths less a reach reads the graph at both signs, and neither is known (4.4);
/// - the lower side of paths less a reach reads it at the positive place that the difference's second part takes, and holds on smaller graphs;
/// - the forbid whose second set takes `siblings(self)` from a subject that reaches, in the second part of a difference, reads the graph at both signs;
/// - the forbid whose second set is paths less `self`, of a subject of plain paths, holds on smaller graphs.
#[test]
fn each_rule_s_sign_is_read_from_where_it_reads_the_graph() {
    let paths = || Selector::paths(&["a", "b"]);
    let less_reach = || Selector::difference(paths(), Selector::reach(Selector::paths(&["b"])));
    let reaching = Subject {
        set: Selector::reach(paths()),
        grain: Grain::Units,
    };
    let members: [(Rule, Holds); 9] = [
        (
            rule(Form::Forbid {
                subject: of_files(&["a"]),
                to: paths(),
            }),
            Holds::OnSmaller,
        ),
        (
            rule(Form::Acyclic {
                subject: of_units(&["a", "b"]),
            }),
            Holds::OnSmaller,
        ),
        (
            bound(Selector::reach(Selector::Member), Side::Upper),
            Holds::OnSmaller,
        ),
        (
            bound(Selector::reach(Selector::Member), Side::Lower),
            Holds::OnLarger,
        ),
        (
            rule(Form::Bound {
                subject: None,
                count: paths(),
                side: Side::Lower,
                limit: 1,
            }),
            Holds::OnBoth,
        ),
        (
            rule(Form::Forbid {
                subject: Subject {
                    set: less_reach(),
                    grain: Grain::Files,
                },
                to: paths(),
            }),
            Holds::Unknown,
        ),
        (bound(less_reach(), Side::Lower), Holds::OnSmaller),
        (
            rule(Form::Forbid {
                subject: reaching.clone(),
                to: Selector::difference(paths(), Selector::Siblings),
            }),
            Holds::Unknown,
        ),
        (
            rule(Form::Forbid {
                subject: of_units(&["a"]),
                to: Selector::difference(paths(), Selector::Member),
            }),
            Holds::OnSmaller,
        ),
    ];

    let signs: Vec<Holds> = members.iter().map(|(rule, _)| holds(rule)).collect();

    for ((rule, expected), sign) in members.iter().zip(&signs) {
        assert_eq!(sign, expected, "{rule:?}");
    }
}
