// SPDX-License-Identifier: MIT OR Apache-2.0
//! The form of one hub: its header, its sections, its `## Language`, its
//! first line and its map.

use std::collections::BTreeSet;

use super::{GEN, printed, with};
use crate::stages::guides::Scope;
use crate::stages::guides::shape::{findings, rising};

/// A hub's header holds no heading.
///
/// Scenario: the program's hub opens with a title, `# The program`, then holds a third-level heading before its first section.
///
/// Expected behavior:
/// - each heading before the first section is one finding at its line, the title's at line 1 and the other's at line 3;
/// - a third-level heading after the first section is none.
#[test]
fn a_hub_s_header_holds_no_heading() {
    let tree = with("crates/hosts/importa", |_| {
        "# The program\nThe program.\n### More\n\n## Rules\n\n### A group\n\n- A rule.\n".to_owned()
    });
    let fix = " — fix: Remove the heading: the header opens with the one sentence that says what the part is.";

    let found: Vec<String> = printed(&tree)
        .into_iter()
        .filter(|line| line.contains("header"))
        .collect();

    assert_eq!(
        found,
        [
            format!(
                "[GUIDE-003] crates/hosts/importa/AGENTS.md:1: The header holds the heading `The program`, and a hub's header holds none.{fix}"
            ),
            format!(
                "[GUIDE-003] crates/hosts/importa/AGENTS.md:3: The header holds the heading `More`, and a hub's header holds none.{fix}"
            ),
        ]
    );
}

/// A hub's sections are the fixed ones, each once, in the fixed order.
///
/// Scenario: the tool's hub holds `## Notes`; then `## Rules` twice; then `## Pointers` before `## Commands`; then all five in reverse.
///
/// Expected behavior:
/// - `## Notes` is one finding at its line, which names the five sections;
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
    let reversed = about("The tool.\n## Pointers\n## Commands\n## Language\n## Map\n## Rules\n");
    let lines: Vec<&str> = reversed
        .iter()
        .filter(|line| line.contains("out of order"))
        .filter_map(|line| line.split(": ").next())
        .collect();
    assert_eq!(
        lines,
        [
            "[GUIDE-003] tools/xtask/AGENTS.md:3",
            "[GUIDE-003] tools/xtask/AGENTS.md:4",
            "[GUIDE-003] tools/xtask/AGENTS.md:5",
            "[GUIDE-003] tools/xtask/AGENTS.md:6",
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
