// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `WORD-003` finds over the hubs' owned words, and which hub's
//! finding a scope shows.

use std::collections::BTreeSet;

use super::findings;
use crate::stages::guides::Scope;
use crate::stages::guides::tree::Tree;

/// A hub whose `## Language` owns `words`.
fn hub(words: &[&str]) -> String {
    let mut hub = "A part.\n\n## Language\n\nOwns:\n\n".to_owned();
    for word in words {
        hub.push_str("- **");
        hub.push_str(word);
        hub.push_str("**: a word.\n");
    }
    hub
}

/// A tree that holds each hub of `hubs`, by its folder.
fn tree(hubs: &[(&str, String)]) -> Tree {
    let mut tree = Tree::default();
    for (folder, text) in hubs {
        tree.hubs.insert((*folder).to_owned(), text.clone());
    }
    tree
}

/// The lines that `WORD-003` prints over `tree`, for the hubs that `scope` judges.
fn printed(tree: &Tree, scope: &Scope) -> Vec<String> {
    findings(tree, scope)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// What mends a word with two owners.
const FIX: &str = "Keep the word with one owner: a hub that means the same idea reads the word from its owner, and a hub that means something else takes another word; a foreign tool's own word and a word in its plain sense are not owned.";

/// A word that two hubs own is a finding at each, which names the other.
///
/// Scenario: the hub of `crates` owns `row` and `layer`, the hub of `python` owns `mirror` and `Layer`, with a capital, and the hub of `docs` owns `page`.
///
/// Expected behavior:
/// - `layer` is one finding at each of its two owners, at the word's line, which names the other hub and its line;
/// - `row`, `mirror` and `page`, each owned once, give none.
#[test]
fn a_word_that_two_hubs_own_is_a_finding_at_each_which_names_the_other() {
    let tree = tree(&[
        ("crates", hub(&["row", "layer"])),
        ("python", hub(&["mirror", "Layer"])),
        ("docs", hub(&["page"])),
    ]);

    assert_eq!(
        printed(&tree, &Scope::All),
        [
            format!(
                "[WORD-003] crates/AGENTS.md:8: The word `layer` is owned here and by `python/AGENTS.md`, line 8, and a word has one owner. — fix: {FIX}"
            ),
            format!(
                "[WORD-003] python/AGENTS.md:8: The word `layer` is owned here and by `crates/AGENTS.md`, line 8, and a word has one owner. — fix: {FIX}"
            ),
        ]
    );
}

/// A word that three places own names both others, and a word that one hub owns twice is a finding at each line.
///
/// Scenario: three hubs each own `pin`; and the hub of `tools` owns `stage` twice.
///
/// Expected behavior:
/// - `pin` is a finding at each of the three hubs, which names the two others;
/// - `stage` is a finding at each of its two lines in the one hub, which names the other line.
#[test]
fn a_word_owned_three_times_names_both_others_and_twice_in_one_hub_each_line() {
    let tree = tree(&[
        ("a", hub(&["pin"])),
        ("b", hub(&["pin"])),
        ("tools", hub(&["pin", "stage", "stage"])),
    ]);

    let said: Vec<String> = printed(&tree, &Scope::All)
        .iter()
        .filter_map(|line| {
            line.split(", and a word has one owner")
                .next()
                .map(str::to_owned)
        })
        .collect();

    assert_eq!(
        said,
        [
            "[WORD-003] a/AGENTS.md:7: The word `pin` is owned here and by `b/AGENTS.md`, line 7 and by `tools/AGENTS.md`, line 7",
            "[WORD-003] b/AGENTS.md:7: The word `pin` is owned here and by `a/AGENTS.md`, line 7 and by `tools/AGENTS.md`, line 7",
            "[WORD-003] tools/AGENTS.md:7: The word `pin` is owned here and by `a/AGENTS.md`, line 7 and by `b/AGENTS.md`, line 7",
            "[WORD-003] tools/AGENTS.md:8: The word `stage` is owned here and by `tools/AGENTS.md`, line 9",
            "[WORD-003] tools/AGENTS.md:9: The word `stage` is owned here and by `tools/AGENTS.md`, line 8",
        ]
    );
}

/// Every hub's words are read whatever the scope, and a finding is shown at the hubs that the scope judges.
///
/// Scenario: the hubs of `crates` and `python` each own `layer`, and the hub of `docs` states what it owns in a sentence; the scope judges the root and `python` alone.
///
/// Expected behavior:
/// - the one finding shown is at the hub of `python`, and it names the hub of `crates`, which the scope does not judge;
/// - the sentence of `docs`, a hub that the scope does not judge, is not shown.
#[test]
fn every_hub_s_words_are_read_and_a_finding_is_shown_at_the_hubs_in_scope() {
    let tree = tree(&[
        ("crates", hub(&["layer"])),
        ("python", hub(&["layer"])),
        (
            "docs",
            "A part.\n\n## Language\n\nOwns: page and statement.\n".to_owned(),
        ),
    ]);
    let scope = Scope::Owners(BTreeSet::from([String::new(), "python".to_owned()]));

    assert_eq!(
        printed(&tree, &scope),
        [format!(
            "[WORD-003] python/AGENTS.md:7: The word `layer` is owned here and by `crates/AGENTS.md`, line 7, and a word has one owner. — fix: {FIX}"
        )]
    );
}

/// A `## Language` that cannot be read is a finding of its own form, and a hub with no such section is none.
///
/// Scenario: five hubs: one whose section holds no `Owns` statement; one whose statement lists its words in a sentence; one whose `Owns:` is followed by no list; one whose list holds an item with no bold word; and one that owns no word and then holds, under a paragraph `Also owns:`, a list of an `Owns` list's form. A sixth hub has no `## Language`.
///
/// Expected behavior:
/// - each of the first four is one finding, at the line of the form, which says what cannot be read and gives the two forms that can;
/// - the fifth is one finding at the list's first line, which says that the paragraph before it is not `Owns:`, with the two ways to write the items;
/// - the sixth hub gives none.
#[test]
fn a_language_that_cannot_be_read_is_a_finding_of_its_own_form() {
    let form = "Write `Owns:` on a line of its own and, after it, a list whose items each open with the owned word in bold and a colon; or `Owns: no word.` where the part owns none.";
    let section = |body: &str| format!("A part.\n\n## Language\n\n{body}");
    let tree = tree(&[
        ("a", section("Reads from below: nothing.\n")),
        ("b", section("Owns: row and host.\n")),
        ("c", section("Owns:\n\nThe words of the map.\n")),
        ("d", section("Owns:\n\n- row: a folder.\n")),
        (
            "e",
            section("Owns: no word.\n\nAlso owns:\n\n- **also**: a word.\n"),
        ),
        ("f", "A part.\n\n## Rules\n\n- a rule\n".to_owned()),
    ]);

    assert_eq!(
        printed(&tree, &Scope::All),
        [
            format!(
                "[WORD-003] a/AGENTS.md:3: `## Language` holds no `Owns` statement, so the lint cannot read which words the part owns. — fix: {form}"
            ),
            format!(
                "[WORD-003] b/AGENTS.md:5: This `Owns` statement is in no form that the lint reads, so the words it owns are unknown. — fix: {form}"
            ),
            format!(
                "[WORD-003] c/AGENTS.md:5: No list follows this `Owns:`, so the words it owns are unknown. — fix: {form}"
            ),
            format!(
                "[WORD-003] d/AGENTS.md:7: This item of an `Owns` list does not open with a word in bold and a colon after it, so the word it owns is unknown. — fix: {form}"
            ),
            "[WORD-003] e/AGENTS.md:9: This list has the form of an `Owns` list, each item opening with bold text and a colon, and the paragraph before it is not `Owns:`, so whether the part owns its words is unknown. — fix: Put the items under a line that is `Owns:` and nothing else, where the part owns the words; or write them in another form, where it does not.".to_owned(),
        ]
    );
}
