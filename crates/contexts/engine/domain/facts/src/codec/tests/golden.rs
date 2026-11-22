// SPDX-License-Identifier: MIT OR Apache-2.0
//! The bytes of facts, each written out by hand from postcard's wire format
//! (its specification, version 1): a varint of seven bits to a byte, the
//! low bits first; a text as the varint of its length and its UTF-8; a list
//! as the varint of its length and its items; an option as `0`, or `1` and
//! its value; a `bool` as `0` or `1`; an alternative as the varint of its
//! index, in the order that its type declares, then its fields; a struct
//! as its fields in order; the content id as its 32 bytes. Each seal is
//! the first 8 bytes of the SHA-256 of the version and of every byte after
//! the seal, as Python's `hashlib` gives it for the bytes written out here.

use super::plugin::{
    LATIN, LATIN_ID, NESTED, NESTED_ID, OPEN, OPEN_ID, PLUGIN, PLUGIN_ID, hex, latin, nested, open,
    plugin,
};

/// The seal of [`PLUGIN`]'s facts.
const PLUGIN_SEAL: &str = "c8cb9a934bfbccd0";

/// The seal of [`LATIN`]'s facts.
const LATIN_SEAL: &str = "76358b5521a84ed2";

/// The seal of [`OPEN`]'s facts.
const OPEN_SEAL: &str = "e6775651ae7116a2";

/// The seal of [`NESTED`]'s facts.
const NESTED_SEAL: &str = "f9ea5c9be4271fd0";
use crate::Facts;

/// Returns the parts, one after the other.
fn joined(parts: &[&[u8]]) -> Vec<u8> {
    parts.concat()
}

/// Returns a text's bytes as postcard writes them: the length, under 128 here, then the text.
fn text(text: &str) -> Vec<u8> {
    let mut bytes = vec![u8::try_from(text.len()).unwrap()];
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

/// The bytes of the guards around `def check`: `Try(Else)` of a statement
/// with a `finally`, `With`, `For`, `While`, `Match`, `If`, each as
/// `Within::Guard`, index 1, then its own index.
const AROUND_CHECK: [u8; 15] = [
    0x06, // six of them
    0x01, 0x01, 0x02, 0x01, // Guard, Try, Else, with a finally
    0x01, 0x03, // Guard, With
    0x01, 0x04, // Guard, For
    0x01, 0x05, // Guard, While
    0x01, 0x06, // Guard, Match
    0x01, 0x02, // Guard, If
];

/// Returns the bytes of [`PLUGIN`]'s definitions.
fn definitions() -> Vec<u8> {
    let mut load = vec![0x01, 0x00, 0x00]; // one: Body, Class
    load.extend(text("Plugin"));
    joined(&[
        &[0x07], // seven definitions
        &[0x02], // Assignment
        &text("SEP"),
        &[0x07, 0x01, 0x00], // line 7, column 1, within nothing
        &[0x00],             // Class
        &text("Plugin"),
        &[0x09, 0x07, 0x00], // line 9, column 7, within nothing
        &[0x01],             // Function
        &text("load"),
        &[0x0a, 0x09], // line 10, column 9
        &load,
        &[0x01], // Function
        &text("check"),
        &[0x1b, 0x21], // line 27, column 33
        &AROUND_CHECK,
        &[0x02], // Assignment
        &text("__all__"),
        &[0x1e, 0x05],             // line 30, column 5
        &[0x01, 0x01, 0x01, 0x03], // one: Guard, Try, Finally
        &[0x02],                   // Assignment
        &text("__all__"),
        &[0x1f, 0x01, 0x00], // line 31, column 1, within nothing
        &[0x02],             // Assignment
        &text("__lazy_modules__"),
        &[0x20, 0x01, 0x00], // line 32, column 1, within nothing
    ])
}

/// Returns the bytes of [`PLUGIN`]'s first five imports.
fn imports_to_pickle() -> Vec<u8> {
    joined(&[
        &[0x09], // nine imports
        &[0x00], // Module
        &text("os.path"),
        &[0x01], // an alias
        &text("p"),
        &[0x02, 0x01, 0x00, 0x00], // line 2, column 1, within nothing, not lazy
        &[0x01, 0x07, 0x07],       // used while loading at line 7, column 7
        &[0x01, 0x01, 0x02, 0x00], // Name, Relative, level 2, no module
        &text("sibling"),
        &[0x00],                   // no alias
        &[0x03, 0x01, 0x00, 0x00], // line 3, column 1, within nothing, not lazy
        &[0x01, 0x1e, 0x1b],       // used while loading at line 30, column 27
        &[0x02, 0x01, 0x01, 0x01], // Star, Relative, level 1, a module
        &text("pkg"),
        &[0x04, 0x01, 0x00, 0x00, 0x00], // line 4, column 1, within nothing, not lazy, unused
        &[0x01, 0x00],                   // Name, Absolute
        &text("json"),
        &text("loads"),
        &[0x00],                         // no alias
        &[0x05, 0x01, 0x00, 0x01, 0x00], // line 5, column 1, within nothing, lazy, unused
        &[0x00],                         // Module
        &text("pickle"),
        &[0x00, 0x0b, 0x09], // no alias, line 11, column 9
        &[0x02, 0x00, 0x00], // two: Body, Class
        &text("Plugin"),
        &[0x00, 0x02], // Body, Method
        &text("load"),
        &[0x00, 0x00], // not lazy, unused
    ])
}

/// Returns the bytes of [`PLUGIN`]'s last four imports.
fn imports_from_typing() -> Vec<u8> {
    let mut re = AROUND_CHECK.to_vec();
    re[0] = 0x07; // seven: the six guards, then the body of `check`
    re.extend([0x00, 0x01]); // Body, Function
    re.extend(text("check"));
    joined(&[
        &[0x01, 0x00], // Name, Absolute
        &text("typing"),
        &text("Any"),
        &[0x00, 0x0e, 0x05], // no alias, line 14, column 5
        &[0x01, 0x01, 0x00], // one: Guard, TypeChecking
        &[0x00, 0x00],       // not lazy, unused
        &[0x00],             // Module
        &text("tomllib"),
        &[0x00, 0x11, 0x05],             // no alias, line 17, column 5
        &[0x01, 0x01, 0x01, 0x00, 0x01], // one: Guard, Try, Try, with a finally
        &[0x00, 0x00],                   // not lazy, unused
        &[0x00],                         // Module
        &text("tomli"),
        &[0x01], // an alias
        &text("tomllib"),
        &[0x13, 0x05],                   // line 19, column 5
        &[0x01, 0x01, 0x01, 0x01, 0x01], // one: Guard, Try, Except, with a finally
        &[0x00, 0x00],                   // not lazy, unused
        &[0x00],                         // Module
        &text("re"),
        &[0x00, 0x1c, 0x21], // no alias, line 28, column 33
        &re,
        &[0x00, 0x00], // not lazy, unused
    ])
}

/// Returns the bytes of [`PLUGIN`]'s facts.
fn plugin_bytes() -> Vec<u8> {
    joined(&[
        &[0x01, 0x00], // version 1.0
        &hex(PLUGIN_SEAL),
        &[0x07], // extractor 7
        &hex(PLUGIN_ID),
        &[0x00, 0x00], // Valid, no cap
        &definitions(),
        &imports_to_pickle(),
        &imports_from_typing(),
        &[0x01, 0x20, 0x01, 0x00, 0x00], // one: line 32, column 1, no guard, Sets
        &[0x01],                         // one name
        &text("json"),
        &[0x00],                   // Whole
        &[0x02, 0x1e, 0x05],       // two: line 30, column 5
        &[0x01, 0x01, 0x03, 0x00], // one guard: Try, Finally; Sets
        &[0x01],                   // one name
        &text("Plugin"),
        &[0x01],                   // Partial
        &[0x1f, 0x01, 0x00, 0x01], // line 31, column 1, no guard, Extends
        &[0x01],                   // one name
        &text("SEP"),
        &[0x00], // Whole
    ])
}

/// Facts are written as the version, the seal, then each field in the order of its type, in postcard's wire format.
///
/// Scenario: the facts of a module of 663 bytes that writes each form of import, each body, each guard, each clause of a `try` statement that has a `finally`, each kind of definition, the three assignments to its lists of names among them, and two changes of a list of names are built by hand and encoded; the bytes expected are written out from the wire format, field by field.
///
/// Expected behavior:
/// - the module holds 663 bytes;
/// - the bytes are exactly those written out below, 392 of them, the seal among them;
/// - they read back as the facts that wrote them.
#[test]
fn facts_are_written_as_the_version_the_seal_then_each_field_in_the_order_of_its_type() {
    let facts = plugin();
    let expected = plugin_bytes();

    let encoded = facts.encode().unwrap();

    assert_eq!(PLUGIN.len(), 663);
    assert_eq!(encoded, expected);
    assert_eq!(encoded.len(), 392);
    assert_eq!(Facts::decode(&encoded), Ok(facts));
}

/// Each parse status and a cap are written as their index and their fields.
///
/// Scenario: the facts of three files are built by hand and encoded: one that is not UTF-8 from its eleventh byte, one that the grammar refuses on its first line, and one whose import an extractor bounded at one guard left out on line 3.
///
/// Expected behavior:
/// - the first is `NotUtf8`, index 1, with offset 10, and holds nothing else;
/// - the second is `Invalid`, index 2, with one place, line 1 and the parser's words;
/// - the third is `Valid` with one cap, `Depth`, index 0, bound 1 and line 3;
/// - each is 50, 74 and 52 bytes, its seal among them;
/// - each reads back as the facts that wrote it.
#[test]
fn each_parse_status_and_a_cap_are_written_as_their_index_and_their_fields() {
    let nothing: &[u8] = &[0x00, 0x00, 0x00, 0x00];
    let latin_bytes = joined(&[
        &[0x01, 0x00],
        &hex(LATIN_SEAL),
        &[0x07],
        &hex(LATIN_ID),
        &[0x01, 0x0a, 0x00], // NotUtf8 at 10, no cap
        nothing,
    ]);
    let open_bytes = joined(&[
        &[0x01, 0x00],
        &hex(OPEN_SEAL),
        &[0x07],
        &hex(OPEN_ID),
        &[0x02, 0x01, 0x01], // Invalid, one place, line 1
        &text("Expected a module name"),
        &[0x00], // no cap
        nothing,
    ]);
    let nested_bytes = joined(&[
        &[0x01, 0x00],
        &hex(NESTED_SEAL),
        &[0x07],
        &hex(NESTED_ID),
        &[0x00, 0x01, 0x00, 0x01, 0x03], // Valid, one cap: Depth, bound 1, line 3
        nothing,
    ]);

    let encoded = [latin(), open(), nested()].map(|facts| facts.encode().unwrap());

    assert_eq!((LATIN.len(), OPEN.len(), NESTED.len()), (12, 9, 33));
    assert_eq!(encoded[0], latin_bytes);
    assert_eq!(encoded[1], open_bytes);
    assert_eq!(encoded[2], nested_bytes);
    assert_eq!(encoded.each_ref().map(Vec::len), [50, 74, 52]);
    assert_eq!(Facts::decode(&encoded[0]), Ok(latin()));
    assert_eq!(Facts::decode(&encoded[1]), Ok(open()));
    assert_eq!(Facts::decode(&encoded[2]), Ok(nested()));
}
