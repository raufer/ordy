// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the text that a skip is compared by.

use super::{skip_text, slice};

/// A skip is compared without the reason of its `ignore`, and with each run
/// of white space as one space.
///
/// Scenario: an `ignore` alone; with a reason; with a reason on the next
/// line that holds quotes and a bracket; with a reason in a raw string;
/// inside a `cfg_attr`; and attributes that only hold the word: as a
/// feature's name, as the end of another name, with a reason that does not
/// close; and a `cfg` over three lines.
///
/// Expected behavior:
/// - each `ignore` is compared as `ignore`, whatever its reason;
/// - the attributes that only hold the word are compared as they are spelt;
/// - the three lines are one, with one space where each line ended.
#[test]
fn a_skip_is_compared_without_the_reason_of_its_ignore() {
    for (text, compared) in [
        ("#[ignore]", "#[ignore]"),
        ("#[ignore = \"slow\"]", "#[ignore]"),
        (
            "#[ignore\n    = \"slow, and \\\"quoted\\\" ]\"]",
            "#[ignore]",
        ),
        ("#[ignore = r#\"a \"raw\" reason\"#]", "#[ignore]"),
        (
            "#[cfg_attr(unix, ignore = \"not here\")]",
            "#[cfg_attr(unix, ignore)]",
        ),
        (
            "#[cfg(feature = \"ignore\")]",
            "#[cfg(feature = \"ignore\")]",
        ),
        ("#[cfg(not_ignore = \"x\")]", "#[cfg(not_ignore = \"x\")]"),
        ("#[ignore = \"open]", "#[ignore = \"open]"),
        ("#[cfg(\n    unix\n)]", "#[cfg( unix )]"),
    ] {
        assert_eq!(skip_text(text), compared, "{text}");
    }
}

/// A place is read from the text by its bytes, and a place that the text
/// does not hold reads as nothing.
///
/// Scenario: a text of ten bytes, and the places 2 to 5, 8 to 12, and 5 to
/// 2.
///
/// Expected behavior:
/// - the first place is its three bytes;
/// - the two others, which the text does not hold, are the empty text.
#[test]
fn a_place_is_read_from_the_text_by_its_bytes() {
    let text = "0123456789";

    assert_eq!(slice(text, 2, 5), "234");
    assert_eq!(slice(text, 8, 12), "");
    assert_eq!(slice(text, 5, 2), "");
}
