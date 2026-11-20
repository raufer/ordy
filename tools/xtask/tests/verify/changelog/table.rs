// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed table of surfaces and `docs/versioning.md`, held to each
//! other and to the form of a change's file: the page's table of surfaces
//! against `surfaces.toml`, its table of keys against the four keys and the
//! six kinds, and its example against the form.

use xtask::changelog::form;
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
/// surfaces, each at the same tier.
///
/// Scenario: the names in backticks of the first column of the page's table
/// of surfaces, with the tier of each row, are set beside the rows of
/// `tools/xtask/surfaces.toml`.
///
/// Expected behavior:
/// - the page lists a surface for each row of the table, and the table a
///   row for each surface of the page, in the same order;
/// - each surface has the same tier in both. The test below holds the
///   table's own rows, so that two empty tables do not pass here.
#[test]
fn the_page_s_table_and_the_table_of_surfaces_hold_the_same_surfaces_at_the_same_tiers() {
    let page: Vec<(&str, &str)> = rows("Surface")
        .iter()
        .map(|cells| (quoted(cells[0])[0], cells[2]))
        .collect();

    let table = table().expect("the committed table reads");

    let committed: Vec<(&str, &str)> = table
        .rows
        .iter()
        .map(|row| {
            let tier = match row.tier {
                Tier::Stable => "stable",
                Tier::Preview => "preview",
            };
            (row.name.as_str(), tier)
        })
        .collect();
    assert_eq!(page, committed);
}

/// The committed table holds the five surfaces of the tree, each with its
/// pins.
///
/// Scenario: the committed table of surfaces is read.
///
/// Expected behavior:
/// - it holds the command `importa describe`, pinned by the goldens of the
///   JSON output; the exit classes, which no file pins alone; and the three
///   formats, each pinned by its schema or by the registry's data;
/// - each is stable.
#[test]
fn the_committed_table_holds_the_five_surfaces_of_the_tree_each_with_its_pins() {
    let rows: Vec<(String, Tier, Vec<String>)> = table()
        .expect("the committed table reads")
        .rows
        .into_iter()
        .map(|row| (row.name, row.tier, row.pins))
        .collect();

    let row = |name: &str, pins: &[&str]| {
        (
            name.to_owned(),
            Tier::Stable,
            pins.iter().map(|pin| (*pin).to_owned()).collect::<Vec<_>>(),
        )
    };
    assert_eq!(
        rows,
        [
            row(
                "importa describe",
                &["crates/faces/cli/tests/it/goldens/json/*.json"]
            ),
            row("exit-classes", &[]),
            row("output.v1", &["crates/formats/schemas/output.v1.json"]),
            row(
                "description.v1",
                &["crates/formats/schemas/description.v1.json"]
            ),
            row("registry.v1", &["crates/formats/registry.v1.json"]),
        ]
    );
}

/// The page's table of keys names the four keys of a change's file, and its
/// row for `kind` the six kinds.
///
/// Scenario: the first column of the page's table of keys, and the texts in
/// backticks of the row for `kind`, are set beside the keys and the kinds
/// that `CHANGE-001` holds a file to.
///
/// Expected behavior:
/// - the page's keys are `kind`, `breaks`, `surfaces` and `text`, in the
///   order of the lint's own list;
/// - the page's kinds are `added`, `changed`, `deprecated`, `removed`,
///   `fixed` and `security`, in the order of the lint's own list.
#[test]
fn the_page_s_table_of_keys_names_the_four_keys_and_the_six_kinds() {
    let keys = rows("Key");

    let named: Vec<&str> = keys.iter().map(|cells| quoted(cells[0])[0]).collect();
    assert_eq!(named, ["kind", "breaks", "surfaces", "text"]);
    assert_eq!(named, form::KEYS);
    let kinds = quoted(keys[0][1]);
    assert_eq!(
        kinds,
        [
            "added",
            "changed",
            "deprecated",
            "removed",
            "fixed",
            "security"
        ]
    );
    assert_eq!(kinds, form::KINDS);
}

/// The page's example of a change's file has the form that the page gives.
///
/// Scenario: the one block of TOML in the page is read as the change's file
/// that the page names beside it, `changes/describe-command.toml`, against
/// the committed table of surfaces.
///
/// Expected behavior:
/// - the page names that file just above the block;
/// - the example has no fault of its form, and names `importa describe`.
#[test]
fn the_page_s_example_of_a_change_s_file_has_the_form_that_the_page_gives() {
    let (before, rest) = PAGE
        .split_once("```toml\n")
        .expect("the page holds an example");
    let (example, _) = rest.split_once("```").expect("the example is closed");

    let table = table().expect("the committed table reads");

    let read = form::read("changes/describe-command.toml", example, &table);

    assert!(before.ends_with("For example, `changes/describe-command.toml`:\n\n"));
    assert_eq!(read.faults, Vec::new());
    assert_eq!(read.surfaces, ["importa describe"]);
}
