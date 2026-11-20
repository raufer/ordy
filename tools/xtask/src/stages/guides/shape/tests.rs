// SPDX-License-Identifier: MIT OR Apache-2.0
//! `GUIDE-003`, judgment by judgment, on trees built by hand.

use std::collections::BTreeSet;

use super::{findings, rising};
use crate::stages::guides::Scope;
use crate::stages::guides::tree::{Source, Tree};

/// What mends a stale generated line, as every such finding ends.
const GEN: &str = " — fix: Run `cargo xtask gen`, and commit what it writes.";

/// A tree of the program and the tool, where every owed hub stands in its
/// form: the root, `crates`, the row `hosts`, the program, `tools` and the
/// tool.
fn clean() -> Tree {
    let mut tree = Tree {
        crates: ["crates/hosts/importa", "tools/xtask"]
            .map(str::to_owned)
            .to_vec(),
        ..Tree::default()
    };
    let hubs = [
        (
            "",
            "The fake tree.\n\n## Rules\n\n- A rule.\n\n## Map\n\n<!-- begin generated map -->\n- [`crates/`](crates/AGENTS.md): the workspace.\n- [`tools/`](tools/AGENTS.md): the tools.\n<!-- end generated map -->\n",
        ),
        (
            "crates",
            "The workspace.\n\n## Map\n\n<!-- begin generated map -->\n- [`hosts/`](hosts/AGENTS.md): the programs.\n<!-- end generated map -->\n\n## Language\n\nOwns: no word.\n",
        ),
        (
            "crates/hosts",
            "The programs.\n\n## Map\n\n<!-- begin generated map -->\n- [`importa/`](importa/AGENTS.md): the program.\n<!-- end generated map -->\n",
        ),
        (
            "crates/hosts/importa",
            "The program.\n\n## Rules\n\n- A rule.\n",
        ),
        (
            "tools",
            "The tools.\n\n## Map\n\n<!-- begin generated map -->\n- [`xtask/`](xtask/AGENTS.md): the tool.\n<!-- end generated map -->\n",
        ),
        (
            "tools/xtask",
            "The tool.\n\n## Rules\n\n- A rule.\n\n## Language\n\nOwns: no word.\n\n## Commands\n\nNone.\n\n## Pointers\n\nNone.\n",
        ),
    ];
    for (folder, text) in hubs {
        tree.hubs.insert(folder.to_owned(), text.to_owned());
        tree.owed.insert(folder.to_owned());
    }
    tree.sources.insert(
        "crates/hosts".to_owned(),
        Source::Says("The programs.".to_owned()),
    );
    tree.rank.insert("crates/hosts".to_owned(), 0);
    for (folder, file, line) in [
        (
            "crates/hosts/importa",
            "crates/hosts/importa/src/main.rs",
            "The program.",
        ),
        ("tools/xtask", "tools/xtask/src/lib.rs", "The tool."),
    ] {
        tree.sources.insert(
            folder.to_owned(),
            Source::Doc {
                file: file.to_owned(),
                line: Some(line.to_owned()),
            },
        );
    }
    tree
}

/// The lines that the findings of `tree` print, every hub judged.
fn printed(tree: &Tree) -> Vec<String> {
    findings(tree, &Scope::All)
        .iter()
        .map(ToString::to_string)
        .collect()
}

/// The clean tree with the hub in `folder` rewritten by `change`.
fn with(folder: &str, change: impl Fn(&str) -> String) -> Tree {
    let mut tree = clean();
    let text = tree.hubs.get(folder).map(|text| change(text));
    if let Some(text) = text {
        tree.hubs.insert(folder.to_owned(), text);
    }
    tree
}

/// A tree where every owed hub stands in its form gives nothing.
///
/// Scenario: the tree of the program and the tool, with its six hubs, each in the fixed form with its generated lines current.
///
/// Expected behavior:
/// - the lint finds nothing.
#[test]
fn a_tree_whose_hubs_stand_in_their_form_gives_nothing() {
    assert_eq!(printed(&clean()), Vec::<String>::new());
}

/// Every part that owes a hub has one: the root, a crate, a member and a folder between a crate and the top.
///
/// Scenario: the clean tree loses, one at a time, its root hub, the program's hub, the hub of the member `tools`, and the hub of the row `hosts`; then `docs`, a member on disk, owes a hub and has none.
///
/// Expected behavior:
/// - each gives one finding at the hub that is missing, at line 1, which says what the folder is;
/// - the fix names `## Map` with its markers where the folder holds a part, and `## Language` where its class requires it: neither for the program, the map for `tools`, the language for `docs`.
#[test]
fn every_part_that_owes_a_hub_has_one() {
    let without = |folder: &str| {
        let mut tree = clean();
        tree.hubs.remove(folder);
        printed(&tree)
            .into_iter()
            .filter(|line| line.contains("has no root hub") || line.contains("has no hub"))
            .collect::<Vec<_>>()
    };
    let write = |path: &str, parts: &str| {
        format!(
            " — fix: Write `{path}`, short, from what is in fact under the folder: a first line that says what the part is, `## Rules` with what holds there{parts}; then run `cargo xtask gen`, which writes the generated lines."
        )
    };
    let map = ", `## Map` holding `<!-- begin generated map -->` and `<!-- end generated map -->`";

    assert_eq!(
        without(""),
        [format!(
            "[GUIDE-003] AGENTS.md:1: The repository has no root hub.{}",
            write("AGENTS.md", map)
        )]
    );
    assert_eq!(
        without("crates/hosts/importa"),
        [format!(
            "[GUIDE-003] crates/hosts/importa/AGENTS.md:1: The crate `crates/hosts/importa` has no hub, and every crate has one.{}",
            write("crates/hosts/importa/AGENTS.md", "")
        )]
    );
    assert_eq!(
        without("tools"),
        [format!(
            "[GUIDE-003] tools/AGENTS.md:1: The member `tools` has no hub, and every member has one.{}",
            write("tools/AGENTS.md", map)
        )]
    );
    assert_eq!(
        without("crates/hosts"),
        [format!(
            "[GUIDE-003] crates/hosts/AGENTS.md:1: The folder `crates/hosts` lies between a crate and the repository's top and has no hub, and every such folder has one.{}",
            write("crates/hosts/AGENTS.md", map)
        )]
    );
    let mut tree = clean();
    tree.owed.insert("docs".to_owned());
    assert!(printed(&tree).contains(&format!(
        "[GUIDE-003] docs/AGENTS.md:1: The member `docs` has no hub, and every member has one.{}",
        write("docs/AGENTS.md", ", `## Language`")
    )));
}

/// A hub stands only where one is owed, or inside a crate, or at a place of the table.
///
/// Scenario: the clean tree gains a hub in `docs/spec`, which is no crate, lies in none, is between no crate and the top, and is no member; then one in `tools/xtask/src/map`, a folder inside a crate; then one in `crates/utils`, a row of the table that holds no crate.
///
/// Expected behavior:
/// - the first gives one finding at that hub;
/// - the hub inside a crate and the hub of the listed row are admitted: neither is such a finding.
#[test]
fn a_hub_stands_only_where_one_is_owed_or_admitted() {
    let mut tree = clean();
    tree.hubs
        .insert("docs/spec".to_owned(), "The pages.\n".to_owned());

    assert_eq!(
        printed(&tree),
        [
            "[GUIDE-003] docs/spec/AGENTS.md:1: No hub is owed here, and none may stand here: the folder is no crate and lies in none, is no folder between a crate and the repository's top, and is no member. — fix: Move each of its rules to the hub of the folder above, and remove this hub."
        ]
    );
    for admitted in ["tools/xtask/src/map", "crates/utils"] {
        let mut tree = clean();
        tree.hubs
            .insert(admitted.to_owned(), "A part.\n".to_owned());
        let found = printed(&tree);
        assert!(
            found
                .iter()
                .all(|line| !line.contains("No hub is owed here")),
            "{admitted}: {found:?}"
        );
    }
}

/// A part whose file has no first doc paragraph is a finding at the file.
///
/// Scenario: the program's `src/main.rs` holds no `//!` paragraph, so the program has a source and no line.
///
/// Expected behavior:
/// - one finding at the file, which names the hub that takes its line from it;
/// - the hub's first line is not judged against a line that does not exist.
#[test]
fn a_part_whose_file_has_no_doc_paragraph_is_a_finding_at_the_file() {
    let mut tree = clean();
    tree.sources.insert(
        "crates/hosts/importa".to_owned(),
        Source::Doc {
            file: "crates/hosts/importa/src/main.rs".to_owned(),
            line: None,
        },
    );

    let found = printed(&tree);

    assert!(
        found.contains(&"[GUIDE-003] crates/hosts/importa/src/main.rs:1: The file has no first `//!` paragraph, and the hub of `crates/hosts/importa/` and the map above it take their line from it. — fix: Open the file's documentation with a `//!` line that says in one sentence what the part is.".to_owned()),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .all(|line| !line.starts_with("[GUIDE-003] crates/hosts/importa/AGENTS.md")),
        "{found:?}"
    );
}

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
/// Scenario: the hub of `tools`, whose folder holds the tool, loses its markers; holds a line written by hand between them, after the right line and then in its place, and then holds no line; holds them under another section; and holds no closing marker. The program's hub, whose folder holds no part, gains the markers.
///
/// Expected behavior:
/// - with no markers: one finding at `## Map`, which counts the one part;
/// - with a line written by hand after the right one, with one in its place, and with no line: one finding at the first line that differs, the line written by hand or the closing marker, which counts what `gen` writes and what the hub holds;
/// - outside `## Map`, never closed, and where the folder holds no part: one finding each at the opening marker.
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
