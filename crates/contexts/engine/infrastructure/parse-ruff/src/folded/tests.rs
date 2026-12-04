// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fuel's count, which no file of a test can reach exactly, and what
//! the folding holds, which no fact shows.

use std::fmt::Write as _;

use super::forms::Folder;
use super::fuel::{BESIDES, Fuel, PER_BYTE};
use super::gather::Gather;
use crate::syntax::parse;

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

/// A name's value, folded once, is shared by every name that reads it, so that what the folding holds is at most what its fuel paid for.
///
/// Scenario: a module assigns `W` a value of 64 strings of 996 characters each, by six conditionals in a row, then `B0 = W` and each `B<k> = B<k-1>` up to `B10000`, with `f"m.{B<k>}"` after every 50th link, each of which reads the 50 links before it; every computed string is folded in the order of the text, as the extractor folds them. A copy of each name's value would hold 10,001 values of some 64,000 characters, 640 million, against a fuel of some 10 million for the file's 150,000 bytes.
///
/// Expected behavior:
/// - the names' values hold no more characters, each value counted once, than the fuel burned;
/// - they hold fewer than twice the characters of `W` and of the value of one computed string.
#[test]
fn a_name_s_value_is_shared_by_the_names_that_read_it() {
    let wide: Vec<String> = (0..6u8)
        .map(|at| {
            let one = char::from(b'a' + at).to_string().repeat(166);
            let other = char::from(b'n' + at).to_string().repeat(166);
            format!("('{one}' if c else '{other}')")
        })
        .collect();
    let mut text = format!("c = 1\nW = {}\nB0 = W\n", wide.join(" + "));
    for link in 1..=10_000 {
        writeln!(text, "B{link} = B{}", link - 1).unwrap();
        if link % 50 == 0 {
            writeln!(text, "f\"m.{{B{link}}}\"").unwrap();
        }
    }
    let tree = parse(&text);
    let mut gather = Gather::module(tree.statements());
    let mut candidates = std::mem::take(&mut gather.candidates);
    candidates.sort_by_key(|(start, _, _)| *start);
    let scopes = gather.scopes();
    let mut folder = Folder::new(&scopes, text.len());

    for (_, expression, scope) in candidates {
        folder.fold(expression, scope, 0);
    }

    let held = folder.held();
    let spent = Fuel::of(text.len()).left() - folder.fuel.left();
    assert!(held <= spent, "{held} > {spent}");
    assert!(held < 2 * 64 * 998, "{held}");
}
