// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the reader of blocks gives of a guide: each block's kind, line,
//! section and text, its code spans, the bold text it opens with, and the
//! lines of a code block.

use pulldown_cmark::Options;

use super::{Block, Kind, SPAN, read};

/// The blocks of `text`, read with no option of the parser.
fn plain(text: &str) -> Vec<Block> {
    read(text, Options::empty())
}

/// The kind, the line, the section and the text of each block.
fn told(blocks: &[Block]) -> Vec<(Kind, u32, &str, &str)> {
    blocks
        .iter()
        .map(|block| {
            (
                block.kind,
                block.line,
                block.section.as_str(),
                block.text.as_str(),
            )
        })
        .collect()
}

/// Each block has its kind, its line, the section it stands under, and its text as it renders.
///
/// Scenario: a guide of a header line, `## Rules` with a list of two items, and `## Commands` with a third-level heading and a paragraph under it.
///
/// Expected behavior:
/// - the header is a paragraph on line 1, under no section;
/// - each second-level heading is a block of its own, which stands under the section before it;
/// - the two items stand on lines 5 and 6 under `Rules`, each with its text;
/// - the third-level heading and the paragraph after it stand under `Commands`.
#[test]
fn each_block_has_its_kind_its_line_its_section_and_its_text() {
    let blocks = plain(
        "A part.\n\n## Rules\n\n- first item\n- second item\n\n## Commands\n\n### More\n\nLast words.\n",
    );

    assert_eq!(
        told(&blocks),
        [
            (Kind::Paragraph, 1, "", "A part."),
            (Kind::Heading(2), 3, "", "Rules"),
            (Kind::Item, 5, "Rules", "first item"),
            (Kind::Item, 6, "Rules", "second item"),
            (Kind::Heading(2), 8, "Rules", "Commands"),
            (Kind::Heading(3), 10, "Commands", "More"),
            (Kind::Paragraph, 12, "Commands", "Last words."),
        ]
    );
}

/// A first-level heading ends the section in force.
///
/// Scenario: a paragraph under `## Rules`, then a first-level heading and a paragraph after it.
///
/// Expected behavior:
/// - the paragraph before the first-level heading stands under `Rules`;
/// - the paragraph after it stands under no section.
#[test]
fn a_first_level_heading_ends_the_section_in_force() {
    let blocks = plain("## Rules\n\nInside.\n\n# Title\n\nOutside.\n");

    assert_eq!(
        told(&blocks),
        [
            (Kind::Heading(2), 1, "", "Rules"),
            (Kind::Paragraph, 3, "Rules", "Inside."),
            (Kind::Heading(1), 5, "Rules", "Title"),
            (Kind::Paragraph, 7, "", "Outside."),
        ]
    );
}

/// A code span is one mark in the text, with its own line, and a line break inside a paragraph is one space.
///
/// Scenario: a paragraph of two lines, with a code span on each, the first between the words `coming` and `soon`.
///
/// Expected behavior:
/// - the text holds one mark for each span, so that `coming` and `soon` do not stand side by side, and one space for the line break;
/// - each span is kept with the line it stands on;
/// - a byte of the second line is on line 2, and one of the first on line 1.
#[test]
fn a_code_span_is_one_mark_in_the_text_and_a_line_break_is_one_space() {
    let blocks = plain("coming `x` soon\nand `y` here\n");

    let [block] = blocks.as_slice() else {
        panic!("one paragraph, and the reader gave {}", blocks.len());
    };
    assert_eq!(block.text, format!("coming {SPAN} soon and {SPAN} here"));
    assert_eq!(block.spans, [(1, "x".to_owned()), (2, "y".to_owned())]);
    let second = block
        .text
        .find("and")
        .expect("the second line's first word");
    assert_eq!(block.line_at(second), 2);
    assert_eq!(block.line_at(0), 1);
}

/// A code block keeps its lines as they are written, each with its number, fenced or indented.
///
/// Scenario: a fenced block of two lines whose fence stands on line 3, then an indented block of two lines from line 8.
///
/// Expected behavior:
/// - each is one block of code, and neither is prose;
/// - the fenced block's lines are numbered 4 and 5, and the indented block's 8 and 9, each with its text.
#[test]
fn a_code_block_keeps_its_lines_each_with_its_number() {
    let blocks = plain(
        "Run it.\n\n```sh\ncargo xtask verify  # what\ncargo test\n```\n\n    indented one\n    indented two\n",
    );

    let code: Vec<Vec<(u32, &str)>> = blocks
        .iter()
        .filter(|block| block.kind == Kind::Code)
        .map(Block::lines)
        .collect();
    assert_eq!(
        code,
        [
            vec![(4, "cargo xtask verify  # what"), (5, "cargo test")],
            vec![(8, "indented one"), (9, "indented two")],
        ]
    );
    assert_eq!(
        blocks
            .iter()
            .filter(|block| block.kind != Kind::Code)
            .count(),
        1
    );
}

/// Front matter is a block of its own when the parser is asked for it, and a heading when it is not.
///
/// Scenario: an index that opens with two keys between `---` lines, read with the parser's front matter and then without it.
///
/// Expected behavior:
/// - asked for, the first block is the front matter, on line 1, and its text is the two lines between the `---` lines;
/// - not asked for, no block is front matter, and the two lines are read as a second-level heading.
#[test]
fn front_matter_is_a_block_of_its_own_when_the_parser_is_asked_for_it() {
    let index = "---\nname: x\ndescription: y\n---\n\nText.\n";

    let asked = read(index, Options::ENABLE_YAML_STYLE_METADATA_BLOCKS);
    let unasked = plain(index);

    assert_eq!(
        told(&asked),
        [
            (Kind::Front, 1, "", "name: x\ndescription: y\n"),
            (Kind::Paragraph, 6, "", "Text."),
        ]
    );
    assert_eq!(
        asked.first().map(Block::lines),
        Some(vec![(2, "name: x"), (3, "description: y")])
    );
    assert_eq!(
        told(&unasked).first(),
        Some(&(Kind::Heading(2), 2, "", "name: x description: y"))
    );
}

/// An item's text is its first paragraph, its depth the lists it stands in, and its bold text what it opens with.
///
/// Scenario: a list of four items: one that opens with a bold word and a colon; one whose bold word comes after other text; a loose one, written with a blank line before a second paragraph, that opens with a bold word; and under it a nested item that opens with a bold word.
///
/// Expected behavior:
/// - the first and the third open with their bold word, and the second with none;
/// - the second paragraph of the loose item is a block of its own, at the item's depth, and no item;
/// - the nested item stands two lists deep, and opens with its bold word.
#[test]
fn an_item_has_its_first_paragraph_its_depth_and_the_bold_text_it_opens_with() {
    let blocks = plain(
        "- **row**: a folder\n- a **late** word\n- **loose**: first\n\n  second paragraph\n  - **deep**: nested\n",
    );

    let seen: Vec<(Kind, usize, Option<&str>, &str)> = blocks
        .iter()
        .map(|block| {
            (
                block.kind,
                block.depth,
                block.strong.as_deref(),
                block.text.as_str(),
            )
        })
        .collect();
    assert_eq!(
        seen,
        [
            (Kind::Item, 1, Some("row"), "row: a folder"),
            (Kind::Item, 1, None, "a late word"),
            (Kind::Item, 1, Some("loose"), "loose: first"),
            (Kind::Paragraph, 1, None, "second paragraph"),
            (Kind::Item, 2, Some("deep"), "deep: nested"),
        ]
    );
}

/// Bold text that holds a code span keeps the span's mark, and raw HTML is no text.
///
/// Scenario: an item that opens with a bold code span, and a paragraph that holds a tag of raw HTML between two words.
///
/// Expected behavior:
/// - the item's bold text is the one mark of the span;
/// - the paragraph's text is its two words with nothing of the tag.
#[test]
fn bold_text_keeps_a_span_s_mark_and_raw_html_is_no_text() {
    let blocks = plain("- **`port`**: a word\n\nbefore <br> after\n");

    assert_eq!(
        blocks.first().and_then(|block| block.strong.clone()),
        Some(SPAN.to_string())
    );
    assert_eq!(
        blocks.last().map(|block| block.text.as_str()),
        Some("before  after")
    );
}

/// A block of raw HTML is no block of the guide, and nothing of it is text.
///
/// Scenario: a guide of a block of raw HTML that holds a date and a to-do mark between two tags, and a paragraph after it.
///
/// Expected behavior:
/// - the one block read is the paragraph, on line 3, with its text;
/// - no block holds a word of what stands between the tags.
#[test]
fn a_block_of_raw_html_is_no_block_and_nothing_of_it_is_text() {
    let blocks = plain("<p>Shipped on 2026-11-21, TODO.</p>\n\nAfter.\n");

    assert_eq!(told(&blocks), [(Kind::Paragraph, 3, "", "After.")]);
}

/// A fenced code block states its language, in small letters, and an indented block and a bare fence state none.
///
/// Scenario: seven code blocks and a paragraph: a fence that states `sh`; one that states `Text` and a title after it; a bare fence; a fence of tildes that states `console` and, after a comma, an attribute; a fence that states `{.Bash}` in pandoc's form, and one that states `{.haskell .numberLines}` in it; and an indented block.
///
/// Expected behavior:
/// - the languages are `sh`, `text`, none, `console`, `bash`, `haskell` and none, in that order: pandoc's `{.` and `}` are no part of a language;
/// - the paragraph, which is no code, states none.
#[test]
fn a_fenced_code_block_states_its_language_and_an_indented_one_none() {
    let blocks = plain(
        "```sh\na\n```\n\n```Text title=\"x\"\nb\n```\n\n```\nc\n```\n\n~~~console,ignore\nd\n~~~\n\n```{.Bash}\nf\n```\n\n```{.haskell .numberLines}\ng\n```\n\nWords.\n\n    e\n",
    );

    let stated: Vec<(Kind, &str)> = blocks
        .iter()
        .map(|block| (block.kind, block.language.as_str()))
        .collect();
    assert_eq!(
        stated,
        [
            (Kind::Code, "sh"),
            (Kind::Code, "text"),
            (Kind::Code, ""),
            (Kind::Code, "console"),
            (Kind::Code, "bash"),
            (Kind::Code, "haskell"),
            (Kind::Paragraph, ""),
            (Kind::Code, ""),
        ]
    );
}
