// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of what a tree tells of two trees: what changed from one to
//! the other, and that their tokens follow their bytes.

use ports::{Changes, Tree};

use super::asked::tokens;

/// Asserts that `head` tells what changed since `base` as `expected`
/// says. It checks that:
///
/// - what changed from `base` to `head` is exactly `expected`;
/// - with no move, it is what the plain comparison of the two trees gives
///   with no move;
/// - nothing changed from `head` to `head`.
///
/// # Panics
///
/// Where the trees fail one of these.
pub fn assert_tells<T: Tree>(base: &T, head: &T, expected: &Changes) {
    let told = head.changed_since(base);
    assert_eq!(
        told.as_ref(),
        Ok(expected),
        "what changed from the base to the head"
    );
    let plain = Changes::between(base, head).map(Changes::with_no_move);
    assert_eq!(
        told.map(Changes::with_no_move),
        plain,
        "with no move, what the plain comparison gives"
    );
    assert_eq!(
        head.changed_since(head),
        Ok(Changes::default()),
        "nothing changed from the head to itself"
    );
}

/// Asserts that the tokens of two trees of one adapter follow the bytes.
/// It checks that:
///
/// - of the paths that both trees hold as files, some carry the same bytes
///   in both and some other bytes, so that both cases are met;
/// - each such path carries the same token in both trees exactly where its
///   bytes are the same in both.
///
/// # Panics
///
/// Where the trees fail one of these.
pub fn assert_follows_bytes<T: Tree>(base: &T, head: &T) {
    let before = tokens(base);
    let after = tokens(head);
    let mut same = 0;
    let mut other = 0;
    for (place, token) in &before {
        let Some(later) = after.get(place) else {
            continue;
        };
        let bytes_are_equal = base.bytes(place) == head.bytes(place);
        if bytes_are_equal {
            same += 1;
        } else {
            other += 1;
        }
        assert_eq!(
            token == later,
            bytes_are_equal,
            "the tokens of {place:?} are equal exactly where its bytes are"
        );
    }
    assert!(
        same > 0 && other > 0,
        "{same} files kept their bytes and {other} did not"
    );
}
