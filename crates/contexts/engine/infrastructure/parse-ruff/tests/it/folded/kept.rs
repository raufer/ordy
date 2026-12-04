// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the facts keep of a folded value, once in each innermost enclosure,
//! and which computed strings are folded at all.

use super::{known, open, stated, values};
use crate::given::{at, function, read};

/// A folded string is kept once for each anchor and value in each innermost enclosure, where it is first written there.
///
/// Scenario: a module writes `f"p.{x}"` and `f"p.{y}"`, the same value twice; then a function `f` writes `f"p.{x}"` and `f"q.{x}"`; then the module writes `f"p.{z}"` again.
///
/// Expected behavior:
/// - the value of the prefix `p.` is kept at the top once, at line 1 column 1, and once in `f`, at line 4 column 5;
/// - the value of the prefix `q.` is kept in `f`, at line 5 column 5;
/// - nothing else is kept: how many times a value is written is not.
#[test]
fn a_folded_string_is_kept_once_for_each_value_in_each_innermost_enclosure() {
    let source = "f\"p.{x}\"\nf\"p.{y}\"\ndef f():\n    f\"p.{x}\"\n    f\"q.{x}\"\nf\"p.{z}\"\n";

    let found = stated(&read(source));

    assert_eq!(
        found,
        [
            (None, open("p.", ""), at(1, 1), vec![]),
            (None, open("p.", ""), at(4, 5), vec![function("f")]),
            (None, open("q.", ""), at(5, 5), vec![function("f")]),
        ]
    );
}

/// Only what may name a module is kept: the known strings that read as dotted names, and an open value whose prefix holds a dot and starts one.
///
/// Scenario: a module assigns `A` three times, to `"a.b"`, `"a b"` and `"c"`, and writes `f"{A}"`; then `f"ab{x}"`, of a prefix with no dot; `f"{x}.y"`, of a suffix alone; `f"{x}"`, any string; `f"a-b.{x}"` and `f"a.1{x}"`, of prefixes that start no dotted name; and `f"pkg.sub{x}"`, of a prefix that does.
///
/// Expected behavior:
/// - of the three strings of `A`, `a.b` alone is kept;
/// - the value of the prefix `pkg.sub` is kept;
/// - nothing else is kept.
#[test]
fn only_a_value_that_may_name_a_module_is_kept() {
    let source = "A = \"a.b\"\nA = \"a b\"\nA = \"c\"\nf\"{A}\"\nf\"ab{x}\"\nf\"{x}.y\"\nf\"{x}\"\nf\"a-b.{x}\"\nf\"a.1{x}\"\nf\"pkg.sub{x}\"\n";

    let found = values(source);

    assert_eq!(
        found,
        [(None, known(&["a.b"])), (None, open("pkg.sub", ""))]
    );
}

/// A computed string that is an operand of another is folded inside it, and one that stands anywhere else is folded on its own.
///
/// Scenario: a module writes `f"{f'a.{x}'}.b"`, an f-string in a field; `"d." + str(f"e.{x}")`, one as the argument of `str`; and `f"y z {h(f'c.{x}')}"`, one as the argument of a call in a field of an f-string whose text starts no dotted name.
///
/// Expected behavior:
/// - the first is one value, of the prefix `a.` and the suffix `.b`;
/// - the second is one value, of the prefix `d.e.`;
/// - in the third, the outer is not folded, and the inner is, of the prefix `c.`.
#[test]
fn a_computed_string_is_folded_on_its_own_where_it_is_no_operand_of_another() {
    let source = "f\"{f'a.{x}'}.b\"\n\"d.\" + str(f\"e.{x}\")\nf\"y z {h(f'c.{x}')}\"\n";

    let found = values(source);

    assert_eq!(
        found,
        [
            (None, open("a.", ".b")),
            (None, open("d.e.", "")),
            (None, open("c.", "")),
        ]
    );
}
