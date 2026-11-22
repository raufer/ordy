// SPDX-License-Identifier: MIT OR Apache-2.0
//! Holds the map read whole together: every listed row, context and layer has
//! its section and no section is unlisted, every name a section uses is
//! known, every crate that a list names has a section of its own, which says
//! what the crate holds, and dependencies run downward. A map that fails one
//! of these is not judged by.
//!
//! A row that is one crate is said by its row's section: a list that names
//! it by its row asks no section of it, and a section of it states no
//! `says`. Every other crate's section states one.

use crate::finding::Finding;
use crate::map::table::{Crate, DependedOn, Holds, Lines, Listed, Table, Within, fault};
use crate::stages::quoted;

/// Returns each fault of a map that reads, at its section's line.
#[must_use]
pub fn faults(table: &Table, listed: &Listed, text: &str, lines: &Lines) -> Vec<Finding> {
    let mut whole = Whole {
        text,
        lines,
        faults: Vec::new(),
    };
    whole.listed(table, listed);
    whole.rows(table);
    whole.contexts(table);
    whole.layers(table);
    whole.crates(table);
    whole.tools(table);
    whole.faults
}

struct Whole<'a> {
    text: &'a str,
    lines: &'a Lines,
    faults: Vec<Finding>,
}

impl Whole<'_> {
    /// A fault at the start of `section`, such as `row.faces` or `rows`.
    fn refuse(&mut self, section: &str, message: &str, fix: &str) {
        let at = self
            .lines
            .iter()
            .find(|(named, _)| named == section)
            .map_or(0, |(_, at)| *at);
        self.faults.push(fault(self.text, at, message, fix));
    }

    /// Each list names its sections, once each, and each section is listed.
    fn listed(&mut self, table: &Table, names_listed: &Listed) {
        let lists = [
            (
                "rows",
                "row",
                &names_listed.rows,
                names(&table.rows, |row| &row.name),
            ),
            (
                "contexts",
                "context",
                &names_listed.contexts,
                names(&table.contexts, |context| &context.name),
            ),
            (
                "layers",
                "layer",
                &names_listed.layers,
                names(&table.layers, |layer| &layer.name),
            ),
        ];
        for (list, section, listed, sections) in lists {
            for (index, name) in listed.iter().enumerate() {
                if listed.iter().take(index).any(|earlier| earlier == name) {
                    self.refuse(
                        list,
                        &format!("`{list}` names `{name}` twice."),
                        "Name it once.",
                    );
                }
                if !sections.contains(name) {
                    self.refuse(
                        list,
                        &format!(
                            "`{list}` names `{name}`, and the map has no `[{section}.{name}]`."
                        ),
                        &format!("Add `[{section}.{name}]`, or remove `{name}` from `{list}`."),
                    );
                }
            }
            for name in sections.iter().filter(|name| !listed.contains(name)) {
                self.refuse(
                    &format!("{section}.{name}"),
                    &format!("`[{section}.{name}]` is not named in `{list}`."),
                    &format!(
                        "Add `{name}` to `{list}` at its place from the top, or remove the section."
                    ),
                );
            }
        }
    }

    /// A row depends on rows at or below it, names only layers of a context
    /// that it may reach, and one row at most holds the contexts.
    fn rows(&mut self, table: &Table) {
        let contexts = table.contexts_row().map(|row| row.name.clone());
        for (depth, row) in table.rows.iter().enumerate() {
            let section = format!("row.{}", row.name);
            for name in &row.may_depend_on {
                match table.row(name) {
                    None => self.refuse(
                        &section,
                        &format!("`{}` names `{name}`, which is no row.", row.name),
                        &format!(
                            "Name only rows of `rows`: {}.",
                            quoted(&names(&table.rows, |row| &row.name))
                        ),
                    ),
                    Some((below, _)) if below < depth => self.refuse(
                        &section,
                        &format!(
                            "`{}` may depend on `{name}`, a row above it, and dependencies run downward.",
                            row.name
                        ),
                        &format!("Remove `{name}` from `may_depend_on` of `{}`.", row.name),
                    ),
                    Some(_) => {}
                }
            }
            for name in &row.of_a_context {
                if table.layer(name).is_none() {
                    self.refuse(
                        &section,
                        &format!(
                            "`of_a_context` of `{}` names `{name}`, which is no layer.",
                            row.name
                        ),
                        "Name only layers of `layers`.",
                    );
                }
            }
            let reaches = contexts
                .as_ref()
                .is_some_and(|contexts| row.may_depend_on.contains(contexts));
            if !row.of_a_context.is_empty() && !reaches {
                self.refuse(
                    &section,
                    &format!(
                        "`{}` states `of_a_context`, and may depend on no context.",
                        row.name
                    ),
                    "Add the row that holds the contexts to `may_depend_on`, or remove `of_a_context`.",
                );
            }
        }
        let holding = table
            .rows
            .iter()
            .filter(|row| row.holds == Holds::Contexts)
            .count();
        if holding > 1 || (holding == 0 && !table.contexts.is_empty()) {
            self.refuse(
                "rows",
                &format!("{holding} rows hold the contexts, and the contexts need one."),
                "Set `holds = \"contexts\"` on exactly one row.",
            );
        }
    }

    /// A context depends only on the layers of other contexts.
    fn contexts(&mut self, table: &Table) {
        for context in &table.contexts {
            for (other, layer) in &context.may_depend_on {
                let known = other != &context.name
                    && table.contexts.iter().any(|known| &known.name == other)
                    && table.layer(layer).is_some();
                if !known {
                    self.refuse(
                        &format!("context.{}", context.name),
                        &format!(
                            "`{}` may depend on `{other}.{layer}`, which is no layer of another context.",
                            context.name
                        ),
                        "Name another context's layer as `<context>.<layer>`, with names from `contexts` and `layers`.",
                    );
                }
            }
        }
    }

    /// A layer depends on layers below it and on rows that the contexts may
    /// depend on.
    fn layers(&mut self, table: &Table) {
        let rows = table
            .contexts_row()
            .map_or_else(Vec::new, |row| row.may_depend_on.clone());
        for (depth, layer) in table.layers.iter().enumerate() {
            let section = format!("layer.{}", layer.name);
            for name in &layer.may_depend_on {
                let fits = match table.layer(name) {
                    Some((below, _)) => below > depth,
                    None => rows.contains(name),
                };
                if !fits {
                    self.refuse(
                        &section,
                        &format!(
                            "`{}` may depend on `{name}`, which is neither a layer below it nor a row that the contexts may depend on.",
                            layer.name
                        ),
                        &format!(
                            "Name only layers below `{}`, and rows among {}.",
                            layer.name,
                            quoted(&rows)
                        ),
                    );
                }
            }
            for name in layer
                .depended_on_only_by
                .iter()
                .filter(|name| table.row(name).is_none())
            {
                self.refuse(
                    &section,
                    &format!(
                        "`depended_on_only_by` of `{}` names `{name}`, which is no row.",
                        layer.name
                    ),
                    "Name only rows of `rows`.",
                );
            }
        }
    }

    /// Refuses each of `places` that spells no crate's place: a layer of a
    /// context and a crate, a row that holds crates and a crate, or a row that
    /// is one crate.
    fn places(&mut self, table: &Table, section: &str, key: Option<&str>, places: &[String]) {
        for at in places {
            if !is_place(table, at) {
                let message = key.map_or_else(
                    || format!("`[{section}]` is at no crate's place."),
                    |key| format!("`{key}` names `{at}`, which is no crate's place."),
                );
                self.refuse(
                    section,
                    &message,
                    "Spell a crate's place as `<context>.<layer>.<crate>`, as `<row>.<crate>`, or as `<row>` for a row that is one crate.",
                );
            }
        }
    }

    /// Refuses each crate of `places` that the map names and gives no
    /// section of its own, where what the crate holds is said. A place that
    /// is no crate's is refused as that, and a row that is one crate is said
    /// by its row.
    fn said(&mut self, table: &Table, section: &str, key: &str, places: &[String]) {
        for at in places {
            let one_row = !at.contains('.');
            if is_place(table, at) && !one_row && table.own(at).is_none() {
                self.refuse(
                    section,
                    &format!(
                        "`{key}` names `{at}`, and the map has no `[crate.\"{at}\"]`, so nothing says what that crate holds."
                    ),
                    &format!(
                        "Spell `{at}` as its own section spells it; or, where the crate has no section, add `[crate.\"{at}\"]` with `says = \"...\"`, one sentence of what the crate holds; or remove `{at}` from `{key}`."
                    ),
                );
            }
        }
    }

    /// Holds a crate's section to its `says`: every crate's section states
    /// one, save that of a row that is one crate, which its row says, and
    /// which states none. A section at no crate's place is refused as that.
    fn stated(&mut self, table: &Table, own: &Crate) {
        if !is_place(table, &own.at) {
            return;
        }
        let at = &own.at;
        let one_row = !at.contains('.');
        match (&own.says, one_row) {
            (Some(_), true) => self.refuse(
                &format!("crate.{at}.says"),
                &format!(
                    "`[crate.\"{at}\"]` states `says`, and `{at}` is a row that is one crate, which its row says."
                ),
                &format!(
                    "Remove `says` from `[crate.\"{at}\"]`: `says` of `[row.{at}]` is the one home of what the crate holds."
                ),
            ),
            (None, false) => self.refuse(
                &format!("crate.{at}"),
                &format!("`{at}` has no `says`."),
                &format!("Add `says = \"...\"` to `{at}`."),
            ),
            (Some(_), false) | (None, true) => {}
        }
    }

    /// A tool's list names crates by their places, each with a section of
    /// its own, and a tool that a member may depend on in its tests by its
    /// place, `tools.<name>`.
    fn tools(&mut self, table: &Table) {
        for tool in &table.tools {
            let section = format!("tool.{}", tool.name);
            let (tools, crates): (Vec<String>, Vec<String>) = tool
                .may_depend_on
                .iter()
                .cloned()
                .partition(|at| at.starts_with(TOOLS));
            for at in tools.iter().filter(|at| !is_tool_in_tests(table, at)) {
                self.refuse(
                    &section,
                    &format!("`may_depend_on` names `{at}`, which is no tool that states `depended_on = \"in tests alone\"`."),
                    "Name a tool of the map that states `depended_on = \"in tests alone\"`, as `tools.<name>`, or remove the name.",
                );
            }
            self.places(table, &section, Some("may_depend_on"), &crates);
            self.said(table, &section, "may_depend_on", &crates);
        }
    }

    /// A crate's section, and each crate that it names, is spelled by its
    /// place, and each crate that it names has a section of its own; its
    /// exception names known rows, contexts and layers.
    fn crates(&mut self, table: &Table) {
        for own in &table.crates {
            let section = format!("crate.{}", own.at);
            self.places(table, &section, None, std::slice::from_ref(&own.at));
            self.stated(table, own);
            self.places(
                table,
                &section,
                Some("may_also_depend_on"),
                &own.may_also_depend_on,
            );
            self.said(
                table,
                &section,
                "may_also_depend_on",
                &own.may_also_depend_on,
            );
            self.places(
                table,
                &section,
                Some("depended_on_only_by"),
                &own.depended_on_only_by,
            );
            self.said(
                table,
                &section,
                "depended_on_only_by",
                &own.depended_on_only_by,
            );
            // An exception names one crate where its place has three parts.
            let named: Vec<String> = own
                .tests_of
                .iter()
                .filter(|within| within.word.is_some())
                .map(Within::spelled)
                .collect();
            self.said(table, &section, "tests_of", &named);
            for within in &own.tests_of {
                let context = table.contexts.iter().any(|known| known.name == within.head);
                let known = match &within.layer {
                    None => context || table.row(&within.head).is_some(),
                    Some(layer) => context && table.layer(layer).is_some(),
                };
                if !known {
                    self.refuse(
                        &section,
                        &format!(
                            "`tests_of` of `{}` names `{}`, which is no row, no context and no layer or crate of one.",
                            own.at,
                            within.spelled()
                        ),
                        "Name a row, a context, a context's layer as `<context>.<layer>`, or one crate as `<context>.<layer>.<crate>`.",
                    );
                }
            }
        }
    }
}

/// The head of a tool's place in a tool's list: `tools.<name>`.
const TOOLS: &str = "tools.";

/// Returns whether `at` is the place of a tool of `table` that states
/// `depended_on = "in tests alone"`, spelled `tools.<name>`.
fn is_tool_in_tests(table: &Table, at: &str) -> bool {
    at.strip_prefix(TOOLS)
        .and_then(|name| table.tool(name))
        .is_some_and(|tool| tool.depended_on == DependedOn::InTestsAlone)
}

/// Whether `at` spells a crate's place in `table`: a layer of a context and a
/// crate, a row that holds crates and a crate, or a row that is one crate.
pub(crate) fn is_place(table: &Table, at: &str) -> bool {
    let parts: Vec<&str> = at.split('.').collect();
    let holds = |row: &str, wanted: Holds| {
        table
            .row(row)
            .is_some_and(|(_, found)| found.holds == wanted)
    };
    parts.iter().all(|part| !part.is_empty())
        && match parts.as_slice() {
            [context, layer, _] => {
                table.contexts.iter().any(|known| known.name == *context)
                    && table.layer(layer).is_some()
            }
            [row, _] => holds(row, Holds::Crates),
            [row] => holds(row, Holds::Itself),
            _ => false,
        }
}

fn names<T>(entries: &[T], name: impl Fn(&T) -> &String) -> Vec<String> {
    entries.iter().map(|entry| name(entry).clone()).collect()
}
