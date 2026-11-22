// SPDX-License-Identifier: MIT OR Apache-2.0
//! The form of one hub: its header, its headings and sections, what it holds
//! that is no Markdown, its `## Language`, its first line and its map.

use std::collections::BTreeSet;

use super::stand_in::{GEN, clean, printed, with};
use crate::stages::guides::Scope;
use crate::stages::guides::shape::{findings, rising};

/// A hub's header holds no heading, and a third-level heading after the first section is not judged.
///
/// Scenario: the program's hub opens with its line, then holds a first-level heading and a third-level one before its first section, and a third-level heading inside that section.
///
/// Expected behavior:
/// - each heading before the first section is one finding at its line, at lines 3 and 5;
/// - the third-level heading inside the section gives nothing: the two findings are all that is found.
#[test]
fn a_hub_s_header_holds_no_heading() {
    let tree = with("crates/hosts/importa", |_| {
        "The program.\n\n# A title\n\n### More\n\n## Rules\n\n### A group\n\n- A rule.\n".to_owned()
    });
    let fix = " — fix: Remove the heading: the header opens with the one sentence that says what the part is.";

    assert_eq!(
        printed(&tree),
        [
            format!(
                "[GUIDE-003] crates/hosts/importa/AGENTS.md:3: The header holds the heading `A title`, and a hub's header holds none.{fix}"
            ),
            format!(
                "[GUIDE-003] crates/hosts/importa/AGENTS.md:5: The header holds the heading `More`, and a hub's header holds none.{fix}"
            ),
        ]
    );
}

/// A hub opens with its header, a line of text, and one that opens with a blank line or a heading is a finding at its first line.
///
/// Scenario: the program's hub, whose part has a line of its own, opens with a blank line; then with a first-level heading above its line. The root hub, whose first line is written by hand, opens with its first section.
///
/// Expected behavior:
/// - each is one finding at line 1, which says that the hub does not open with its header, and nothing else is found: a heading on the first line is not a second finding;
/// - for the program's hub the fix is the generator, which writes the part's own line above what the hub holds;
/// - for the root hub the fix is to write the sentence.
#[test]
fn a_hub_opens_with_its_header_a_line_of_text() {
    let what = "The hub does not open with its header, the one sentence that says what the part is: its first line is blank, a heading, or no line of text.";
    let generated = " — fix: Run `cargo xtask gen`, which writes the part's own line above what the hub holds, and commit what it writes.";
    let program = |text: &'static str| printed(&with("crates/hosts/importa", |_| text.to_owned()));

    assert_eq!(
        program("\nThe program.\n\n## Rules\n\n- A rule.\n"),
        [format!(
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:1: {what}{generated}"
        )]
    );
    assert_eq!(
        program("# The program\n\nThe program.\n\n## Rules\n\n- A rule.\n"),
        [format!(
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:1: {what}{generated}"
        )]
    );
    let root = with("", |text| text.replacen("The fake tree.\n\n", "", 1));
    assert_eq!(
        printed(&root),
        [format!(
            "[GUIDE-003] AGENTS.md:1: {what} — fix: Write on the first line the one sentence that says what the part is."
        )]
    );
}

/// A hub holds no first-level heading after its first section, of either form.
///
/// Scenario: the program's hub holds, after `## Rules`, a heading written `# Notes`, a heading underlined with `=`, and a third-level heading.
///
/// Expected behavior:
/// - each first-level heading is one finding at its line, at lines 7 and 11, which names it and the five sections;
/// - the third-level heading gives nothing.
#[test]
fn a_hub_holds_no_first_level_heading_after_its_first_section() {
    let tree = with("crates/hosts/importa", |_| {
        "The program.\n\n## Rules\n\n- A rule.\n\n# Notes\n\n- A note.\n\nMore\n====\n\n### A group\n".to_owned()
    });
    let rest = ", and a hub holds none: its sections are `## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers` alone. — fix: Make its lines part of the section that owns them, or move them to the page that is their one home, and remove the heading.";

    assert_eq!(
        printed(&tree),
        [
            format!(
                "[GUIDE-003] crates/hosts/importa/AGENTS.md:7: `# Notes` is a first-level heading{rest}"
            ),
            format!(
                "[GUIDE-003] crates/hosts/importa/AGENTS.md:11: `# More` is a first-level heading{rest}"
            ),
        ]
    );
}

/// A hub holds no raw HTML, and no marker of the generated map beyond the two of its one map.
///
/// Scenario: the hub of `tools` holds its map, current; after it a block of HTML, a line of text with a pair of tags, and a second pair of markers with a line between them.
///
/// Expected behavior:
/// - the block and the line of tags are one finding each at their lines, 9 and 11, which says that a hub is Markdown and names the two markers;
/// - each marker of the second pair is one finding at its line, 13 and 15;
/// - the hub's one map, current, gives nothing.
#[test]
fn a_hub_holds_no_raw_html_and_no_marker_beyond_its_one_map_s_two() {
    let begin = "<!-- begin generated map -->";
    let end = "<!-- end generated map -->";
    let text = format!(
        "The tools.\n\n## Map\n\n{begin}\n- [`xtask/`](xtask/AGENTS.md): the tool.\n{end}\n\n<div>x</div>\n\nA <b>word</b>.\n\n{begin}\n- ghost\n{end}\n"
    );
    let html = format!(
        "The hub holds raw HTML, and a hub is Markdown: the only HTML it holds is `{begin}` and `{end}`, each flush left on a line of its own. — fix: Write the line as Markdown, or remove it."
    );
    let stray = format!(
        "The hub holds a marker of the generated map beyond the two of its one map. — fix: Remove the marker: a hub holds one `{begin}`, and the one `{end}` that closes it."
    );

    assert_eq!(
        printed(&with("tools", |_| text.clone())),
        [
            format!("[GUIDE-003] tools/AGENTS.md:9: {html}"),
            format!("[GUIDE-003] tools/AGENTS.md:11: {html}"),
            format!("[GUIDE-003] tools/AGENTS.md:13: {stray}"),
            format!("[GUIDE-003] tools/AGENTS.md:15: {stray}"),
        ]
    );
}

/// A hub that is a symbolic link is a finding, whatever it holds.
///
/// Scenario: the clean tree, where the hub of `tools`, in its form, is a symbolic link.
///
/// Expected behavior:
/// - one finding at line 1 of that hub, which says that a hub is a file of its own and what to do;
/// - nothing else is found: the hub is read through the link, and is in its form.
#[test]
fn a_hub_that_is_a_symbolic_link_is_a_finding() {
    let mut tree = clean();
    tree.links.insert("tools".to_owned());

    assert_eq!(
        printed(&tree),
        [
            "[GUIDE-003] tools/AGENTS.md:1: The hub is a symbolic link, and a hub is a file of its own: what a link leads to may lie outside the repository, and `cargo xtask gen` writes through no link. — fix: Replace the link by a file that holds the hub's text."
        ]
    );
}

/// A hub's sections are the fixed ones, each once, in the fixed order.
///
/// Scenario: the tool's hub holds `## Notes`; then a heading `Notes` underlined with `-` and a heading `## Extra` indented by one space; then `## Rules` twice; then `## Pointers` before `## Commands`; then all five in reverse.
///
/// Expected behavior:
/// - `## Notes` is one finding at its line, which names the five sections;
/// - the underlined heading and the indented one are second-level headings like any other: one finding each, at lines 5 and 8;
/// - the second `## Rules` is one finding at its line, which names the line of the first;
/// - of two sections that changed places, the earlier one stays and the later one is out of order;
/// - of five in reverse, the first stays and each of the four after it is out of order.
#[test]
fn a_hub_s_sections_are_the_fixed_ones_each_once_in_the_fixed_order() {
    let fixed = "`## Rules`, `## Map`, `## Language`, `## Commands`, `## Pointers`";
    let about = |text: &str| {
        let tree = with("tools/xtask", |_| text.to_owned());
        printed(&tree)
    };

    assert_eq!(
        about("The tool.\n\n## Rules\n\n## Notes\n\n## Language\n"),
        [format!(
            "[GUIDE-003] tools/xtask/AGENTS.md:5: `## Notes` is no section of a hub, which holds {fixed} alone. — fix: Move its lines to the section that owns them, or to the page that is their one home, and remove the heading."
        )]
    );
    let heads: Vec<String> =
        about("The tool.\n\n## Rules\n\nNotes\n-----\n\n ## Extra\n\n## Language\n")
            .iter()
            .filter_map(|line| line.split(", which holds").next().map(str::to_owned))
            .collect();
    assert_eq!(
        heads,
        [
            "[GUIDE-003] tools/xtask/AGENTS.md:5: `## Notes` is no section of a hub",
            "[GUIDE-003] tools/xtask/AGENTS.md:8: `## Extra` is no section of a hub",
        ]
    );
    assert_eq!(
        about("The tool.\n\n## Rules\n\n## Language\n\n## Rules\n"),
        [
            "[GUIDE-003] tools/xtask/AGENTS.md:7: `## Rules` is given again, first at line 3. — fix: Merge the two into one section."
        ]
    );
    assert_eq!(
        about("The tool.\n\n## Rules\n\n## Language\n\n## Pointers\n\n## Commands\n"),
        [format!(
            "[GUIDE-003] tools/xtask/AGENTS.md:9: `## Commands` is out of order: a hub's sections run {fixed}. — fix: Move the section to its place in that order."
        )]
    );
    let reversed = about("The tool.\n\n## Pointers\n## Commands\n## Language\n## Map\n## Rules\n");
    let lines: Vec<&str> = reversed
        .iter()
        .filter(|line| line.contains("out of order"))
        .filter_map(|line| line.split(": ").next())
        .collect();
    assert_eq!(
        lines,
        [
            "[GUIDE-003] tools/xtask/AGENTS.md:4",
            "[GUIDE-003] tools/xtask/AGENTS.md:5",
            "[GUIDE-003] tools/xtask/AGENTS.md:6",
            "[GUIDE-003] tools/xtask/AGENTS.md:7",
        ]
    );
}

/// `## Language` is where the hub's class requires it, and nowhere else.
///
/// Scenario: the tool's hub, a language hub, and the hub of `crates`, the workspace hub, each lose `## Language`; the program's hub, a hub, gains one, and so does the hub of `tools`.
///
/// Expected behavior:
/// - each hub that lost it gives one finding at line 1, which names its class;
/// - each hub that gained it gives one finding at the section's line, which names its class.
#[test]
fn language_is_where_the_class_requires_it_and_nowhere_else() {
    let add = " — fix: Add `## Language` after `## Map`, with what the part owns, reads from below, translates at and never says.";
    let moved = " — fix: Move its words to the nearest language hub above, and remove the section.";
    let lost = |folder: &str| {
        let tree = with(folder, |text| {
            text.replace("## Language\n\nOwns: no word.\n", "")
        });
        printed(&tree)
    };
    let gained = |folder: &str| {
        let tree = with(folder, |text| {
            format!("{text}\n## Language\n\nOwns: no word.\n")
        });
        printed(&tree)
    };

    assert_eq!(
        lost("tools/xtask"),
        [format!(
            "[GUIDE-003] tools/xtask/AGENTS.md:1: The hub is a language hub and has no `## Language`.{add}"
        )]
    );
    assert_eq!(
        lost("crates"),
        [format!(
            "[GUIDE-003] crates/AGENTS.md:1: The hub is the workspace hub and has no `## Language`.{add}"
        )]
    );
    assert_eq!(
        gained("crates/hosts/importa"),
        [format!(
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:7: The hub is a hub and carries `## Language`, which only the workspace hub and a language hub carry.{moved}"
        )]
    );
    assert_eq!(
        gained("tools"),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:9: The hub is a hub and carries `## Language`, which only the workspace hub and a language hub carry.{moved}"
        )]
    );
}

/// A hub's first line is its part's own line, and a part with no line of its own keeps the line written by hand.
///
/// Scenario: the row's hub, whose line is the map's, and the program's hub, whose line is its doc text's, each open with another line; so do the hubs of `crates` and of the root, which have no line of their own.
///
/// Expected behavior:
/// - the row's hub and the program's each give one finding at line 1, which names the source and gives the line;
/// - the member's hub and the root's give nothing for their first line: only the maps above them, which take that line, are no longer current.
#[test]
fn a_hub_s_first_line_is_its_part_s_own_line() {
    let reworded = |folder: &str| {
        let tree = with(folder, |text| {
            let rest = text.split_once('\n').map_or("", |(_, rest)| rest);
            format!("Another line.\n{rest}")
        });
        printed(&tree)
            .into_iter()
            .filter(|line| line.contains("first line"))
            .collect::<Vec<_>>()
    };

    assert_eq!(
        reworded("crates/hosts"),
        [format!(
            "[GUIDE-003] crates/hosts/AGENTS.md:1: The hub's first line is not its part's own line, its `says` line in `crates/map.toml`, which reads: The programs.{GEN}"
        )]
    );
    assert_eq!(
        reworded("crates/hosts/importa"),
        [format!(
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:1: The hub's first line is not its part's own line, the first `//!` paragraph of `crates/hosts/importa/src/main.rs`, which reads: The program.{GEN}"
        )]
    );
    assert_eq!(reworded("crates"), Vec::<String>::new());
    assert_eq!(reworded(""), Vec::<String>::new());
}

/// A hub whose folder holds a part carries the generated map, under `## Map`, closed, and current.
///
/// Scenario: the hub of `tools`, whose folder holds the tool, loses its markers; holds a line written by hand between them, after the right line and then in its place, and then holds no line; holds them under the section before `## Map`, and then under the one after it; and holds no closing marker. The program's hub, whose folder holds no part, gains the markers.
///
/// Expected behavior:
/// - with no markers: one finding at `## Map`, which counts the one part;
/// - with a line written by hand after the right one, with one in its place, and with no line: one finding at the first line that differs, the line written by hand or the closing marker, which counts what `gen` writes and what the hub holds;
/// - before `## Map` and after it, never closed, and where the folder holds no part: one finding each at the opening marker.
#[test]
fn a_hub_s_map_is_generated_placed_closed_and_current() {
    let begin = "<!-- begin generated map -->";
    let end = "<!-- end generated map -->";
    let line = "- [`xtask/`](xtask/AGENTS.md): the tool.";
    let tools = |text: String| printed(&with("tools", |_| text.clone()));

    assert_eq!(
        tools(format!("The tools.\n\n## Map\n\n{line}\n")),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:3: The hub has no generated map, and its folder holds 1 part(s) that the map lists. — fix: Put `{begin}` and `{end}` on lines of their own under `## Map`, and run `cargo xtask gen`."
        )]
    );
    assert_eq!(
        tools(format!(
            "The tools.\n\n## Map\n\n{begin}\n{line}\n- by hand\n{end}\n"
        )),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:7: The generated map differs from this line on from what the parts under the folder give: `cargo xtask gen` writes 1 line(s) between the markers, and the hub holds 2.{GEN}"
        )]
    );
    assert_eq!(
        tools(format!(
            "The tools.\n\n## Map\n\n{begin}\n- by hand\n{end}\n"
        )),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:6: The generated map differs from this line on from what the parts under the folder give: `cargo xtask gen` writes 1 line(s) between the markers, and the hub holds 1.{GEN}"
        )]
    );
    assert_eq!(
        tools(format!("The tools.\n\n## Map\n\n{begin}\n{end}\n")),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:6: The generated map differs from this line on from what the parts under the folder give: `cargo xtask gen` writes 1 line(s) between the markers, and the hub holds 0.{GEN}"
        )]
    );
    assert_eq!(
        tools(format!(
            "The tools.\n\n## Rules\n\n{begin}\n{line}\n{end}\n\n## Map\n"
        )),
        [
            "[GUIDE-003] tools/AGENTS.md:5: The generated map sits outside `## Map`. — fix: Move its markers under `## Map`, and run `cargo xtask gen`."
        ]
    );
    assert_eq!(
        tools(format!(
            "The tools.\n\n## Map\n\n## Commands\n\n{begin}\n{line}\n{end}\n"
        )),
        [
            "[GUIDE-003] tools/AGENTS.md:7: The generated map sits outside `## Map`. — fix: Move its markers under `## Map`, and run `cargo xtask gen`."
        ]
    );
    assert_eq!(
        tools(format!(
            "The tools.\n\n## Map\n\n{begin}\n{line}\n\n## Commands\n{end}\n"
        )),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:5: The generated map never closes before the next heading. — fix: Put `{end}` on a line of its own after its lines."
        )]
    );
    let program = with("crates/hosts/importa", |text| {
        format!("{text}\n## Map\n\n{begin}\n{end}\n")
    });
    assert_eq!(
        printed(&program),
        [
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:9: The hub has a generated map, and its folder holds no crate and no place that a map lists. — fix: Remove the markers and keep their lines as text written by hand, or remove `## Map` when nothing is left in it."
        ]
    );
}

/// A hub whose lines end `\r\n` is judged as the hub it is.
///
/// Scenario: the clean tree, where each of the six hubs, three of them with a generated map, is written with `\r\n` at the end of every line.
///
/// Expected behavior:
/// - nothing is found: each marker is one marker, each map is current, and each first line is its part's own.
#[test]
fn a_hub_whose_lines_end_with_a_carriage_return_is_judged_as_the_hub_it_is() {
    let mut tree = clean();
    for text in tree.hubs.values_mut() {
        *text = text.replace('\n', "\r\n");
    }

    assert_eq!(printed(&tree), Vec::<String>::new());
}

/// A hub outside the scope of the run is not judged, and neither is a missing one.
///
/// Scenario: the clean tree loses the program's hub and the tool's hub loses `## Language`; the run judges the hubs above a path of `crates/hosts/importa` alone.
///
/// Expected behavior:
/// - the missing hub of the program is found, with the map of the row above it, which no longer links it;
/// - nothing of `tools/xtask` is.
#[test]
fn a_hub_outside_the_scope_is_not_judged() {
    let mut tree = with("tools/xtask", |text| {
        text.replace("## Language\n\nOwns: no word.\n", "")
    });
    tree.hubs.remove("crates/hosts/importa");
    let scope = Scope::Owners(BTreeSet::from(
        ["", "crates", "crates/hosts", "crates/hosts/importa"].map(str::to_owned),
    ));

    let heads: Vec<String> = findings(&tree, &scope)
        .iter()
        .map(|finding| format!("{}:{}", finding.path, finding.line))
        .collect();

    assert_eq!(
        heads,
        [
            "crates/hosts/importa/AGENTS.md:1",
            "crates/hosts/AGENTS.md:6"
        ]
    );
}

/// What stays in place is the longest run of sections that never falls, the earliest where several are as long.
///
/// Scenario: ranks in order, with the first out of place, two that changed places, all in reverse, and none.
///
/// Expected behavior:
/// - in order, every position stays;
/// - with the last rank first, the three after it stay;
/// - of two that changed places, and of five in reverse, the first stays;
/// - none gives none.
#[test]
fn what_stays_in_place_is_the_longest_run_that_never_falls() {
    assert_eq!(rising(&[0, 1, 2, 3, 4]), [4, 3, 2, 1, 0]);
    assert_eq!(rising(&[4, 0, 1, 2]), [3, 2, 1]);
    assert_eq!(rising(&[1, 0]), [0]);
    assert_eq!(rising(&[4, 3, 2, 1, 0]), [0]);
    assert_eq!(rising(&[]), Vec::<usize>::new());
}
