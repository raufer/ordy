// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a hub's `## Language` is read: which words it owns, which of its
//! forms cannot be read, and which code spans it holds.

use pulldown_cmark::Options;

use super::{Language, Stands, Unread, compared, read};
use crate::stages::guides::markdown::blocks;

/// What the `## Language` of the hub `text` says.
fn language(text: &str) -> Option<Language> {
    read(&blocks::read(text, Options::empty()))
}

/// The owned words of the hub `text`, with their lines.
fn owned(text: &str) -> Vec<(u32, String)> {
    language(text).unwrap_or_default().owned
}

/// The forms of the hub `text` that cannot be read, with their lines.
fn unread(text: &str) -> Vec<(u32, Unread)> {
    language(text).unwrap_or_default().unread
}

/// A hub owns each word that an item of its `Owns` list opens with in bold, compared in small letters.
///
/// Scenario: a hub whose `## Language` holds `Owns:`, a list of three items, one of two words with a capital and two spaces, and after the list a line of what the part never says and a second list, of one item that opens with no bold word.
///
/// Expected behavior:
/// - the three words are owned, at lines 7, 8 and 9, the third as `known finding`;
/// - the item of the second list is not owned;
/// - nothing of the section is unread.
#[test]
fn a_hub_owns_each_word_that_an_item_of_its_owns_list_opens_with() {
    let hub = "A part.\n\n## Language\n\nOwns:\n\n- **row**: a folder of rows.\n- **host**: a program.\n- **Known  finding**: one that is listed.\n\nNever says: door.\n\n- other, for a row.\n";

    assert_eq!(
        owned(hub),
        [
            (7, "row".to_owned()),
            (8, "host".to_owned()),
            (9, "known finding".to_owned()),
        ]
    );
    assert_eq!(unread(hub), []);
}

/// A section may state what it owns once for each block, and `Owns: no word.` owns nothing.
///
/// Scenario: a hub whose `## Language` holds two third-level blocks, each with `Owns:` and a list of one item, and a third block that says `Owns: no word.`; then a hub whose section holds `Owns: no word.` alone; then a hub with no `## Language`.
///
/// Expected behavior:
/// - the first hub owns the two words, and nothing of it is unread;
/// - the second owns none, and nothing of it is unread;
/// - the third has no section to read.
#[test]
fn a_section_may_state_what_it_owns_for_each_block_and_no_word_owns_nothing() {
    let blocks = "A row.\n\n## Language\n\n### cli\n\nOwns:\n\n- **line**: the words.\n\n### python\n\nOwns:\n\n- **handle**: a value.\n\n### other\n\nOwns: no word.\n";
    let none = "A part.\n\n## Language\n\nOwns: no word.\n";

    assert_eq!(
        owned(blocks),
        [(9, "line".to_owned()), (15, "handle".to_owned())]
    );
    assert_eq!(unread(blocks), []);
    assert_eq!(language(none), Some(Language::default()));
    assert_eq!(language("A part.\n\n## Rules\n\n- a rule\n"), None);
}

/// A form of `## Language` that the lint cannot read is reported, each in its own way.
///
/// Scenario: six hubs: a section with no `Owns` statement; one whose statement lists its words in a sentence; one whose `Owns:` is followed by a paragraph; one whose `Owns:` closes the section; one whose list holds an item with no bold word, an item whose bold word has no colon after it, and an item whose bold word is a code span; and one whose statement is written in small letters.
///
/// Expected behavior:
/// - the first is a section with no statement, at its heading's line;
/// - the second is a statement in no form that is read, at its line;
/// - the third and the fourth are an `Owns:` that no list follows, at its line;
/// - the fifth is three items that cannot be read, at their lines, and owns nothing;
/// - the sixth holds no statement, since `owns:` in small letters is none, and its list, which has an `Owns` list's form under a paragraph that is not `Owns:`, cannot be read either.
#[test]
fn a_form_of_the_section_that_cannot_be_read_is_reported() {
    let section = |body: &str| format!("A part.\n\n## Language\n\n{body}");

    assert_eq!(
        unread(&section("Reads from below: nothing.\n")),
        [(3, Unread::NoStatement)]
    );
    assert_eq!(
        unread(&section("Owns: row, host and face.\n")),
        [(5, Unread::Statement)]
    );
    assert_eq!(
        unread(&section("Owns:\n\nThe words of the map.\n")),
        [(5, Unread::NoList)]
    );
    assert_eq!(unread(&section("Owns:\n")), [(5, Unread::NoList)]);
    let items = section(
        "Owns:\n\n- row: a folder.\n- **host** is a program.\n- **`face`**: what a caller meets.\n",
    );
    assert_eq!(
        unread(&items),
        [(7, Unread::Item), (8, Unread::Item), (9, Unread::Item)]
    );
    assert_eq!(owned(&items), []);
    assert_eq!(
        unread(&section("owns:\n\n- **row**: a folder.\n")),
        [(3, Unread::NoStatement), (7, Unread::List)]
    );
}

/// What an item holds beyond its first paragraph is no owned word, and a statement after another section's heading is not this section's.
///
/// Scenario: a hub whose `Owns` list holds one item with a second paragraph and a nested list under it, both of which open with a bold word, then a second item; and after `## Commands`, a line `Owns:` with a list.
///
/// Expected behavior:
/// - the two items of the list are the two owned words;
/// - the second paragraph, the nested item and the list under `## Commands` own nothing.
#[test]
fn what_an_item_holds_beyond_its_first_paragraph_is_no_owned_word() {
    let hub = "A part.\n\n## Language\n\nOwns:\n\n- **row**: a folder.\n\n  **more**: of the same.\n  - **nested**: deeper.\n- **host**: a program.\n\n## Commands\n\nOwns:\n\n- **stray**: not a word of the language.\n";

    assert_eq!(owned(hub), [(7, "row".to_owned()), (11, "host".to_owned())]);
    assert_eq!(unread(hub), []);
}

/// Only a paragraph that opens with the word `Owns` is a statement of what the part owns.
///
/// Scenario: a hub whose `## Language` holds a paragraph that opens with `Ownership`, a list item that opens with `Owns:`, and then `Owns:` with a list of one item.
///
/// Expected behavior:
/// - the one item of the list is the one owned word;
/// - neither the paragraph nor the list item is a statement, and nothing of the section is unread.
#[test]
fn only_a_paragraph_that_opens_with_owns_is_a_statement() {
    let hub = "A part.\n\n## Language\n\nOwnership of a word is one hub's.\n\n- Owns: nothing, said in an item.\n\nOwns:\n\n- **row**: a folder.\n";

    assert_eq!(owned(hub), [(11, "row".to_owned())]);
    assert_eq!(unread(hub), []);
}

/// The section's code spans are kept, each with its line, wherever in the section they stand.
///
/// Scenario: a hub with a code span in its rules, one in an owned item, one in the line of what the part never says, and one after the next section's heading.
///
/// Expected behavior:
/// - the two spans of the section are kept, at lines 11 and 13, the first as the part's own and the second as kept out;
/// - the span of the rules and the span of the next section are not.
#[test]
fn the_section_s_code_spans_are_kept_with_their_lines() {
    let hub = "A part.\n\n## Rules\n\n- uses `Outside`.\n\n## Language\n\nOwns:\n\n- **generator**: one entry of `GENERATORS`.\n\nNever says: `mod`.\n\n## Commands\n\n`After`\n";

    assert_eq!(
        language(hub).map(|language| language.spans),
        Some(vec![
            (11, Stands::Own, "GENERATORS".to_owned()),
            (13, Stands::KeptOut, "mod".to_owned())
        ])
    );
}

/// A code span stands in the statement of the paragraph that it is in, or of the list after that paragraph, and under no statement it is the part's own.
///
/// Scenario: a hub whose `## Language` holds, in order: a paragraph of no statement; `Owns:` and its list of one item; `Reads from`, with a list after it; `Translates at`; `Never says`; `Synonyms to avoid`; a paragraph that opens `Never say`, one letter short of a statement's words; a third-level heading; and a paragraph of no statement after it. Each holds one code span, and so does the item of the list under `Reads from`.
///
/// Expected behavior:
/// - the spans of the paragraph of no statement, of the owned item, of the heading and of the paragraph after it are the part's own;
/// - the spans under `Reads from`, in its paragraph and in its list, and under `Translates at`, are another part's;
/// - the spans under `Never says` and `Synonyms to avoid` are kept out;
/// - the span of the paragraph that opens `Never say` is the part's own: only a statement's own words open it.
#[test]
fn a_code_span_stands_in_the_statement_of_its_paragraph_or_of_the_list_after_it() {
    let hub = "A part.\n\n## Language\n\nThe words of `Free`.\n\nOwns:\n\n- **row**: a `Row`.\n\nReads from below: `Read`.\n\n- and `Listed`, from the same part.\n\nTranslates at: `Translated`.\n\nNever says: `Never`.\n\nSynonyms to avoid: `Synonym`.\n\nNever say `Almost` in a rule.\n\n### `Headed`\n\nMore of `After`.\n";

    let stands: Vec<(Stands, String)> = language(hub)
        .unwrap_or_default()
        .spans
        .into_iter()
        .map(|(_, stands, span)| (stands, span))
        .collect();
    assert_eq!(
        stands,
        [
            (Stands::Own, "Free".to_owned()),
            (Stands::Own, "Row".to_owned()),
            (Stands::Elsewhere, "Read".to_owned()),
            (Stands::Elsewhere, "Listed".to_owned()),
            (Stands::Elsewhere, "Translated".to_owned()),
            (Stands::KeptOut, "Never".to_owned()),
            (Stands::KeptOut, "Synonym".to_owned()),
            (Stands::Own, "Almost".to_owned()),
            (Stands::Own, "Headed".to_owned()),
            (Stands::Own, "After".to_owned()),
        ]
    );
}

/// A list that has an `Owns` list's form under another paragraph than `Owns:` is a form that cannot be read, and a list of another form is none.
///
/// Scenario: six hubs. In the first, `Owns: no word.` is followed by a paragraph `Also owns:` and a list of two items that each open with a bold word and a colon. In the second, a list of one such item follows a `Reads from` paragraph, after an `Owns` list. In the third, the items of a list under `Reads from` open with a bold word whose colon stands inside the bold text. In the fourth, a list of one such item under `Reads from` is followed by a paragraph and a second list, whose item opens with no bold word. In the fifth, one item of the list under `Reads from` opens with a bold word and a colon and the other with none, first with the bold item first and then with it last. In the sixth, the list under `Owns:` holds an item with a nested list whose one item opens with a bold word and a colon.
///
/// Expected behavior:
/// - the first three each hold one list of an `Owns` list's form that no `Owns:` opens, reported at the list's first line, and own nothing by it;
/// - the fourth holds one such list, its first, and its second list, read apart from the first, is none;
/// - the fifth, whose list is not of that form in each item, wherever the other item stands, and the sixth, whose nested item owns nothing by rule, hold nothing unread.
#[test]
fn a_list_of_an_owns_list_s_form_under_another_paragraph_cannot_be_read() {
    let section = |body: &str| format!("A part.\n\n## Language\n\n{body}");
    let also =
        section("Owns: no word.\n\nAlso owns:\n\n- **also**: a word.\n- **more**: another.\n");
    let after = section(
        "Owns:\n\n- **row**: a folder.\n\nReads from below: nothing.\n\n- **host**: a program.\n",
    );
    let inside = section("Owns: no word.\n\nReads from below:\n\n- **host:** a program.\n");
    let apart = section(
        "Owns: no word.\n\nReads from below:\n\n- **host**: a program.\n\nNever says: door.\n\n- face, for a host.\n",
    );
    let mixed = section(
        "Owns: no word.\n\nReads from below:\n\n- **host**: a program.\n- face, from the same part.\n",
    );
    let mixed_last = section(
        "Owns: no word.\n\nReads from below:\n\n- face, from the same part.\n- **host**: a program.\n",
    );
    let nested = section("Owns:\n\n- **row**: a folder.\n  - **more**: of the same word.\n");

    assert_eq!(unread(&also), [(9, Unread::List)]);
    assert_eq!(owned(&also), []);
    assert_eq!(unread(&after), [(11, Unread::List)]);
    assert_eq!(owned(&after), [(7, "row".to_owned())]);
    assert_eq!(unread(&inside), [(9, Unread::List)]);
    assert_eq!(unread(&apart), [(9, Unread::List)]);
    assert_eq!(unread(&mixed), []);
    assert_eq!(unread(&mixed_last), []);
    assert_eq!(unread(&nested), []);
    assert_eq!(owned(&nested), [(7, "row".to_owned())]);
}

/// A word is compared in small letters, with each run of white space as one space.
///
/// Scenario: a word with capitals, a word of two parts with two spaces and a tab between them, and a word with space around it.
///
/// Expected behavior:
/// - each is brought to small letters, single spaces, and no space at its ends.
#[test]
fn a_word_is_compared_in_small_letters_with_single_spaces() {
    assert_eq!(compared("Row"), "row");
    assert_eq!(compared("Known  \tFinding"), "known finding");
    assert_eq!(compared("  exit class "), "exit class");
}
