// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws of the three pages, each a property of any `Implementation` on random graphs and rules, and the harness that runs one.
//!
//! `implementation.rs` holds what an implementation answers, and the
//! [`Model`]'s answers; `harness.rs` runs a property over a range of seeds
//! and gives an [`Outcome`]; `random.rs` and `strategy.rs` make the cases,
//! `strategy/derived.rs` the graphs that a law compares with a case's own,
//! `strategy/universes.rs` the universes of a rule, `strategy/sets.rs`
//! trees, and selectors and rules of the whole selector page, and
//! `strategy/spelled.rs` the texts that write a selector, and broken ones;
//! `held.rs` says what broke a law, and what a case that held met.
//! Each other file is one law, named for what it says, and holds statements
//! of the pages: `verdicts.rs` the three verdicts (section 5 of the rules
//! page), `signs.rs` a rule's sign (4.5 of the rules page), `algebra.rs` the
//! algebra of selectors (sections 2 and 3 of the selector page), `sets.rs`
//! four of sets that hold packages or units and of sets to avoid (1.5, 2.1
//! to 2.6, 3.17 to 3.25 and section 7 of that page), `spelled.rs` that the written form reads
//! back (8.25, 8.27 and 8.28 of that page), `units.rs`
//! what the unit graph proves (section 6 of the rules page), `order.rs` that
//! no answer depends on order (8.1 of the rules page, 3.5 to 3.7 of the
//! graph page), with the strategy that gives a rule in another order, `comparison.rs` two graphs compared (section 7 of the
//! rules page), `identity.rs` that each breach is named in its canonical
//! form (2.1 of the rules page), `listing.rs` that an implementation lists every breach,
//! its certainty, its proof and each state as the model does (3.2, 5.2,
//! 5.3, 5.6 and section 7 of the rules page), `points.rs` that a later
//! point never follows fewer edges (2.10 of the graph page, 3.8 and 3.16 of
//! the selector page, 4.8 of the rules page); and the folder `judged/` holds
//! the laws of what a rule judges: `names.rs`, that what a file names it
//! reaches (2.14 of the graph page, 3.15 of the selector page, 1.15 of the
//! rules page); `universe.rs`, that a rule that says nothing of tests never
//! judges a test file (1.12 and 6.5 of the rules page), and that a rule
//! judges no file outside the universe that it names (1.21 and 6.5);
//! `wider.rs`, that a wider universe is stricter or looser as the rule's
//! form says (4.11 and 4.12 of the rules page); and `declared.rs`, that
//! what of a declaration matches nothing is read from the head and from no
//! edge (1.25 and 7.5 of the rules page).

mod algebra;
mod comparison;
mod harness;
mod held;
mod identity;
mod implementation;
mod judged;
mod listing;
mod order;
mod points;
mod random;
mod sets;
mod signs;
mod spelled;
mod strategy;
mod units;
mod verdicts;

#[cfg(test)]
mod tests;

pub use algebra::selectors_are_an_algebra;
pub use comparison::a_head_is_compared_with_its_base_by_identity;
pub use harness::{Case, Outcome, SHARE, check};
pub use identity::names_each_breach_in_its_canonical_form;
pub use implementation::{Implementation, Model};
pub use judged::{
    a_rule_judges_no_file_outside_the_universe_that_it_names,
    a_rule_that_says_nothing_never_judges_a_test,
    a_wider_universe_is_stricter_or_looser_as_the_form_says, what_a_file_names_it_reaches,
    what_matches_nothing_is_read_from_the_head_and_no_edge,
};
pub use listing::lists_every_breach_as_the_model_does;
pub use order::{no_answer_depends_on_order, shuffled_rule};
pub use points::a_later_point_never_follows_fewer_edges;
pub use random::Random;
pub use sets::{
    a_route_passes_nothing_of_the_set_that_it_avoids, a_set_depends_on_no_order,
    sets_that_hold_packages_are_an_algebra, units_and_files_go_there_and_back,
};
pub use signs::{a_rule_holds_where_its_sign_says, a_rule_of_wider_sets_holds_where_its_sign_says};
pub use spelled::the_written_form_reads_back;
pub use strategy::{
    Hand, MECHANISMS, Mix, at_a_negative_place, between, broken, changed, edge, followed, graph,
    grown, lacking, larger, later, learnt, named, nested, rewired, rule, selector, set, shuffled,
    smaller, spelled, subject, tree, universe, wide_rule,
};
pub use units::the_unit_graph_proves_kept_alone;
pub use verdicts::verdicts_are_three_valued;
