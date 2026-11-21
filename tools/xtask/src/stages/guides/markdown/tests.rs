// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the parser's reading of a hub gives, form by form, and what this
//! tool adds to it: the markers of the generated map, its lines, and the
//! form of a lint id, read from a block's text as it renders.

use pulldown_cmark::Options;

use super::{Block, block, body, ids_in, read, read_with, rewritten, stray_markers};

const HUB: &str = "One line.\n\n## Rules\n\n- **A rule,** held by `MAP-001`. See [the map](map.toml).\n\n```sh\n## not a heading\n[no](link) and `no span` and MAP-002\n```\n\n## Map\n\n<!-- begin generated map -->\n- old\n<!-- end generated map -->\n";

/// The level, the text and the line of each heading of `text`.
fn headings(text: &str) -> Vec<(usize, String, u32)> {
    read(text)
        .headings
        .into_iter()
        .map(|heading| (heading.level, heading.title, heading.line))
        .collect()
}

/// A heading is read in either form and at any indentation that Markdown admits, with its level and its line.
///
/// Scenario: a text that holds a first-level heading, a second-level one, a heading underlined with `-`, one underlined with `=`, a second-level heading indented by one space, a third-level one indented by three, a heading closed by `#`, a line indented by four spaces that opens with `##`, a line that opens with `#` and no space, and a `##` line inside fenced code.
///
/// Expected behavior:
/// - the seven headings are read, in order, each with its level, its text without the `#` and its line;
/// - a heading underlined with `-` is of the second level, and one underlined with `=` of the first;
/// - the line indented by four spaces, the line with no space after `#`, and the line inside the fence are no heading.
#[test]
fn a_heading_is_read_in_either_form_and_at_any_indentation_markdown_admits() {
    let text = "# Top\n\n## Rules\n\nNotes\n-----\n\nTitle\n=====\n\n ## Indented\n\n   ### Deep\n\n## Closed ##\n\n    ## code\n\n#tag\n\n```\n## fenced\n```\n";

    assert_eq!(
        headings(text),
        [
            (1, "Top".to_owned(), 1),
            (2, "Rules".to_owned(), 3),
            (2, "Notes".to_owned(), 5),
            (1, "Title".to_owned(), 8),
            (2, "Indented".to_owned(), 11),
            (3, "Deep".to_owned(), 13),
            (2, "Closed".to_owned(), 15),
        ]
    );
}

/// A heading that holds more than plain text is named as its source writes it, so that it is no section's name.
///
/// Scenario: five second-level headings whose text is `Rules`: as a code span, in emphasis, as a link, plain, and as a code span underlined with `-`.
///
/// Expected behavior:
/// - the first three keep their marks: the backticks, the stars, the link whole;
/// - the plain one is `Rules`;
/// - the underlined one keeps its backticks, and is its first line alone.
#[test]
fn a_heading_that_holds_more_than_plain_text_is_named_as_written() {
    let text = "## `Rules`\n\n## *Rules*\n\n## [Rules](x.md)\n\n## Rules\n\n`Rules`\n-------\n";

    assert_eq!(
        headings(text),
        [
            (2, "`Rules`".to_owned(), 1),
            (2, "*Rules*".to_owned(), 3),
            (2, "[Rules](x.md)".to_owned(), 5),
            (2, "Rules".to_owned(), 7),
            (2, "`Rules`".to_owned(), 9),
        ]
    );
}

/// A line that only looks like a fence opens no code block, and a fence of one kind is not closed by the other, so nothing after either is hidden.
///
/// Scenario: a text whose third line opens with three backticks, holds `x`, and closes them on the same line, which is a code span; a link, a lint id and a heading follow it. Then a text whose fence of backticks holds a line of three tildes; a link, a lint id and a heading follow its closing line.
///
/// Expected behavior:
/// - in the first text the link at line 4, the id at line 4 and the heading at line 6 are read, and `x` is a code span;
/// - in the second the fence closes at its own closing line: the link and the id at line 7 and the heading at line 9 are read, and nothing inside the fence is.
#[test]
fn a_line_that_only_looks_like_a_fence_hides_nothing_after_it() {
    let span =
        read("Text.\n\n```x``` is a code span, and no fence.\n[a](one.md) MAP-001\n\n## Notes\n");
    let fence =
        read("Text.\n\n```sh\n~~~\n[in](in.md) MAP-002\n```\n[b](two.md) MAP-003\n\n## After\n");

    assert_eq!(span.links, [(4, "one.md".to_owned())]);
    assert_eq!(span.ids, [(4, "MAP-001".to_owned())]);
    assert_eq!(span.spans, [(3, "x".to_owned())]);
    assert_eq!(span.headings.first().map(|heading| heading.line), Some(6));
    assert_eq!(fence.links, [(7, "two.md".to_owned())]);
    assert_eq!(fence.ids, [(7, "MAP-003".to_owned())]);
    assert_eq!(fence.headings.first().map(|heading| heading.line), Some(9));
}

/// A link gives its destination whatever its form, and an image too.
///
/// Scenario: a text of paragraphs: an inline link, one with a title and one whose destination is in angle brackets; a link by reference and one by a reference's name alone; an image; an address in angle brackets; a link after a stray backtick; an e-mail address in angle brackets, a link inside a code span and a reference that nothing defines; a link inside fenced code; and the two references' definitions.
///
/// Expected behavior:
/// - the seven links and the image are read in order, each with its line and its destination alone: no title, no angle bracket;
/// - a reference resolves to what its definition gives;
/// - the e-mail address, the link inside a code span, the link inside the fence and the reference that nothing defines are no link.
#[test]
fn a_link_gives_its_destination_whatever_its_form() {
    // The address is put together here, so that no file of the tree holds one.
    let address = ["<name", "host.example>"].join("@");
    let text = format!(
        "[a](one.md) and [b](two.md \"the page\") and [c](<three.md>)\n\n[d][r] and [z]\n\n![e](pic.png)\n\n<https://example.org/x>\n\na ` stray backtick, then [f](six.md)\n\n{address} and `[g](seven.md)` and [h][nothing]\n\n```\n[i](nine.md)\n```\n\n[r]: four.md\n[z]: five.md 'five'\n"
    );

    assert_eq!(
        read(&text).links,
        [
            (1, "one.md".to_owned()),
            (1, "two.md".to_owned()),
            (1, "three.md".to_owned()),
            (3, "four.md".to_owned()),
            (3, "five.md".to_owned()),
            (5, "pic.png".to_owned()),
            (7, "https://example.org/x".to_owned()),
            (9, "six.md".to_owned()),
        ]
    );
}

/// Code spans and lint ids are read from the text, and nothing of a code block is.
///
/// Scenario: the hub above, whose rule names one id in a code span and whose fenced block holds a heading, a link, a span and an id; then a text that names one id in its text, one in a code span, one in a heading, one in a link's text, and one in a block indented by four spaces.
///
/// Expected behavior:
/// - the hub has one link, one span and one id, each at line 5, and nothing from inside the fence;
/// - the second text gives the four ids outside the code block, each with its line, and the indented block gives none.
#[test]
fn code_spans_and_lint_ids_are_read_and_nothing_of_a_code_block_is() {
    let hub = read(HUB);
    let ids = read(
        "MAP-001 holds it.\n\n`MAP-002` too.\n\n## MAP-003\n\n[MAP-004](x.md)\n\n    MAP-005 in code\n",
    );

    assert_eq!(hub.links, [(5, "map.toml".to_owned())]);
    assert_eq!(hub.spans, [(5, "MAP-001".to_owned())]);
    assert_eq!(hub.ids, [(5, "MAP-001".to_owned())]);
    assert_eq!(
        ids.ids,
        [
            (1, "MAP-001".to_owned()),
            (3, "MAP-002".to_owned()),
            (5, "MAP-003".to_owned()),
            (7, "MAP-004".to_owned()),
        ]
    );
}

/// A lint id is read from a block's text as it renders, however its source is split, and a line break, an image or another block parts two words.
///
/// Scenario: nine list items each name one id whose source is split: by an escaped hyphen, by an entity for the hyphen, by strong emphasis around the family, by a code span around the family, by emphasis around the family, by emphasis around the digits, by strong emphasis around the digits, by a link around the family, and by a link around the digits. A paragraph ends its first line with a family and a hyphen, opens its second with three digits, and names an id whole on that second line. A list item holds a family alone, and the item nested in it opens with a hyphen and three digits. A paragraph holds a family and a hyphen, an image with no text of its own, and three digits. The text's last block is a paragraph that names one id.
///
/// Expected behavior:
/// - the nine split ids are read whole, each at its line, 1 to 9;
/// - the id on the paragraph's second line is read at that line, 12, and the family and the digits that the line break parts are no id;
/// - the family and the digits that stand in two blocks, and those that an image parts, are no id;
/// - the id of the last block is read, at line 19.
#[test]
fn a_lint_id_is_read_from_a_block_s_text_as_it_renders_however_its_source_is_split() {
    let split = "- GUIDE\\-999\n- GUIDE&#45;772\n- **GUIDE**-771\n- `GUIDE`-770\n- *MAP*-001\n- KNOWN-*001*\n- PIN-**001**\n- [OUT](one.md)-003\n- TEST-[016](two.md)\n";
    let parted = "\nHeld by MAP-\n001 and by MAP-002.\n\n- TEST\n  - -016 alone\n\nNAME-![](pic.png)004\n\nAnd PIN-001.\n";

    assert_eq!(
        read(&format!("{split}{parted}")).ids,
        [
            (1, "GUIDE-999".to_owned()),
            (2, "GUIDE-772".to_owned()),
            (3, "GUIDE-771".to_owned()),
            (4, "GUIDE-770".to_owned()),
            (5, "MAP-001".to_owned()),
            (6, "KNOWN-001".to_owned()),
            (7, "PIN-001".to_owned()),
            (8, "OUT-003".to_owned()),
            (9, "TEST-016".to_owned()),
            (12, "MAP-002".to_owned()),
            (19, "PIN-001".to_owned()),
        ]
    );
}

/// A lint id in a block of front matter is read at its own line, and never at the block's first.
///
/// Scenario: a skill's index, read with its front matter as a block: the description, on the block's third line, names one id, a key on its fourth another, and the text below the block a third.
///
/// Expected behavior:
/// - the three ids are read at lines 3, 4 and 7, each where it stands.
#[test]
fn a_lint_id_in_a_block_of_front_matter_is_read_at_its_own_line() {
    let index = "---\nname: x\ndescription: \"Names MAP-999. Use when y.\"\nsee: GUIDE-998\n---\n\nHeld by MAP-001.\n";

    assert_eq!(
        read_with(index, Options::ENABLE_YAML_STYLE_METADATA_BLOCKS).ids,
        [
            (3, "MAP-999".to_owned()),
            (4, "GUIDE-998".to_owned()),
            (7, "MAP-001".to_owned()),
        ]
    );
}

/// A link definition that no link uses is read at its own line, and one that a link uses is read through that link alone.
///
/// Scenario: a text whose first line links in each form that takes a definition: by the reference `used`, by the label `shouted` alone, which the text defines as `Shouted`, and by the label `folded` with empty brackets after it. It defines the three, and four definitions that nothing uses: two plain, one with its destination in angle brackets and a title, and one inside fenced code.
///
/// Expected behavior:
/// - the three links give their destinations at line 1;
/// - the three definitions outside the fence that nothing uses are read at their own lines, 6, 7 and 8, each with its destination alone, in the order of their lines;
/// - the three definitions that a link uses are not read again, whatever the case of the label, and the line inside the fence is no definition.
#[test]
fn a_link_definition_that_no_link_uses_is_read_at_its_own_line() {
    let text = "[a][used], [shouted] and [folded][].\n\n[used]: one.md\n[Shouted]: two.md\n[folded]: seven.md\n[zebra]: three.md\n[above]: <../../four.md> \"a title\"\n[alpha]: five.md\n\n```\n[fenced]: six.md\n```\n";

    let page = read(text);

    assert_eq!(
        page.links,
        [
            (1, "one.md".to_owned()),
            (1, "two.md".to_owned()),
            (1, "seven.md".to_owned()),
        ]
    );
    assert_eq!(
        page.definitions,
        [
            (6, "three.md".to_owned()),
            (7, "../../four.md".to_owned()),
            (8, "five.md".to_owned()),
        ]
    );
}

/// A marker is one marker whatever ends its line, and a block of raw HTML is reported once.
///
/// Scenario: a hub with a map of one line and, after it, a block of HTML of three lines, where every line ends `\r\n`.
///
/// Expected behavior:
/// - the hub holds one opening marker, at line 5, and one closing marker, at line 7, and no stray marker;
/// - its map holds its one line, without the line's end;
/// - the block of HTML is reported once, at its first line, 9.
#[test]
fn a_marker_is_one_marker_whatever_ends_its_line() {
    let text = "One.\r\n\r\n## Map\r\n\r\n<!-- begin generated map -->\r\n- `a/`\r\n<!-- end generated map -->\r\n\r\n<div>\r\nline\r\n</div>\r\n";

    let page = read(text);

    assert_eq!((&page.begins, &page.ends), (&vec![5], &vec![7]));
    assert_eq!(stray_markers(&page), Vec::<u32>::new());
    assert_eq!(
        block(&page).map(|found| body(text, &found)),
        Some(vec!["- `a/`"])
    );
    assert_eq!(page.html, [9]);
}

/// A word has a lint id's form when it is a capital, capitals or digits, `-` and exactly three digits, standing alone.
///
/// Scenario: a line that names three ids between marks of punctuation, and eight words that only look like one.
///
/// Expected behavior:
/// - `MAP-001`, `MAP-002` and `PIN-001` are read;
/// - `LINT-ID`, `LINT-IDS`, `MAP-00x`, `X-1234`, `a-001`, `MAP-0010`, `Map-001` and `-001` are none.
#[test]
fn a_word_has_a_lint_id_s_form_when_it_is_capitals_a_dash_and_three_digits() {
    assert_eq!(
        ids_in(
            "(MAP-001, MAP-002) and `[PIN-001]`, not LINT-ID, LINT-IDS, MAP-00x, X-1234, a-001, MAP-0010, Map-001 or -001"
        ),
        ["MAP-001", "MAP-002", "PIN-001"]
    );
}

/// Raw HTML is reported once for a block and once for a line of text, and the two markers are no raw HTML.
///
/// Scenario: a text whose first line holds two pairs of tags; a block of three lines opened by `<div>`; a comment that is no marker; the two markers, each flush left on its own line; an opening marker indented by two spaces; an opening marker with a word after it; and a marker inside fenced code.
///
/// Expected behavior:
/// - the line of tags is reported once, at line 1, the block once, at its first line, and the comment at its line;
/// - the two markers flush left are the map's, at lines 9 and 10, and are not reported;
/// - the indented marker and the marker with a word after it are raw HTML, and no marker;
/// - the marker inside the fence is neither.
#[test]
fn raw_html_is_reported_and_the_two_markers_are_not() {
    let text = "a <b>x</b> <i>y</i>\n\n<div>\nline\n</div>\n\n<!-- a note -->\n\n<!-- begin generated map -->\n<!-- end generated map -->\n\n  <!-- begin generated map -->\n\n<!-- begin generated map --> x\n\n```\n<!-- begin generated map -->\n```\n";

    let page = read(text);

    assert_eq!(page.html, [1, 3, 7, 12, 14]);
    assert_eq!((page.begins, page.ends), (vec![9], vec![10]));
}

/// A hub opens with text when its first line starts a paragraph, flush left.
///
/// Scenario: texts that open with a sentence, with a blank line, with a heading of each form, with a list, with a marker, with a sentence indented by two spaces, and an empty text.
///
/// Expected behavior:
/// - the text that opens with a sentence opens with text;
/// - none of the other seven does.
#[test]
fn a_hub_opens_with_text_when_its_first_line_starts_a_paragraph() {
    assert!(read("One line.\n\n## Rules\n").opens_with_text);
    for text in [
        "\nOne line.\n",
        "## Rules\n",
        "Title\n=====\n",
        "- an item\n",
        "<!-- begin generated map -->\n",
        "  One line.\n",
        "",
    ] {
        assert!(!read(text).opens_with_text, "{text:?}");
    }
}

/// The generated map is found, read and rewritten, and nothing else moves.
///
/// Scenario: a hub whose generated map holds one line is read, then rewritten with two lines, with the line it holds, and a hub with no map is rewritten.
///
/// Expected behavior:
/// - the map opens at line 14, closes at line 16, and holds `- old`;
/// - rewritten with two lines, the hub differs in those lines alone, and keeps its last line break; a hub with no last line break gains none;
/// - rewritten with what it holds, and where there is no map, there is nothing to write.
#[test]
fn the_map_is_found_read_and_rewritten_and_nothing_else_moves() {
    let found = block(&read(HUB));

    assert_eq!(
        found,
        Some(Block {
            opens: 14,
            closes: Some(16)
        })
    );
    assert_eq!(found.map(|found| body(HUB, &found)), Some(vec!["- old"]));
    let new = rewritten(HUB, &["- a".to_owned(), "- b".to_owned()]);
    assert_eq!(
        new.as_deref(),
        Some(HUB.replace("- old\n", "- a\n- b\n").as_str())
    );
    assert_eq!(rewritten(HUB, &["- old".to_owned()]), None);
    assert_eq!(rewritten("One line.\n", &[]), None);
    let unbroken = "<!-- begin generated map -->\n<!-- end generated map -->";
    assert_eq!(
        rewritten(unbroken, &["- a".to_owned()]).as_deref(),
        Some("<!-- begin generated map -->\n- a\n<!-- end generated map -->")
    );
}

/// A map that meets a heading before its end never closes, and a marker inside fenced code is none.
///
/// Scenario: a map whose closing marker comes after a heading; a map whose closing marker comes after a heading underlined with `-`; and a hub whose only markers are inside fenced code.
///
/// Expected behavior:
/// - each of the first two maps is found and does not close, holds no line, and is not rewritten;
/// - the third hub has no map.
#[test]
fn a_map_that_meets_a_heading_before_its_end_never_closes() {
    for text in [
        "<!-- begin generated map -->\n- a\n\n## Next\n\n<!-- end generated map -->\n",
        "<!-- begin generated map -->\n\nNext\n----\n\n<!-- end generated map -->\n",
    ] {
        let found = block(&read(text));

        assert_eq!(
            found.as_ref().map(|found| found.closes),
            Some(None),
            "{text}"
        );
        assert_eq!(found.map(|found| body(text, &found)), Some(vec![]));
        assert_eq!(rewritten(text, &[]), None);
    }
    assert_eq!(
        block(&read(
            "```\n<!-- begin generated map -->\n<!-- end generated map -->\n```\n"
        )),
        None
    );
}

/// A marker beyond the first opening one and the one that closes it is stray.
///
/// Scenario: a hub with one map; the same hub with a second pair of markers after it; a hub whose closing marker stands before its opening one; and a hub with a closing marker alone.
///
/// Expected behavior:
/// - the one map has no stray marker;
/// - the second pair is stray, at lines 5 and 7;
/// - the closing marker that stands before the opening one is stray, at line 1, and so is the one that stands alone.
#[test]
fn a_marker_beyond_the_one_map_s_two_is_stray() {
    let one = "<!-- begin generated map -->\n- a\n<!-- end generated map -->\n";
    let two = format!("{one}\n<!-- begin generated map -->\n- ghost\n<!-- end generated map -->\n");

    assert_eq!(stray_markers(&read(one)), Vec::<u32>::new());
    assert_eq!(stray_markers(&read(&two)), [5, 7]);
    assert_eq!(
        stray_markers(&read(
            "<!-- end generated map -->\n\n<!-- begin generated map -->\n"
        )),
        [1]
    );
    assert_eq!(stray_markers(&read("<!-- end generated map -->\n")), [1]);
}
