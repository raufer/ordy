// SPDX-License-Identifier: MIT OR Apache-2.0
//! The law of a larger universe claims nothing where the page says that neither is known: of each such rule a claim would be false.

use crate::graph::{Certainty, Edge, Graph};
use crate::laws::judged::held_with_both;
use crate::laws::{Case, Model};
use crate::rules::{Forbids, Form, Grain, Plain, Rule, Side, Subject, Universe, Verdict, judge};
use crate::selector::Selector;

/// The law of a larger universe claims nothing of a rule of which the page says that neither is known, and of each such rule the claim of its form would be false.
///
/// Scenario: on the files `a` and `b`, `b` loading `a`, the law's check is run on the model, with the universes that name `a` and then `a` and `b`, for three rules: a forbid of `a` less the reach of `b`, to `a`, of whose sign neither is known; a lower side of at least one, with no subject, counting `a` less the reach of `b`, which holds on smaller graphs alone; and a lower side of at least one for each member of `a` and `b`, counting what of `self` is `a`. Each is then judged with the two universes.
///
/// Expected behavior:
/// - each of the three is a case that met no premise of the law, so the law claims nothing of it;
/// - the forbid is broken with the smaller universe and kept with the larger, so that it is not stricter;
/// - the lower side with no subject is kept with the smaller and broken with the larger, so that it is not looser;
/// - the lower side for each member is kept with the smaller and broken with the larger, so that it is not looser.
#[test]
fn the_law_of_a_larger_universe_claims_nothing_where_neither_is_known() {
    let graph = Graph::new(
        ["a", "b"].map(str::to_owned).to_vec(),
        vec![Edge::new("b", "a", Certainty::Certain)],
        Vec::new(),
    )
    .unwrap();
    let naming = |paths: &[&str]| Universe::Named(Plain::paths(paths));
    let less_the_reach_of_b = Selector::difference(
        Selector::paths(&["a"]),
        Selector::reach(Selector::paths(&["b"])),
    );
    let of = |set: Selector| Subject {
        set,
        grain: Grain::Files,
    };
    let lower = |subject, count| Form::Bound {
        subject,
        count,
        side: Side::Lower,
        limit: 1,
    };
    let rules = [
        Form::Forbid {
            subject: of(less_the_reach_of_b.clone()),
            to: Selector::paths(&["a"]),
            forbids: Forbids::Reaching,
        },
        lower(None, less_the_reach_of_b),
        lower(
            Some(of(Selector::paths(&["a", "b"]))),
            Selector::intersection(Selector::Member, Selector::paths(&["a"])),
        ),
    ]
    .map(|form| Rule {
        id: "rule".to_owned(),
        form,
        followed: crate::graph::EVERY.clone(),
        universe: Universe::Sources,
    });

    let claimed = rules
        .each_ref()
        .map(|rule| held_with_both(&Model, &graph, rule, (naming(&["a"]), naming(&["a", "b"]))));
    let verdicts = rules.each_ref().map(|rule| {
        [naming(&["a"]), naming(&["a", "b"])].map(|universe| {
            let rule = Rule {
                universe,
                ..rule.clone()
            };
            judge(&rule, &graph).unwrap().verdict
        })
    });

    assert_eq!(
        claimed,
        [Ok(Case::VACUOUS), Ok(Case::VACUOUS), Ok(Case::VACUOUS)]
    );
    assert_eq!(verdicts[0], [Verdict::Broken, Verdict::Kept]);
    assert_eq!(verdicts[1], [Verdict::Kept, Verdict::Broken]);
    assert_eq!(verdicts[2], [Verdict::Kept, Verdict::Broken]);
}
