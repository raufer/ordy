// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the three parts of a test's doc, on docs written by hand.

use super::{Lack, lacks, said};

/// A doc that holds the three parts in their order lacks nothing.
///
/// Scenario: a doc of a first line, a paragraph that opens with
/// `Scenario:` and runs over two lines, and `Expected behavior:` with two
/// items; then the same with white space before each line, as a docstring
/// holds it.
///
/// Expected behavior:
/// - neither doc lacks a part.
#[test]
fn a_doc_that_holds_the_three_parts_in_their_order_lacks_nothing() {
    let doc = [
        "What the test holds.",
        "",
        "Scenario: something is set up,",
        "over two lines.",
        "",
        "Expected behavior:",
        "- one outcome;",
        "- another.",
    ];
    let indented: Vec<String> = doc.iter().map(|line| format!("    {line}")).collect();
    let indented: Vec<&str> = indented.iter().map(String::as_str).collect();

    assert_eq!(lacks(&doc), []);
    assert_eq!(lacks(&indented), []);
}

/// Each part that a doc lacks is found, and several at once.
///
/// Scenario: docs that lack, in turn: the first line; the paragraph of the
/// scenario; the label of what is expected; an item under that label; the
/// order of the two labels; a scenario whose label opens no paragraph; and
/// every part, a doc of one empty line.
///
/// Expected behavior:
/// - each doc lacks the one part named, the label that opens no paragraph
///   counting as no scenario;
/// - an item that stands above `Expected behavior:` is no item of it;
/// - the empty doc lacks its first line, its scenario and what is expected.
#[test]
fn each_part_that_a_doc_lacks_is_found_and_several_at_once() {
    let whole = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
    ];
    let without = |at: usize, line: &'static str| {
        let mut doc = whole.to_vec();
        if let Some(slot) = doc.get_mut(at) {
            *slot = line;
        }
        lacks(&doc)
    };

    assert_eq!(without(0, ""), [Lack::FirstLine]);
    assert_eq!(without(2, "What is set up: x."), [Lack::Scenario]);
    assert_eq!(without(4, "Expected:"), [Lack::Expected]);
    assert_eq!(without(5, "y."), [Lack::Item]);
    assert_eq!(
        lacks(&[
            "First.",
            "",
            "Expected behavior:",
            "- y.",
            "",
            "Scenario: x."
        ]),
        [Lack::Order]
    );
    assert_eq!(
        lacks(&["First.", "Scenario: x.", "", "Expected behavior:", "- y."]),
        [Lack::Scenario]
    );
    assert_eq!(
        lacks(&[
            "First.",
            "- y.",
            "",
            "Scenario: x.",
            "",
            "Expected behavior:"
        ]),
        [Lack::Item]
    );
    assert_eq!(
        lacks(&[""]),
        [Lack::FirstLine, Lack::Scenario, Lack::Expected]
    );
}

/// A finding names every part that the doc lacks, in one sentence.
///
/// Scenario: a test named `t` whose doc lacks one part, each in turn; two
/// parts; three parts; its order alone; and an item and its order at once.
///
/// Expected behavior:
/// - one part is named after "holds";
/// - several are joined by commas, and the last by "and";
/// - the order is its own clause, after the parts when there are any;
/// - a doc that lacks nothing gives no sentence.
#[test]
fn a_finding_names_every_part_that_the_doc_lacks_in_one_sentence() {
    let of = |lacks: &[Lack]| said("t", lacks).unwrap_or_default();

    assert_eq!(
        of(&[Lack::FirstLine]),
        "The doc of the test `t` holds no first line that says what the test holds."
    );
    assert_eq!(
        of(&[Lack::Scenario]),
        "The doc of the test `t` holds no paragraph that opens with `Scenario:`."
    );
    assert_eq!(
        of(&[Lack::Expected]),
        "The doc of the test `t` holds no `Expected behavior:` list."
    );
    assert_eq!(
        of(&[Lack::Item]),
        "The doc of the test `t` holds no item under `Expected behavior:`."
    );
    assert_eq!(
        of(&[Lack::Scenario, Lack::Expected]),
        "The doc of the test `t` holds no paragraph that opens with `Scenario:` and no `Expected behavior:` list."
    );
    assert_eq!(
        of(&[Lack::FirstLine, Lack::Scenario, Lack::Expected]),
        "The doc of the test `t` holds no first line that says what the test holds, no paragraph that opens with `Scenario:` and no `Expected behavior:` list."
    );
    assert_eq!(
        of(&[Lack::Order]),
        "The doc of the test `t` states `Expected behavior:` before `Scenario:`."
    );
    assert_eq!(
        of(&[Lack::Item, Lack::Order]),
        "The doc of the test `t` holds no item under `Expected behavior:`, and states `Expected behavior:` before `Scenario:`."
    );
    assert_eq!(said("t", &[]), None);
}

/// A label inside a code fence, a second label with text after it, and a
/// first line that is itself a label are each found.
///
/// Scenario: a doc whose three parts all stand inside a code fence under a
/// first line; a doc whose `Expected behavior:` carries text on its own
/// line; and a doc whose first line opens with `Scenario:`.
///
/// Expected behavior:
/// - the fenced doc lacks its scenario and what is expected: a line in a
///   fence is no label;
/// - the label with text after it is no label: the doc lacks what is
///   expected;
/// - the first line that is a label is no first line, and opens no
///   paragraph: the doc lacks its first line and its scenario.
#[test]
fn a_label_in_a_fence_a_label_with_text_after_it_and_a_first_line_that_is_a_label_are_found() {
    let fenced = [
        "First.",
        "",
        "```text",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
        "```",
    ];
    let trailing = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior: y.",
        "- z.",
    ];
    let label_first = ["Scenario: x.", "", "Expected behavior:", "- y."];

    assert_eq!(lacks(&fenced), [Lack::Scenario, Lack::Expected]);
    assert_eq!(lacks(&trailing), [Lack::Expected]);
    assert_eq!(lacks(&label_first), [Lack::FirstLine, Lack::Scenario]);
}

/// A code fence hides its own lines, and no line after it closes.
///
/// Scenario: a doc of a first line, a closed code fence that holds an
/// example, then the scenario and what is expected; and the same doc
/// without the line that closes the fence.
///
/// Expected behavior:
/// - the first doc lacks nothing: the parts after the fence are read;
/// - the second lacks its scenario and what is expected: a fence that
///   never closes holds the rest of the doc.
#[test]
fn a_code_fence_hides_its_own_lines_and_no_line_after_it_closes() {
    let closed = [
        "First.",
        "",
        "```text",
        "an example",
        "```",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
    ];
    let open = [
        "First.",
        "",
        "```text",
        "an example",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
    ];

    assert_eq!(lacks(&closed), []);
    assert_eq!(lacks(&open), [Lack::Scenario, Lack::Expected]);
}

/// A code block of any kind holds no label and no item, and what only looks
/// like a fence opens and closes none.
///
/// Scenario: four docs: one whose parts stand inside a fence of tildes; one
/// whose parts are indented as a code block; one that holds, before its
/// parts, a fence of four backticks around a line of three; and one whose
/// second paragraph opens with inline code in three backticks.
///
/// Expected behavior:
/// - the doc in the fence of tildes and the indented one each lack their
///   scenario and what is expected;
/// - the two others lack nothing: a line of three backticks closes no fence
///   of four, and inline code opens none.
#[test]
fn a_code_block_of_any_kind_holds_no_label_and_inline_code_opens_no_fence() {
    let tildes = [
        "First.",
        "",
        "~~~text",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
        "~~~",
    ];
    let indented = [
        "First.",
        "",
        "    Scenario: x.",
        "",
        "    Expected behavior:",
        "    - y.",
    ];
    let four = [
        "First.",
        "",
        "````text",
        "```",
        "````",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
    ];
    let inline = [
        "First.",
        "",
        "```x``` opens this line.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
    ];

    assert_eq!(lacks(&tildes), [Lack::Scenario, Lack::Expected]);
    assert_eq!(lacks(&indented), [Lack::Scenario, Lack::Expected]);
    assert_eq!(lacks(&four), []);
    assert_eq!(lacks(&inline), []);
}

/// Only the blocks at the top of a doc are judged, and the list is the block
/// after its label.
///
/// Scenario: four docs: one whose scenario stands in a block quote; one
/// whose `Expected behavior:` stands in a list item; one whose list stands a
/// paragraph below its label; and one with an empty line between the label
/// and its list.
///
/// Expected behavior:
/// - the quoted scenario is no scenario, and the label in a list item is no
///   label;
/// - the list a paragraph below its label is no list of it: the doc lacks an
///   item;
/// - an empty line between the label and its list changes nothing.
#[test]
fn only_the_blocks_at_the_top_are_judged_and_the_list_is_the_block_after_its_label() {
    let quoted = [
        "First.",
        "",
        "> Scenario: x.",
        "",
        "Expected behavior:",
        "- y.",
    ];
    let in_an_item = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "- Expected behavior:",
        "  - y.",
    ];
    let below = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "",
        "Another paragraph.",
        "",
        "- y.",
    ];
    let apart = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "",
        "- y.",
    ];

    assert_eq!(lacks(&quoted), [Lack::Scenario]);
    assert_eq!(lacks(&in_an_item), [Lack::Expected]);
    assert_eq!(lacks(&below), [Lack::Item]);
    assert_eq!(lacks(&apart), []);
}

/// The list under `Expected behavior:` is one of `- ` items, and its label
/// stands alone in its paragraph.
///
/// Scenario: three docs whose three parts stand in their order: one whose
/// items open with `*`, one whose items are numbered, and one whose label is
/// followed by a line of words in its own paragraph, the list a blank line
/// below.
///
/// Expected behavior:
/// - each lacks an item under `Expected behavior:`, and nothing else.
#[test]
fn the_list_is_of_dash_items_and_its_label_stands_alone_in_its_paragraph() {
    let starred = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "* y.",
    ];
    let numbered = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "1. y.",
    ];
    let crowded = [
        "First.",
        "",
        "Scenario: x.",
        "",
        "Expected behavior:",
        "and more words",
        "",
        "- y.",
    ];

    assert_eq!(lacks(&starred), [Lack::Item]);
    assert_eq!(lacks(&numbered), [Lack::Item]);
    assert_eq!(lacks(&crowded), [Lack::Item]);
}
