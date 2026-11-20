// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed table of surfaces and `docs/versioning.md`, held to each
//! other and to the form of a change's file: the page's table of surfaces
//! against `surfaces.toml`, its table of keys against the four keys and the
//! six kinds, and its example against the form.

use xtask::changelog::form::{self, Left};
use xtask::changelog::surfaces::{self, Table, Tier};
use xtask::finding::Finding;

/// The page that states the versioning policy.
const PAGE: &str = include_str!("../../../../../docs/versioning.md");

/// The committed table of surfaces.
const SURFACES: &str = include_str!("../../../surfaces.toml");

/// Reads the committed table of surfaces; its faults, when it has any.
fn table() -> Result<Table, Vec<Finding>> {
    surfaces::read("tools/xtask/surfaces.toml", SURFACES)
}

/// Returns the rows of the page's table whose header opens with `| <first>
/// |`: the cells of each row, without the header and the rule under it.
fn rows(first: &str) -> Vec<Vec<&'static str>> {
    PAGE.lines()
        .skip_while(|line| !line.starts_with(&format!("| {first} |")))
        .skip(2)
        .take_while(|line| line.starts_with('|'))
        .map(|line| line.trim_matches('|').split(" | ").map(str::trim).collect())
        .collect()
}

/// Returns each text in backticks of `cell`, in order.
fn quoted(cell: &str) -> Vec<&str> {
    cell.split('`').skip(1).step_by(2).collect()
}

/// The page's table of surfaces and the committed table hold the same
/// surfaces, each with the same files and at the same tier.
///
/// Scenario: the name in backticks of the first column of each row of the
/// page's table of surfaces, the paths in backticks of its third column and
/// the tier of its fourth are set beside the rows of the committed table,
/// `tools/xtask/surfaces.toml`.
///
/// Expected behavior:
/// - the page lists a surface for each row of the table, and the table a
///   row for each surface of the page, in the same order, each with the
///   same files and the same tier. The test below holds the table's own
///   rows, so that two empty tables do not pass here.
#[test]
fn the_page_s_table_and_the_committed_table_hold_the_same_surfaces_files_and_tiers() {
    let page: Vec<(&str, Vec<&str>, &str)> = rows("Surface")
        .iter()
        .map(|cells| (quoted(cells[0])[0], quoted(cells[2]), cells[3]))
        .collect();

    let table = table().expect("the committed table reads");

    let committed: Vec<(&str, Vec<&str>, &str)> = table
        .rows
        .iter()
        .map(|row| {
            let tier = match row.tier {
                Tier::Stable => "stable",
                Tier::Preview => "preview",
            };
            let files = row.files.iter().map(|file| file.path.as_str()).collect();
            (row.name.as_str(), files, tier)
        })
        .collect();
    assert_eq!(page, committed);
}

/// The committed table holds the four surfaces of the tree, each stable and
/// with its files.
///
/// Scenario: the committed table of surfaces is read.
///
/// Expected behavior:
/// - it holds four rows, in this order: the command `importa describe`,
///   stated by the goldens of the JSON output; the line, and what
///   `describe` returns, each stated by its schema; and the registry, stated
///   by its data;
/// - each is stable.
#[test]
fn the_committed_table_holds_the_four_surfaces_of_the_tree_each_stable_and_with_its_files() {
    let rows: Vec<(String, Tier, Vec<String>)> = table()
        .expect("the committed table reads")
        .rows
        .into_iter()
        .map(|row| {
            let files = row.files.into_iter().map(|file| file.path).collect();
            (row.name, row.tier, files)
        })
        .collect();

    let row = |name: &str, file: &str| (name.to_owned(), Tier::Stable, vec![file.to_owned()]);
    assert_eq!(
        rows,
        [
            row(
                "importa describe",
                "crates/faces/cli/tests/it/goldens/json/*.json"
            ),
            row("output.v1", "crates/formats/schemas/output.v1.json"),
            row(
                "description.v1",
                "crates/formats/schemas/description.v1.json"
            ),
            row("registry.v1", "crates/formats/registry.v1.json"),
        ]
    );
}

/// The page's table of keys names the four keys of a change's file, and its
/// row for `kind` the six kinds.
///
/// Scenario: the first column of the page's table of keys, and the texts in
/// backticks of the second column of its first row, are read.
///
/// Expected behavior:
/// - the page's keys are `kind`, `breaks`, `surfaces` and `text`, in that
///   order;
/// - the kinds that its row for `kind` lists are `added`, `changed`,
///   `deprecated`, `removed`, `fixed` and `security`, in that order.
#[test]
fn the_page_s_table_of_keys_names_the_four_keys_and_the_six_kinds() {
    let keys = rows("Key");

    let named: Vec<&str> = keys.iter().map(|cells| quoted(cells[0])[0]).collect();
    assert_eq!(named, ["kind", "breaks", "surfaces", "text"]);
    assert_eq!(
        quoted(keys[0][1]),
        [
            "added",
            "changed",
            "deprecated",
            "removed",
            "fixed",
            "security"
        ]
    );
}

/// The page's example of a change's file has the form that the page gives.
///
/// Scenario: the one block of TOML in the page is read as the change's file
/// that the page names beside it, `changes/describe-command.toml`, and its
/// surfaces are held to the committed table.
///
/// Expected behavior:
/// - the page names that file just above the block;
/// - the example has no fault of its form;
/// - it names `importa describe`, which the committed table holds.
#[test]
fn the_page_s_example_of_a_change_s_file_has_the_form_that_the_page_gives() {
    let (before, rest) = PAGE
        .split_once("```toml\n")
        .expect("the page holds an example");
    let (example, _) = rest.split_once("```").expect("the example is closed");
    let table = table().expect("the committed table reads");

    let read = form::read("changes/describe-command.toml", example);

    assert!(before.ends_with("For example, `changes/describe-command.toml`:\n\n"));
    assert_eq!(read.faults, Vec::new());
    assert_eq!(read.said.surfaces, ["importa describe"]);
    assert_eq!(
        form::held(
            "changes/describe-command.toml",
            &read,
            &table,
            Left::Unknown
        ),
        Vec::new()
    );
}
