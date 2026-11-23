// SPDX-License-Identifier: MIT OR Apache-2.0
//! The laws held by the crate's own domain, each at every width of the list.

use importa_fold::Width;

use crate::domain::{Kept, width};
use crate::laws;

/// The widths that each law is held at: the least that the type admits, 1
/// string of no character; 1 string, 2 strings and the default, written
/// out, each of 1,000 characters; and 2 and 100 strings of 3 characters,
/// where the length is passed often.
const WIDTHS: [Width; 6] = [
    width(1, 0),
    width(1, 1_000),
    width(2, 1_000),
    width(100, 1_000),
    width(2, 3),
    width(100, 3),
];

/// The order of approximation is an order, and says what the values admit.
///
/// Scenario: at each width of `WIDTHS`, for each seed from 0 to 499, two values are drawn by `random::value`, and under the first a second and a third by `random::below`; each is asked of itself, of the others, and of every text of up to 4 characters of `a`, `b`, `.` and `é`.
///
/// Expected behavior:
/// - at each width, every value is at most itself, no two different values are each at most the other, a value at most a second that is at most a third is at most the third, and no value that is at most another admits a text that the other does not.
#[test]
fn the_order_is_an_order_of_what_values_admit() {
    for width in WIDTHS {
        assert_eq!(
            laws::the_order_is_an_order_of_what_values_admit(&Kept(width), 0..500),
            Ok(()),
            "{width:?}"
        );
    }
}

/// A join is at least each of its sides.
///
/// Scenario: at each width of `WIDTHS`, for each seed from 0 to 499, two values are drawn by `random::value` and joined.
///
/// Expected behavior:
/// - at each width, each side of every join is at most the join.
#[test]
fn a_join_is_at_least_each_side() {
    for width in WIDTHS {
        assert_eq!(
            laws::a_join_is_at_least_each_side(&Kept(width), 0..500),
            Ok(()),
            "{width:?}"
        );
    }
}

/// A join is the least value of its width that is at least both sides.
///
/// Scenario: at each width of `WIDTHS`, for each seed from 0 to 499, a value is drawn by `random::value`, and two values under it by `random::below`, which makes them without a join of the two; the two are joined.
///
/// Expected behavior:
/// - at each width, every join is at most the value that both sides were made under.
#[test]
fn a_join_is_at_most_every_value_that_is_at_least_both_sides() {
    for width in WIDTHS {
        assert_eq!(
            laws::a_join_is_at_most_every_value_above_both(&Kept(width), 0..500),
            Ok(()),
            "{width:?}"
        );
    }
}

/// Every operation is monotone.
///
/// Scenario: at each width of `WIDTHS`, for each seed from 0 to 499, a value is drawn by `random::value` and a value under it by `random::below`; each of the seven operations is applied to both, as each of its operands in turn, with the same other operand, text, separator and marks.
///
/// Expected behavior:
/// - at each width, what each operation gives of the lower value is at most what it gives of the upper one.
#[test]
fn every_operation_is_monotone() {
    for width in WIDTHS {
        assert_eq!(
            laws::every_operation_is_monotone(&Kept(width), 0..500),
            Ok(()),
            "{width:?}"
        );
    }
}

/// Every result of an operation stands within the width.
///
/// Scenario: at each width of `WIDTHS`, for each seed from 0 to 499, a value is drawn by `random::value`, and each of the seven operations is applied to it, as each of its operands in turn.
///
/// Expected behavior:
/// - at each width, no result holds more known strings than the width, nor a known string, a prefix or a suffix of more characters than its length.
#[test]
fn every_result_of_an_operation_stands_within_the_width() {
    for width in WIDTHS {
        assert_eq!(
            laws::every_result_fits_the_width(&Kept(width), 0..500),
            Ok(()),
            "{width:?}"
        );
    }
}
