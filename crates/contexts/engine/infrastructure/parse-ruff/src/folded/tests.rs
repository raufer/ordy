// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fuel's count, which no file of a test can reach exactly, and what
//! the folding holds, which no fact shows.

use std::fmt::Write as _;

use super::forms::Folder;
use super::fuel::{BESIDES, Fuel, PER_BYTE};
use super::gather::Gather;
use super::scopes::COMPARED;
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

/// Returns how many strings and bytes the names' values of the file `text`
/// hold once each of its computed strings is folded in the order of the
/// text, as the extractor folds them, and how many bytes the fuel burned.
fn folded(text: &str) -> (u64, u64, u64) {
    let tree = parse(text);
    let mut gather = Gather::module(tree.statements());
    let mut candidates = std::mem::take(&mut gather.candidates);
    candidates.sort_by_key(|(start, _, _)| *start);
    let scopes = gather.scopes();
    let mut folder = Folder::new(&scopes, text.len());
    for (_, expression, scope) in candidates {
        folder.fold(expression, scope, 0);
    }
    let (strings, bytes) = folder.held();
    (
        strings,
        bytes,
        Fuel::of(text.len()).left() - folder.fuel.left(),
    )
}

/// What holding a string costs at the least beside its bytes: the string
/// itself and the pointer to it.
const HELD: u64 = 2 * std::mem::size_of::<String>() as u64;

/// A name's value, folded once, is shared by every name that reads it, so that what the folding holds is at most what its fuel paid for.
///
/// Scenario: a module assigns `W` a value of 64 strings of 996 characters each, by six conditionals in a row, then `B0 = W` and each `B<k> = B<k-1>` up to `B10000`, with `f"m.{B<k>}"` after every 50th link, each of which reads the 50 links before it; every computed string is folded in the order of the text. A copy of each name's value would hold 10,001 values of some 64,000 bytes, 640 million, against a fuel of some 10 million for the file's 150,000 bytes.
///
/// Expected behavior:
/// - the names' values, each value counted once, hold no more bytes than the fuel burned, each string counted with what holding it costs beside its bytes;
/// - they hold fewer than twice the bytes of `W` and of the value of one computed string.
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

    let (strings, bytes, spent) = folded(&text);

    assert!(
        bytes + strings * HELD <= spent,
        "{strings} strings of {bytes} bytes > {spent}"
    );
    assert!(bytes < 2 * 64 * 998, "{bytes}");
}

/// A string weighs what holding it costs whatever its length, so that values of many short strings are held no more than the fuel pays for.
///
/// Scenario: a module builds `A99`, a value of 100 strings of one character of three bytes each, by a chain of conditionals with `f"m.{A<k>}"` after every 20th, then `B0 = A99 + ""` and each `B<k> = B<k-1> + ""` up to `B20000`, each a value of its own, with `f"m.{B<k>}"` after every 20th link, so that each reads no deeper than the bound. Counted by their bytes alone, the 20,000 values would cost some 6 million bytes, well within the fuel of the file's 450,000 bytes, while holding them costs more than 50 bytes a string, 100 million.
///
/// Expected behavior:
/// - the names' values hold no more bytes than the fuel burned, each string counted with what holding it costs beside its bytes: the fuel runs out first, and the values after it are any string.
#[test]
fn a_string_weighs_what_holding_it_costs() {
    let mut text = String::from("c = 1\nA0 = '\u{4e00}'\n");
    for at in 1..100 {
        let next = char::from_u32(0x4e00 + at).unwrap();
        writeln!(text, "A{at} = A{} if c else '{next}'", at - 1).unwrap();
        if at % 20 == 0 {
            writeln!(text, "f\"m.{{A{at}}}\"").unwrap();
        }
    }
    text.push_str("B0 = A99 + ''\n");
    for link in 1..=20_000 {
        writeln!(text, "B{link} = B{} + ''", link - 1).unwrap();
        if link % 20 == 0 {
            writeln!(text, "f\"m.{{B{link}}}\"").unwrap();
        }
    }

    let (strings, bytes, spent) = folded(&text);

    assert!(
        bytes + strings * HELD <= spent,
        "{strings} strings of {bytes} bytes > {spent}"
    );
}

/// The names that a scope declares `global` or `nonlocal` are looked up in a set, never looked through.
///
/// Scenario: a function `f` declares 4,000 names `global` in one statement, assigns each a string and writes `f"{n0}.x"`; a function `g` assigns 4,000 names, and its inner function `h` declares them all `nonlocal`, assigns each and writes `f"{m0}.y"`; the file is gone through and its computed strings folded, two declared names being counted each time they are compared.
///
/// Expected behavior:
/// - two declared names are compared at most twice for each of the 16,000 bindings and reads, where looking each through the names declared would compare some 32 million.
#[test]
fn a_declared_name_is_looked_up_in_a_set() {
    let names =
        |letter: char| -> Vec<String> { (0..4_000).map(|at| format!("{letter}{at}")).collect() };
    let assigned = |names: &[String], indent: &str| -> String {
        names
            .iter()
            .map(|name| format!("{indent}{name} = \"a.b\"\n"))
            .collect::<Vec<_>>()
            .concat()
    };
    let (globals, nonlocals) = (names('n'), names('m'));
    let text = format!(
        "def f():\n    global {}\n{}    f\"{{n0}}.x\"\ndef g():\n{}    def h():\n        nonlocal {}\n{}        f\"{{m0}}.y\"\n",
        globals.join(", "),
        assigned(&globals, "    "),
        assigned(&nonlocals, "    "),
        nonlocals.join(", "),
        assigned(&nonlocals, "        "),
    );
    COMPARED.with(|compared| compared.set(0));

    folded(&text);

    let compared = COMPARED.with(std::cell::Cell::get);
    assert!(compared <= 2 * 16_000, "{compared}");
}
