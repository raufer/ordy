// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of each reason why bytes do not open.

use crate::{Fault, OpenError, Section};

/// Each reason why bytes do not open says what happened and what to do, in two sentences.
///
/// Scenario: each of the six ways that bytes are not opened as a snapshot is written as text: a major of 2, where this reader reads 1; the section of the targets, out of its order; and 3 bytes after the last section of minor 0.
///
/// Expected behavior:
/// - each text is exactly the one below, each number, section and fault in its own place, and the last sentence of each saying to freeze the graph again.
#[test]
fn each_reason_why_bytes_do_not_open_says_what_happened_and_what_to_do() {
    let reasons = [
        OpenError::Unrecognised,
        OpenError::Unversioned,
        OpenError::UnknownMajor { major: 2 },
        OpenError::Corrupt,
        OpenError::Malformed {
            section: Section::OutTargets,
            fault: Fault::Unsorted,
        },
        OpenError::Trailing { minor: 0, bytes: 3 },
    ];

    let texts = reasons.map(|reason| reason.to_string());

    assert_eq!(
        texts,
        [
            "The bytes do not open with the signature of a snapshot, so they hold no graph. Freeze the graph again, and keep its bytes in place of these.",
            "The bytes end before they state the layout's version, so they hold no graph. Freeze the graph again, and keep its bytes in place of these.",
            "The snapshot is written in major 2 of the layout, and this reader reads major 1 alone. Freeze the graph again, and keep its bytes in place of these.",
            "The bytes do not hold their seal, so they were damaged. Freeze the graph again, and keep its bytes in place of these.",
            "The bytes hold their seal and are no snapshot of major 1: the section `OutTargets` is `Unsorted`. Freeze the graph again, and keep its bytes in place of these.",
            "The snapshot is written in version 1.0 of the layout, and 3 bytes follow its last section that the minor does not write. Freeze the graph again, and keep its bytes in place of these.",
        ]
    );
}
