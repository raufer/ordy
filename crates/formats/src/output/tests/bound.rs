// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of a caller's text an output carries.

use crate::{ECHO, echo};

/// A text of 128 characters is carried whole, and a longer one as its first 128 characters and `…`.
///
/// Scenario: texts of 128, of 129 and of 300 characters, of a letter with an accent so that a character is more than one byte, are carried.
///
/// Expected behavior:
/// - the bound is 128 characters;
/// - the text of 128 characters is carried as it is;
/// - the texts of 129 and of 300 are each carried as their first 128 characters and `…`, 129 characters in all.
#[test]
fn a_text_is_carried_whole_up_to_128_characters_and_cut_past_them() {
    let whole = "é".repeat(128);
    let cut = format!("{whole}…");

    assert_eq!(ECHO, 128);
    assert_eq!(echo(&whole), whole);
    assert_eq!(echo(&"é".repeat(129)), cut);
    assert_eq!(echo(&"é".repeat(300)), cut);
    assert_eq!(cut.chars().count(), 129);
}
