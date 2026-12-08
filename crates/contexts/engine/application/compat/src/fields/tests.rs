// SPDX-License-Identifier: MIT OR Apache-2.0
//! A layer's text parsed as import-linter 2.15's `LayerField` parses it: its elements split by `|` or by `:`, each optional in brackets, and a mixture refused.

use super::{Layer, Tail, layer};

/// Returns the elements of `names`, each optional where its name is in
/// brackets.
fn tails(names: &[&str]) -> Vec<Tail> {
    names
        .iter()
        .map(|name| {
            let bare = name.trim_start_matches('(').trim_end_matches(')');
            Tail {
                name: bare.to_owned(),
                optional: bare != *name,
            }
        })
        .collect()
}

/// Returns the independent layer of `names`.
fn independent(names: &[&str]) -> Layer {
    Layer {
        tails: tails(names),
        independent: true,
    }
}

/// Returns the layer of `names`, not independent.
fn joined(names: &[&str]) -> Layer {
    Layer {
        tails: tails(names),
        independent: false,
    }
}

/// A layer's text gives its elements, each optional where it is in brackets, and whether they are independent.
///
/// Scenario: the texts of import-linter's `test_layer_field`: one element, one in brackets, three split by `|` with spaces, one of them in brackets, and the same split by `:`; each parsed.
///
/// Expected behavior:
/// - each gives its elements in order, each optional where it is in brackets, with no space around its name;
/// - elements split by `|`, or one alone, are independent, and those split by `:` are not.
#[test]
fn a_layer_s_text_gives_its_elements_and_whether_they_are_independent() {
    let cases = [
        ("one", independent(&["one"])),
        ("(one)", independent(&["(one)"])),
        (
            "one | two |    three",
            independent(&["one", "two", "three"]),
        ),
        (
            "one | (two) | three",
            independent(&["one", "(two)", "three"]),
        ),
        ("one : two :    three", joined(&["one", "two", "three"])),
        ("one : (two) : three", joined(&["one", "(two)", "three"])),
    ];

    for (text, expected) in cases {
        assert_eq!(layer(text), Ok(expected), "{text}");
    }
}

/// A layer whose elements are split by both `|` and `:` is refused, in import-linter's words.
///
/// Scenario: the text `one | two : three` parsed as a layer.
///
/// Expected behavior:
/// - it is refused with "Layer cannot have a mixture of independent and non-independent elements.".
#[test]
fn a_layer_split_by_both_signs_is_refused() {
    let parsed = layer("one | two : three");

    assert_eq!(
        parsed,
        Err("Layer cannot have a mixture of independent and non-independent elements.".to_owned())
    );
}
