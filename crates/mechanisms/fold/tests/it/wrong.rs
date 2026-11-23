// SPDX-License-Identifier: MIT OR Apache-2.0
//! The wrong domains, each the crate's own with one method replaced, and the law that catches each.
//!
//! The crate's template and its sequence do not pass through a domain's
//! `concat`, so the one wrong domain that replaces `concat` keeps the
//! crate's own `fill` and `joined`: what it breaks is its `concat` alone.

use ordy_fold::{Shape, Value, Width};

use crate::census::open;
use crate::domain::{Domain, width};
use crate::laws;
use crate::random::known;

/// The width of these tests: 2 strings of 1,000 characters.
const WIDTH: Width = width(2, 1_000);

/// Returns every known string of the two values in one value, at a width
/// that holds them all: an open value, or anything, where either is one.
fn all(one: &Value, other: &Value) -> Value {
    one.join(other, width(usize::MAX, usize::MAX))
}

/// Forgets an alternative at the width: its join of known strings keeps
/// the first that fit, and drops the rest.
struct Forgetful;

impl Domain for Forgetful {
    fn width(&self) -> Width {
        WIDTH
    }

    fn join(&self, one: &Value, other: &Value) -> Value {
        let all = all(one, other);
        if open(&all) {
            return all;
        }
        known(all.strings().take(WIDTH.strings()), WIDTH)
    }
}

/// Keeps a prefix too long: past the width, its join of known strings
/// keeps the whole of the first string as the prefix, where the strings
/// share less.
struct Lengthy;

impl Domain for Lengthy {
    fn width(&self) -> Width {
        WIDTH
    }

    fn join(&self, one: &Value, other: &Value) -> Value {
        let all = all(one, other);
        match all.strings().next() {
            Some(first) if all.strings().count() > WIDTH.strings() => {
                Value::literal(first, WIDTH).concat(&Value::anything(), WIDTH)
            }
            Some(_) | None => one.join(other, WIDTH),
        }
    }
}

/// Judges known strings by their number: to it, known strings are at most
/// any known strings that are more of them.
struct Counting;

impl Domain for Counting {
    fn width(&self) -> Width {
        WIDTH
    }

    fn at_most(&self, one: &Value, other: &Value) -> bool {
        let fewer = !open(one) && !open(other) && one.strings().count() < other.strings().count();
        one.at_most(other) || fewer
    }
}

/// Calls a joined value exact: its join of two values that are each one
/// known string is the first of the two.
struct Exactly;

impl Domain for Exactly {
    fn width(&self) -> Width {
        WIDTH
    }

    fn join(&self, one: &Value, other: &Value) -> Value {
        if let (Shape::Exact(_), Shape::Exact(_)) = (one.shape(), other.shape()) {
            return one.clone();
        }
        one.join(other, WIDTH)
    }
}

/// Gives up at the width: where the crate's join of known strings is open,
/// its join is anything.
struct Hasty;

impl Domain for Hasty {
    fn width(&self) -> Width {
        WIDTH
    }

    fn join(&self, one: &Value, other: &Value) -> Value {
        let join = one.join(other, WIDTH);
        if open(&join) && !open(one) && !open(other) {
            return Value::anything();
        }
        join
    }
}

/// Gives up on several known strings: its concatenation of several known
/// strings with any value at all is anything, where the crate's keeps what
/// the pairs share.
struct Fickle;

impl Domain for Fickle {
    fn width(&self) -> Width {
        WIDTH
    }

    fn concat(&self, one: &Value, other: &Value) -> Value {
        if let Shape::Several(_) = one.shape() {
            return Value::anything();
        }
        one.concat(other, WIDTH)
    }
}

/// Keeps twice the width: its join is the crate's at a width of twice as
/// many strings.
struct Roomy;

impl Domain for Roomy {
    fn width(&self) -> Width {
        WIDTH
    }

    fn join(&self, one: &Value, other: &Value) -> Value {
        one.join(other, width(WIDTH.strings() * 2, WIDTH.length()))
    }
}

/// A domain that forgets an alternative at the width is caught by the differential.
///
/// Scenario: `Forgetful`, whose join of known strings past the width keeps the first 2 and drops the rest, is run through the differential for the seeds 0 to 999.
///
/// Expected behavior:
/// - the differential names an expression that can be a string that its value does not admit.
#[test]
fn a_domain_that_forgets_an_alternative_at_the_width_is_caught_by_the_differential() {
    let run = laws::a_value_admits_every_string_of_its_expression(&Forgetful, 0..1_000);

    assert!(run.is_err_and(|broke| broke.contains("does not admit")));
}

/// A domain that keeps a prefix too long is caught by the differential.
///
/// Scenario: `Lengthy`, whose join of known strings past the width keeps the whole first string as the prefix, is run through the differential for the seeds 0 to 999.
///
/// Expected behavior:
/// - the differential names an expression that can be a string that its value does not admit.
#[test]
fn a_domain_that_keeps_a_prefix_too_long_is_caught_by_the_differential() {
    let run = laws::a_value_admits_every_string_of_its_expression(&Lengthy, 0..1_000);

    assert!(run.is_err_and(|broke| broke.contains("does not admit")));
}

/// A domain that judges known strings by their number is caught by the law of the order.
///
/// Scenario: `Counting`, to which known strings are at most any known strings that are more of them, is run through the law that the order is an order of what values admit, for the seeds 0 to 999.
///
/// Expected behavior:
/// - the law names a value that the domain takes for at most another, which does not admit a text that the value admits.
#[test]
fn a_domain_that_judges_known_strings_by_their_number_is_caught_by_the_law_of_the_order() {
    let held = laws::the_order_is_an_order_of_what_values_admit(&Counting, 0..1_000);

    assert!(held.is_err_and(|broke| broke.contains(", which does not admit ")));
}

/// A domain that calls a joined value exact is caught by the law that a join is at least each side.
///
/// Scenario: `Exactly`, whose join of two values of one known string each is the first of them, is run through that law for the seeds 0 to 999.
///
/// Expected behavior:
/// - the law names a join that one of its sides is not at most.
#[test]
fn a_domain_that_calls_a_joined_value_exact_is_caught_by_the_law_of_the_upper_bound() {
    let held = laws::a_join_is_at_least_each_side(&Exactly, 0..1_000);

    assert!(held.is_err_and(|broke| broke.contains("the join of")));
}

/// A domain that gives up at the width is sound, and is caught by the law that a join is the least value above both sides.
///
/// Scenario: `Hasty`, whose join of known strings is anything where the crate's is open, is run for the seeds 0 to 999 through the differential, through the law that a join is at least each side, and through the law that it is at most every value above both.
///
/// Expected behavior:
/// - the differential finds no string that a value does not admit;
/// - each side of every join is at most the join;
/// - the third law names a join that passes the value its sides were made under.
#[test]
fn a_domain_that_gives_up_at_the_width_is_sound_and_is_caught_by_the_law_of_the_least_join() {
    let run = laws::a_value_admits_every_string_of_its_expression(&Hasty, 0..1_000);

    assert_eq!(run.err(), None);
    assert_eq!(laws::a_join_is_at_least_each_side(&Hasty, 0..1_000), Ok(()));
    assert!(
        laws::a_join_is_at_most_every_value_above_both(&Hasty, 0..1_000)
            .is_err_and(|broke| broke.contains(", past "))
    );
}

/// A domain that gives up on several known strings is sound, and is caught by the law that every operation is monotone.
///
/// Scenario: `Fickle`, whose concatenation of several known strings with any value at all is anything, is run for the seeds 0 to 999 through the differential and through the law that every operation is monotone.
///
/// Expected behavior:
/// - the differential finds no string that a value does not admit;
/// - the law names a concatenation that gives more of the lower value than of the upper one.
#[test]
fn a_domain_that_gives_up_on_several_strings_is_sound_and_is_caught_by_the_law_of_monotone_operations()
 {
    let run = laws::a_value_admits_every_string_of_its_expression(&Fickle, 0..1_000);

    assert_eq!(run.err(), None);
    assert!(
        laws::every_operation_is_monotone(&Fickle, 0..1_000)
            .is_err_and(|broke| broke.contains("concat"))
    );
}

/// A domain that keeps twice the width is sound, and is caught by the law that every result stands within the width.
///
/// Scenario: `Roomy`, whose join is the crate's at 4 strings where the width is 2, is run for the seeds 0 to 999 through the differential and through the law that every result stands within the width.
///
/// Expected behavior:
/// - the differential finds no string that a value does not admit;
/// - the law names a join that holds more than the width.
#[test]
fn a_domain_that_keeps_twice_the_width_is_sound_and_is_caught_by_the_law_of_the_width() {
    let run = laws::a_value_admits_every_string_of_its_expression(&Roomy, 0..1_000);

    assert_eq!(run.err(), None);
    assert!(
        laws::every_result_fits_the_width(&Roomy, 0..1_000)
            .is_err_and(|broke| broke.contains("join"))
    );
}
