// SPDX-License-Identifier: MIT OR Apache-2.0
//! The strategies: random graphs, selectors and rules of a few files, what each counts, and the graphs and rules that a law compares with a given one.

use crate::graph::{Certainty, Counted, Edge, Graph, IMPORT_STATEMENT, Point, Unit, When};
use crate::rules::{Form, Grain, Rule, Side, Subject};
use crate::selector::Selector;

use super::random::Random;

/// Whether a selector may name a member in hand: `self` and `siblings(self)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    /// A member is in hand, and the selector may name it.
    Member,
    /// No member is in hand.
    Nothing,
}

/// The certainty of the edges that a strategy gives a graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    /// Every edge certain: the certain and the possible graph are one.
    AllCertain,
    /// About half the edges possible.
    Mixed,
}

/// The labels of the mechanisms that the strategies give edges and name in
/// what a rule or a selector counts.
pub const MECHANISMS: [&str; 3] = [IMPORT_STATEMENT, "parent package", "folded string"];

/// Returns a graph of two to six files, `m0.py` to `m5.py`, an edge between
/// two distinct files once in three, and each file in one of three units or
/// in none, each case as likely; each edge's certainty, when and mechanism
/// are drawn as [`edge`] draws them, its when and mechanism after the units.
#[must_use]
pub fn graph(random: &mut Random, mix: Mix) -> Graph {
    let files: Vec<String> = (0..2 + random.below(5))
        .map(|at| format!("m{at}.py"))
        .collect();
    let mut given = Vec::new();
    for from in &files {
        for to in &files {
            if from != to && random.one_in(3) {
                given.push(Edge::new(from, to, certainty(random, mix)));
            }
        }
    }
    let mut units: Vec<Unit> = (1..=3)
        .map(|at| Unit {
            name: format!("u{at}"),
            files: Vec::new(),
        })
        .collect();
    for file in &files {
        let at = random.below(4);
        if let Some(unit) = at.checked_sub(1).and_then(|at| units.get_mut(at)) {
            unit.files.push(file.clone());
        }
    }
    units.retain(|unit| !unit.files.is_empty());
    for edge in &mut given {
        (edge.when, edge.mechanism) = facts(random);
    }
    Graph::unchecked(files, given, units)
}

/// Returns an edge from `from` to `to`: of a certainty that is always
/// certain for [`Mix::AllCertain`] and possible once in two for
/// [`Mix::Mixed`]; loading at import once in two, later once in four and for
/// types only once in four; and known by an import statement once in two,
/// and otherwise by either other label of [`MECHANISMS`], as likely.
#[must_use]
pub fn edge(random: &mut Random, from: &str, to: &str, mix: Mix) -> Edge {
    let certainty = certainty(random, mix);
    let (when, mechanism) = facts(random);
    Edge::known(from, to, certainty, when, &mechanism)
}

/// Returns a certainty, as [`edge`] draws one.
fn certainty(random: &mut Random, mix: Mix) -> Certainty {
    if mix == Mix::Mixed && random.one_in(2) {
        Certainty::Possible
    } else {
        Certainty::Certain
    }
}

/// Returns a when and a mechanism, as [`edge`] draws them.
fn facts(random: &mut Random) -> (When, String) {
    let when = match random.below(4) {
        0 => When::Later,
        1 => When::ForTypes,
        _ => When::AtImport,
    };
    let mechanism = match random.below(4) {
        0 => MECHANISMS[1],
        1 => MECHANISMS[2],
        _ => MECHANISMS[0],
    };
    (when, mechanism.to_owned())
}

/// Returns what a rule counts: up to `mentioned` once in two, and up to
/// `loaded` and up to `at-import` once in four each; of every mechanism
/// three times in four, and otherwise of one or two labels of
/// [`MECHANISMS`], an import statement among them.
#[must_use]
pub fn counted(random: &mut Random) -> Counted {
    let up_to = match random.below(4) {
        0 => Point::AtImport,
        1 => Point::Loaded,
        _ => Point::Mentioned,
    };
    if random.one_in(4) {
        let other = if random.one_in(2) {
            MECHANISMS[1]
        } else {
            MECHANISMS[2]
        };
        if random.one_in(2) {
            Counted::naming(up_to, &[MECHANISMS[0]])
        } else {
            Counted::naming(up_to, &[MECHANISMS[0], other])
        }
    } else {
        Counted::up_to(up_to)
    }
}

/// Returns a selector of at most `depth` operators over atoms of `graph`: a
/// list of some of its paths, now and then with a path that it lacks; a
/// unit, now and then one that it lacks; and, where `in_hand`, `self` and
/// `siblings(self)`. A difference is twice as likely as each other operator,
/// and a reach or a dependents is given a point of its own, of [`counted`],
/// once in four.
#[must_use]
pub fn selector(random: &mut Random, graph: &Graph, depth: usize, in_hand: Hand) -> Selector {
    if depth == 0 || random.one_in(3) {
        return atom(random, graph, in_hand);
    }
    let choice = random.below(6);
    let mut part = || selector(random, graph, depth - 1, in_hand);
    match choice {
        0 => Selector::union(part(), part()),
        1 => Selector::intersection(part(), part()),
        2 | 3 => Selector::difference(part(), part()),
        4 => {
            let set = part();
            Selector::Reach(Box::new(set), own(random))
        }
        _ => {
            let set = part();
            Selector::Dependents(Box::new(set), own(random))
        }
    }
}

/// Returns a point of a reach's or a dependents' own, of [`counted`], once
/// in four, and none otherwise.
fn own(random: &mut Random) -> Option<Counted> {
    random.one_in(4).then(|| counted(random))
}

/// Returns an atom of `graph`, as [`selector`] gives one.
fn atom(random: &mut Random, graph: &Graph, in_hand: Hand) -> Selector {
    match random.below(if in_hand == Hand::Member { 6 } else { 4 }) {
        0 | 1 => {
            let mut paths: Vec<String> = graph
                .files()
                .iter()
                .filter(|_| random.one_in(2))
                .cloned()
                .collect();
            if random.one_in(6) {
                paths.push("absent.py".to_owned());
            }
            Selector::Paths(paths)
        }
        2 | 3 => {
            let names: Vec<String> = graph.units().iter().map(|unit| unit.name.clone()).collect();
            let name = if random.one_in(5) {
                None
            } else {
                random.pick(&names).cloned()
            };
            Selector::Unit(name.unwrap_or_else(|| "absent".to_owned()))
        }
        4 => Selector::Member,
        _ => Selector::Siblings,
    }
}

/// Returns a subject: a selector of [`selector`] with no member in hand,
/// given whole to reach or to dependents once in two, so that a subject that
/// reads the graph is as likely as one that does not; at either grain.
#[must_use]
pub fn subject(random: &mut Random, graph: &Graph) -> Subject {
    let set = selector(random, graph, 2, Hand::Nothing);
    let set = match random.below(4) {
        0 => Selector::reach(set),
        1 => Selector::dependents(set),
        _ => set,
    };
    let grain = if random.one_in(2) {
        Grain::Files
    } else {
        Grain::Units
    };
    Subject { set, grain }
}

/// Returns a rule named `rule`: once in three a rule whose member in hand
/// stands at a negative place, of [`at_a_negative_place`]; otherwise a
/// forbid, an acyclic rule or one side of a bound, each as likely. A bound
/// has a subject twice in three times, either side, and a limit of zero to
/// three files. The rule counts as [`counted`] draws.
#[must_use]
pub fn rule(random: &mut Random, graph: &Graph) -> Rule {
    let form = if random.one_in(3) {
        at_a_negative_place(random, graph)
    } else {
        match random.below(3) {
            0 => Form::Forbid {
                subject: subject(random, graph),
                to: selector(random, graph, 2, Hand::Member),
            },
            1 => Form::Acyclic {
                subject: subject(random, graph),
            },
            _ => {
                let subject = (!random.one_in(3)).then(|| subject(random, graph));
                let hand = if subject.is_some() {
                    Hand::Member
                } else {
                    Hand::Nothing
                };
                let count = selector(random, graph, 2, hand);
                let side = if random.one_in(2) {
                    Side::Upper
                } else {
                    Side::Lower
                };
                Form::Bound {
                    subject,
                    count,
                    side,
                    limit: random.below(4),
                }
            }
        }
    };
    Rule {
        id: "rule".to_owned(),
        form,
        counted: counted(random),
    }
}

/// Returns `rule` counting up to a point no earlier than its own, and of the
/// same mechanisms: up to `mentioned` once in two, and otherwise up to the
/// point after its own where there is one.
#[must_use]
pub fn later(random: &mut Random, rule: &Rule) -> Rule {
    let up_to = match (random.one_in(2), rule.counted.up_to) {
        (true, _) | (false, Point::Loaded | Point::Mentioned) => Point::Mentioned,
        (false, Point::AtImport) => Point::Loaded,
    };
    Rule {
        counted: Counted {
            up_to,
            mechanisms: rule.counted.mechanisms.clone(),
        },
        ..rule.clone()
    }
}

/// Returns a forbid or a bound, as likely, whose subject reads the graph at
/// the grain of units, and whose second set or count names `self` or
/// `siblings(self)` at a negative place after every flip: less the name in
/// a forbid's second set and in an upper side's count, and joined to it in
/// a lower side's count, whose own place is negative. There the name stands
/// for the member as the other reading gives the subject (4.7 of
/// `docs/spec/rules.md`).
pub fn at_a_negative_place(random: &mut Random, graph: &Graph) -> Form {
    let set = selector(random, graph, 1, Hand::Nothing);
    let set = if random.one_in(2) {
        Selector::reach(set)
    } else {
        Selector::dependents(set)
    };
    let subject = Subject {
        set,
        grain: Grain::Units,
    };
    let named = if random.one_in(2) {
        Selector::Member
    } else {
        Selector::Siblings
    };
    let other = selector(random, graph, 1, Hand::Nothing);
    match random.below(3) {
        0 => Form::Forbid {
            subject,
            to: Selector::difference(other, named),
        },
        1 => Form::Bound {
            subject: Some(subject),
            count: Selector::difference(other, named),
            side: Side::Upper,
            limit: random.below(4),
        },
        _ => Form::Bound {
            subject: Some(subject),
            count: Selector::union(other, named),
            side: Side::Lower,
            limit: random.below(4),
        },
    }
}

/// Returns `graph` with each of its edges dropped once in two.
#[must_use]
pub fn smaller(random: &mut Random, graph: &Graph) -> Graph {
    let edges = graph
        .edges()
        .iter()
        .filter(|_| !random.one_in(2))
        .cloned()
        .collect();
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
}

/// Returns `graph` with a certain edge added between two distinct files
/// once in three.
#[must_use]
pub fn larger(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = graph.edges().to_vec();
    for from in graph.files() {
        for to in graph.files() {
            if from != to && random.one_in(3) {
                edges.push(Edge::new(from, to, Certainty::Certain));
            }
        }
    }
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
}

/// Returns a graph between the certain and the possible graph of `graph`
/// (2.5 of `docs/spec/graph.md`): every certain edge, and each possible
/// edge, made certain, once in two.
#[must_use]
pub fn between(random: &mut Random, graph: &Graph) -> Graph {
    let edges = graph
        .edges()
        .iter()
        .filter(|edge| edge.certainty == Certainty::Certain || random.one_in(2))
        .map(|edge| Edge {
            certainty: Certainty::Certain,
            ..edge.clone()
        })
        .collect();
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
}

/// Returns `graph` with more learnt of the same code: each possible edge
/// found certain once in three, found absent once in three, and left
/// possible otherwise.
#[must_use]
pub fn learnt(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = Vec::new();
    for edge in graph.edges() {
        match (edge.certainty, random.below(3)) {
            (Certainty::Certain, _) | (Certainty::Possible, 2) => edges.push(edge.clone()),
            (Certainty::Possible, 0) => edges.push(Edge {
                certainty: Certainty::Certain,
                ..edge.clone()
            }),
            (Certainty::Possible, _) => {}
        }
    }
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
}

/// Returns a head made from the base `graph`: each edge dropped once in
/// four, its certainty turned once in four, and an edge of [`edge`], of
/// either certainty, added between two distinct files once in six.
#[must_use]
pub fn changed(random: &mut Random, graph: &Graph) -> Graph {
    let mut edges = Vec::new();
    for edge in graph.edges() {
        if random.one_in(4) {
            continue;
        }
        let certainty = match (random.one_in(4), edge.certainty) {
            (true, Certainty::Certain) => Certainty::Possible,
            (true, Certainty::Possible) => Certainty::Certain,
            (false, certainty) => certainty,
        };
        edges.push(Edge {
            certainty,
            ..edge.clone()
        });
    }
    for from in graph.files() {
        for to in graph.files() {
            if from != to && random.one_in(6) {
                edges.push(self::edge(random, from, to, Mix::Mixed));
            }
        }
    }
    Graph::unchecked(graph.files().to_vec(), edges, graph.units().to_vec())
}

/// Returns `graph` with its files, its edges, its units and each unit's
/// files each put in a random order: the same graph, given otherwise.
#[must_use]
pub fn shuffled(random: &mut Random, graph: &Graph) -> Graph {
    let mut files = graph.files().to_vec();
    let mut edges = graph.edges().to_vec();
    let mut units = graph.units().to_vec();
    random.shuffle(&mut files);
    random.shuffle(&mut edges);
    random.shuffle(&mut units);
    for unit in &mut units {
        random.shuffle(&mut unit.files);
    }
    Graph::unchecked(files, edges, units)
}

/// Returns `rule` with each list of paths of its selectors put in a random
/// order: the same rule, given otherwise.
#[must_use]
pub fn shuffled_rule(random: &mut Random, rule: &Rule) -> Rule {
    let mut shuffle = |selector: &Selector| shuffled_selector(random, selector);
    let form = match &rule.form {
        Form::Forbid { subject, to } => Form::Forbid {
            subject: Subject {
                set: shuffle(&subject.set),
                grain: subject.grain,
            },
            to: shuffle(to),
        },
        Form::Acyclic { subject } => Form::Acyclic {
            subject: Subject {
                set: shuffle(&subject.set),
                grain: subject.grain,
            },
        },
        Form::Bound {
            subject,
            count,
            side,
            limit,
        } => Form::Bound {
            subject: subject.as_ref().map(|subject| Subject {
                set: shuffle(&subject.set),
                grain: subject.grain,
            }),
            count: shuffle(count),
            side: *side,
            limit: *limit,
        },
    };
    Rule {
        id: rule.id.clone(),
        form,
        counted: rule.counted.clone(),
    }
}

/// Returns `selector` with each of its lists of paths in a random order.
fn shuffled_selector(random: &mut Random, selector: &Selector) -> Selector {
    match selector {
        Selector::Paths(paths) => {
            let mut paths = paths.clone();
            random.shuffle(&mut paths);
            Selector::Paths(paths)
        }
        Selector::Unit(_) | Selector::Member | Selector::Siblings => selector.clone(),
        Selector::Union(first, second) => Selector::Union(
            Box::new(shuffled_selector(random, first)),
            Box::new(shuffled_selector(random, second)),
        ),
        Selector::Intersection(first, second) => Selector::Intersection(
            Box::new(shuffled_selector(random, first)),
            Box::new(shuffled_selector(random, second)),
        ),
        Selector::Difference(first, second) => Selector::Difference(
            Box::new(shuffled_selector(random, first)),
            Box::new(shuffled_selector(random, second)),
        ),
        Selector::Reach(set, own) => {
            Selector::Reach(Box::new(shuffled_selector(random, set)), own.clone())
        }
        Selector::Dependents(set, own) => {
            Selector::Dependents(Box::new(shuffled_selector(random, set)), own.clone())
        }
    }
}
