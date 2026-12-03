// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fuel's count, which no file of a test can reach exactly.

use super::fuel::{BESIDES, Fuel, PER_BYTE};

/// The fuel of a file is 64 characters for each byte and 4,096 besides.
///
/// Scenario: the fuel of a file of 10 bytes, burned to its last character
/// and then by one more.
///
/// Expected behavior:
/// - it pays for 64 × 10 + 4,096 = 4,736 characters;
/// - it then pays for none, and is out.
#[test]
fn the_fuel_of_a_file_is_64_characters_a_byte_and_4096_besides() {
    let mut fuel = Fuel::of(10);

    assert_eq!(PER_BYTE * 10 + BESIDES, 4_736);
    assert!(fuel.burns(4_736));
    assert!(!fuel.out());
    assert!(!fuel.burns(1));
    assert!(fuel.out());
}
