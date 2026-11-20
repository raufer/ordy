// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a crate's folder puts it (MAP-002): `crates/<row>/<crate>`,
//! `crates/<row>` for a row that is one crate, the folder of a layer of a
//! context, or `tools/<name>` for a tool that the map lists. A folder that is
//! none of these puts the crate nowhere, and so does a folder whose name is
//! not its crate's.

use crate::finding::Finding;
use crate::map::table::{Holds, Table};
use crate::map::workspace::{Member, PUBLISHED, published};
use crate::stages::quoted;

/// The id of a crate that sits in no row, context, layer or tool.
pub const LINT: &str = "MAP-002";

/// Names where the map puts a crate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// In a row that is not the contexts' own.
    Row(String),
    /// In a layer of a context.
    Layer {
        /// The context.
        context: String,
        /// The layer.
        layer: String,
    },
    /// A member outside the rows, under `tools/`.
    Tool(String),
}

impl Place {
    /// Returns the place as a reader names it, such as ``layer `domain` of context `engine` ``.
    #[must_use]
    pub fn shown(&self) -> String {
        match self {
            Self::Row(row) => format!("row `{row}`"),
            Self::Layer { context, layer } => format!("layer `{layer}` of context `{context}`"),
            Self::Tool(tool) => format!("tool `{tool}`"),
        }
    }

    /// Returns the row the place is in; the contexts' row for a layer, and
    /// none for a tool.
    #[must_use]
    pub fn row<'t>(&'t self, table: &'t Table) -> Option<&'t str> {
        match self {
            Self::Row(row) => Some(row),
            Self::Layer { .. } => table.contexts_row().map(|row| row.name.as_str()),
            Self::Tool(_) => None,
        }
    }
}

/// Holds a member and where the map puts it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed<'w> {
    /// The member.
    pub member: &'w Member,
    /// Its place.
    pub place: Place,
}

/// Returns where the map puts a member, or the finding that says it is
/// nowhere. A folder that names a place but not its crate is a finding too,
/// and the crate keeps the place, so that its dependencies are still judged.
#[must_use]
pub fn locate(table: &Table, member: &Member) -> (Option<Place>, Option<Finding>) {
    let parts: Vec<&str> = member.folder.split('/').collect();
    let place = match parts.as_slice() {
        ["tools", tool] => {
            return match table.tool(tool) {
                Some(_) => (
                    Some(Place::Tool((*tool).to_owned())),
                    named(member, tool, tool),
                ),
                None => (None, Some(unlisted_tool(member, tool))),
            };
        }
        ["crates", row] => table
            .row(row)
            .filter(|(_, found)| found.holds == Holds::Itself)
            .map(|_| (Place::Row((*row).to_owned()), *row)),
        ["crates", row, leaf] => table
            .row(row)
            .filter(|(_, found)| found.holds == Holds::Crates)
            .map(|_| (Place::Row((*row).to_owned()), *leaf)),
        ["crates", row, context, layer, leaf] => table
            .row(row)
            .filter(|(_, found)| found.holds == Holds::Contexts)
            .filter(|_| table.contexts.iter().any(|known| known.name == *context))
            .filter(|_| table.layer(layer).is_some())
            .map(|_| {
                let place = Place::Layer {
                    context: (*context).to_owned(),
                    layer: (*layer).to_owned(),
                };
                (place, *leaf)
            }),
        _ => None,
    };
    match place {
        Some((place, leaf)) => (Some(place), named(member, leaf, &published(leaf))),
        None => (None, Some(nowhere(table, member))),
    }
}

/// The finding when a crate is not named for its folder: a tool by the
/// folder's name, `wanted`, and a crate of the product by the name that
/// [`published`] gives its folder.
fn named(member: &Member, leaf: &str, wanted: &str) -> Option<Finding> {
    (wanted != member.name).then(|| {
        Finding::new(
            LINT,
            &member.manifest,
            1,
            &format!(
                "The crate `{}` sits in the folder `{}`, whose name is `{leaf}`, so its manifest names it `{wanted}`: a crate of the product is named `{PUBLISHED}` and its folder's name, the program `{}` alone, and a tool by its folder's name.",
                member.name,
                member.folder,
                published(PUBLISHED.trim_end_matches('-'))
            ),
            &format!(
                "Set `name` to `{wanted}` in this manifest, or rename the folder, and change its entry in `members` of the root `Cargo.toml` with it."
            ),
        )
    })
}

fn unlisted_tool(member: &Member, tool: &str) -> Finding {
    Finding::new(
        LINT,
        &member.manifest,
        1,
        &format!(
            "The crate `{}` sits in `tools/{tool}`, and `crates/map.toml` lists no tool `{tool}`.",
            member.name
        ),
        &format!(
            "Add `[tool.{tool}]` with its `may_depend_on` to `crates/map.toml`, or move the crate into a row's folder under `crates/`."
        ),
    )
}

fn nowhere(table: &Table, member: &Member) -> Finding {
    let rows: Vec<&str> = table.rows.iter().map(|row| row.name.as_str()).collect();
    let layers: Vec<&str> = table
        .layers
        .iter()
        .map(|layer| layer.name.as_str())
        .collect();
    let contexts = table
        .contexts_row()
        .map_or_else(|| "contexts".to_owned(), |row| row.name.clone());
    Finding::new(
        LINT,
        &member.manifest,
        1,
        &format!(
            "The crate `{}` sits in `{}`, which is the folder of no row, no layer of a context and no tool, so the map holds it to nothing.",
            member.name, member.folder
        ),
        &format!(
            "Move it to `crates/<row>/{}`, with a row among {}, or to `crates/{contexts}/<context>/<layer>/{}`, with a layer among {}.",
            member.word,
            quoted(&rows),
            member.word,
            quoted(&layers)
        ),
    )
}

/// Returns the findings on `members` of the root `Cargo.toml`: an entry that
/// is a pattern, an entry named twice, and a crate on disk that no entry
/// names. `entries` are the entries with their lines, `disk` the folders of
/// the crates on disk.
#[must_use]
pub fn members(entries: &[(String, u32)], disk: &[String]) -> Vec<Finding> {
    let mut findings = Vec::new();
    let named: Vec<(String, u32)> = entries
        .iter()
        .map(|(entry, line)| (folder(entry), *line))
        .collect();
    for (index, (entry, line)) in named.iter().enumerate() {
        if entry.contains(['*', '?', '[']) {
            findings.push(Finding::new(
                LINT,
                "Cargo.toml",
                *line,
                &format!("`members` names crates by the pattern `{entry}`, so a crate put in its folder joins the workspace with no line of the change naming it."),
                "Name each crate's folder in `members`, one entry each.",
            ));
        } else if named
            .iter()
            .take(index)
            .any(|(earlier, _)| earlier == entry)
        {
            findings.push(Finding::new(
                LINT,
                "Cargo.toml",
                *line,
                &format!("`members` names `{entry}` a second time, and cargo keeps one of the two without a word."),
                "Remove this entry, so that each crate is named once.",
            ));
        }
    }
    let left_out = disk
        .iter()
        .filter(|found| !named.iter().any(|(entry, _)| names(entry, found)));
    for crate_folder in left_out {
        findings.push(Finding::new(
            LINT,
            &format!("{crate_folder}/Cargo.toml"),
            1,
            &format!("The crate in `{crate_folder}` is not named in `members` of the root `Cargo.toml`, so no stage of `verify` builds, lints or tests it."),
            &format!("Add `\"{crate_folder}\"` to `members` in the root `Cargo.toml`, or remove the folder."),
        ));
    }
    findings
}

/// Whether an entry of `members` names the crate in `crate_folder`: the same
/// folder, or a pattern `<folder>/*` that holds it, which is already its own
/// finding.
fn names(entry: &str, crate_folder: &str) -> bool {
    match entry.strip_suffix("/*") {
        Some(parent) => crate_folder
            .strip_prefix(parent)
            .and_then(|rest| rest.strip_prefix('/'))
            .is_some_and(|leaf| !leaf.contains('/')),
        None => entry == crate_folder,
    }
}

/// An entry of `members` as a folder from the root.
fn folder(entry: &str) -> String {
    entry
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{Place, folder, locate, members};
    use crate::map::read::read;
    use crate::map::workspace::Member;

    /// A member named `name` in `folder`, with no dependency.
    fn member(name: &str, folder: &str) -> Member {
        Member {
            name: name.to_owned(),
            word: crate::map::workspace::word(name).to_owned(),
            folder: folder.to_owned(),
            manifest: format!("{folder}/Cargo.toml"),
            dependencies: Vec::new(),
            examples_and_benches: Vec::new(),
        }
    }

    /// A folder of the map's form gives a crate its place, and any other folder gives it none.
    ///
    /// Scenario: by the tree's own map, a crate named for its folder is placed in turn in a row's folder, in the row that is one crate, in a layer of each context, in a listed tool's folder; and then in the row's own folder where the row holds crates, under the row that is one crate, in a context with no layer, in a layer of no context, in a context's folder of no layer, one folder too deep in a row, in the contexts' row itself, in an unlisted tool's folder, under a tool, and outside both `crates/` and `tools/`.
    ///
    /// Expected behavior:
    /// - the first five each get the place their folder states, and no finding;
    /// - each of the others gets no place, and one `MAP-002` finding on the first line of its manifest.
    #[test]
    fn a_folder_of_the_map_s_form_gives_a_place_and_any_other_gives_none() {
        let table =
            read(include_str!("../../../../crates/map.toml")).expect("the tree's map reads");
        let layer = |context: &str, layer: &str| Place::Layer {
            context: context.to_owned(),
            layer: layer.to_owned(),
        };
        let placed = [
            (
                "importa-cli",
                "crates/faces/cli",
                Place::Row("faces".to_owned()),
            ),
            (
                "importa-formats",
                "crates/formats",
                Place::Row("formats".to_owned()),
            ),
            (
                "importa-graph",
                "crates/contexts/engine/domain/graph",
                layer("engine", "domain"),
            ),
            (
                "importa-transcripts",
                "crates/contexts/session/infrastructure/transcripts",
                layer("session", "infrastructure"),
            ),
            ("replay", "tools/replay", Place::Tool("replay".to_owned())),
        ];
        for (name, folder, place) in placed {
            assert_eq!(
                locate(&table, &member(name, folder)),
                (Some(place), None),
                "{folder}"
            );
        }

        let nowhere = [
            ("importa-utils", "crates/utils"),
            ("importa-output", "crates/formats/output"),
            ("importa-store", "crates/contexts/engine/store"),
            ("importa-ledger", "crates/contexts/billing/domain/ledger"),
            ("importa-http", "crates/contexts/engine/api/http"),
            ("importa-deep", "crates/hosts/programs/deep"),
            ("importa-deeper", "crates/hosts/a/b/deeper"),
            ("importa-contexts", "crates/contexts"),
            ("importa-engine", "crates/contexts/engine"),
            ("helper", "tools/helper"),
            ("inner", "tools/replay/inner"),
            ("importa-stray", "stray"),
        ];
        for (name, folder) in nowhere {
            let (place, finding) = locate(&table, &member(name, folder));
            assert_eq!(place, None, "{folder}");
            assert_eq!(
                finding.map(|finding| (finding.lint, finding.path, finding.line)),
                Some(("MAP-002".to_owned(), format!("{folder}/Cargo.toml"), 1)),
                "{folder}"
            );
        }
    }

    /// A crate keeps its place when its name is not its folder's, and the finding says the name it is due.
    ///
    /// Scenario: by the tree's own map, `importa-path` sits in `crates/utils/paths`, the program's crate in `crates/hosts/importa` is named `importa-importa`, and a tool in `tools/replay` is named `importa-replay`; then each is given the name its folder states.
    ///
    /// Expected behavior:
    /// - each misnamed crate keeps its place and earns one `MAP-002` finding, whose fix names `importa-paths`, `importa` alone for the program, and `replay` for the tool;
    /// - under the due name, none earns a finding.
    #[test]
    fn a_crate_is_named_for_its_folder_the_program_and_a_tool_by_the_folder_s_name_alone() {
        let table =
            read(include_str!("../../../../crates/map.toml")).expect("the tree's map reads");
        let cases = [
            ("importa-path", "crates/utils/paths", "importa-paths"),
            ("importa-importa", "crates/hosts/importa", "importa"),
            ("importa-replay", "tools/replay", "replay"),
        ];
        for (wrong, folder, due) in cases {
            let (place, finding) = locate(&table, &member(wrong, folder));
            assert!(place.is_some(), "{folder}");
            let finding = finding.expect("a misnamed crate is a finding");
            assert_eq!(finding.lint, "MAP-002");
            assert!(
                finding
                    .fix
                    .starts_with(&format!("Set `name` to `{due}` in this manifest,")),
                "{}",
                finding.fix
            );

            assert_eq!(locate(&table, &member(due, folder)).1, None, "{folder}");
        }
    }

    /// A place is shown as a reader names it.
    ///
    /// Scenario: a layer of a context, a row and a tool are each shown.
    ///
    /// Expected behavior:
    /// - the layer names itself and then its context, the row and the tool their own name, each in backticks.
    #[test]
    fn a_place_is_shown_as_a_reader_names_it() {
        let layer = Place::Layer {
            context: "engine".to_owned(),
            layer: "domain".to_owned(),
        };

        assert_eq!(layer.shown(), "layer `domain` of context `engine`");
        assert_eq!(Place::Row("faces".to_owned()).shown(), "row `faces`");
        assert_eq!(Place::Tool("xtask".to_owned()).shown(), "tool `xtask`");
    }

    /// An entry of `members` is read as a folder from the root.
    ///
    /// Scenario: an entry is written with a leading `./` and a trailing `/`.
    ///
    /// Expected behavior:
    /// - the folder is the entry without either.
    #[test]
    fn an_entry_of_members_is_a_folder_from_the_root() {
        assert_eq!(folder("./crates/formats/"), "crates/formats");
    }

    /// A pattern, a repeat and a crate left out are each one finding.
    ///
    /// Scenario: `members` names `crates/formats` on line 3, the pattern `crates/utils/*` on line 4 and `./crates/formats` again on line 5, while the disk holds a crate in `crates/faces/cli`, one in `crates/formats` and one in `crates/utils/paths`.
    ///
    /// Expected behavior:
    /// - the pattern is a finding on line 4 of the root manifest, and the repeat on line 5;
    /// - `crates/faces/cli`, which no entry names, is a finding on its own manifest;
    /// - `crates/utils/paths`, which the pattern holds, adds none.
    #[test]
    fn a_pattern_a_repeat_and_a_crate_left_out_are_each_one_finding() {
        let entries = [
            ("crates/formats".to_owned(), 3),
            ("crates/utils/*".to_owned(), 4),
            ("./crates/formats".to_owned(), 5),
        ];
        let disk = [
            "crates/faces/cli".to_owned(),
            "crates/formats".to_owned(),
            "crates/utils/paths".to_owned(),
        ];

        let found: Vec<(String, u32)> = members(&entries, &disk)
            .into_iter()
            .map(|finding| (finding.path, finding.line))
            .collect();

        assert_eq!(
            found,
            [
                ("Cargo.toml".to_owned(), 4),
                ("Cargo.toml".to_owned(), 5),
                ("crates/faces/cli/Cargo.toml".to_owned(), 1),
            ]
        );
    }
}
