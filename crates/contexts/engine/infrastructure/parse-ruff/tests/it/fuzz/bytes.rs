// SPDX-License-Identifier: MIT OR Apache-2.0
//! Byte strings of any value, drawn from seed 1.

use super::drawn::{Census, assert_answered};

/// No bytes make the extractor panic, and what it answers encodes and reads back.
///
/// Scenario: the extractor is given 1,200 byte strings of up to 95 bytes of any value, drawn from seed 1.
///
/// Expected behavior:
/// - the extractor answers every input, the same twice, with facts that encode and read back as written;
/// - some inputs are answered as not UTF-8, some as refused by the grammar and some as valid.
#[test]
fn no_bytes_make_the_extractor_panic_and_what_it_answers_reads_back() {
    let mut random = fastrand::Rng::with_seed(1);
    let mut census = Census::default();

    for _ in 0..1_200 {
        let length = random.usize(..96);
        let bytes: Vec<u8> = (0..length).map(|_| random.u8(..)).collect();
        census.count(&assert_answered(&bytes));
    }

    assert!(
        census.not_read > 0 && census.invalid > 0 && census.valid > 0,
        "{} {} {}",
        census.not_read,
        census.invalid,
        census.valid
    );
}
