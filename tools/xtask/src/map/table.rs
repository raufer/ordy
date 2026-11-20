// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `crates/map.toml` holds, once read: the rows, the contexts, the
//! layers, the crates with a section of their own and the tools; and the
//! shape of a fault in the map itself, a `[map]` finding at the faulty line.

use crate::finding::Finding;

/// The map's path, from the repository's root.
pub const PATH: &str = "crates/map.toml";

/// The id of a fault in the map itself.
pub const LINT: &str = "map";

/// Names what a row's folder holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// One folder for each crate, named for it.
    Crates,
    /// Nothing but the row's one crate, which has the row's name.
    Itself,
    /// One folder for each context, each holding the layers.
    Contexts,
}

/// Holds one row of the workspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The row's name, which is its folder under `crates/`.
    pub name: String,
    /// What the row holds, in one sentence: the line a hub's map takes for it.
    pub says: String,
    /// What its folder holds.
    pub holds: Holds,
    /// The rows its crates may depend on; none at all when it is empty
    /// (MAP-005).
    pub may_depend_on: Vec<String>,
    /// The only layers of a context that its crates reach; every layer when
    /// it is empty (MAP-003).
    pub of_a_context: Vec<String>,
}

/// Holds one context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    /// The context's name, which is its folder.
    pub name: String,
    /// What the context is, in one sentence: the line a hub's map takes for it.
    pub says: String,
    /// The layers of other contexts it may depend on, as `(context, layer)`.
    pub may_depend_on: Vec<(String, String)>,
}

/// Holds one layer, the same in every context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layer {
    /// The layer's name, which is its folder in a context.
    pub name: String,
    /// What the layer holds, in one sentence: the line a hub's map takes for it.
    pub says: String,
    /// The layers of its own context, and the rows, that it may depend on.
    pub may_depend_on: Vec<String>,
    /// The rows that alone may depend on it; empty when any place may
    /// (MAP-007).
    pub depended_on_only_by: Vec<String>,
    /// The endings of a test crate's name, such as `-suite` for a port's
    /// suite (MAP-001, MAP-012).
    pub test_suffixes: Vec<String>,
}

/// Names a row, a context, a context's layer or one crate of a layer: the
/// places whose tests an exception names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Within {
    /// A row's name or a context's.
    pub head: String,
    /// The layer of the context, when the place is narrower than a context.
    pub layer: Option<String>,
    /// The one crate of that layer, when the place is one crate.
    pub word: Option<String>,
}

impl Within {
    /// Returns the place as the map spells it, such as `engine.application.run`.
    #[must_use]
    pub fn spelled(&self) -> String {
        [Some(&self.head), self.layer.as_ref(), self.word.as_ref()]
            .into_iter()
            .flatten()
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join(".")
    }
}

/// Holds a crate that the map holds more strictly than its place, or that has
/// an exception.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Crate {
    /// The crate's word.
    pub name: String,
    /// Whether it depends on no crate of the workspace (MAP-004).
    pub alone: bool,
    /// The crates it may depend on beyond what its layer gives it.
    pub may_also_depend_on: Vec<String>,
    /// The crates that alone may depend on it; empty when its place decides
    /// (MAP-001, and MAP-003 for a face).
    pub depended_on_only_by: Vec<String>,
    /// The places whose tests alone may depend on it (MAP-007).
    pub tests_of: Vec<Within>,
}

/// Names who may depend on a tool.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DependedOn {
    /// Nothing depends on it.
    #[default]
    Never,
    /// A crate may depend on it in its tests, and nowhere else.
    InTestsAlone,
}

/// Holds a member outside the rows, in `tools/<name>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tool {
    /// The tool's name, which is its folder under `tools/`.
    pub name: String,
    /// The crates it may depend on.
    pub may_depend_on: Vec<String>,
    /// Who may depend on it.
    pub depended_on: DependedOn,
}

/// Holds the whole map, rows and layers from the top down.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Table {
    /// The rows, top to bottom.
    pub rows: Vec<Row>,
    /// The contexts.
    pub contexts: Vec<Context>,
    /// The layers, top to bottom.
    pub layers: Vec<Layer>,
    /// The crates held more strictly than their place, or with an exception.
    pub crates: Vec<Crate>,
    /// The members outside the rows.
    pub tools: Vec<Tool>,
}

impl Table {
    /// Returns the row named `name`, and its depth from the top.
    #[must_use]
    pub fn row(&self, name: &str) -> Option<(usize, &Row)> {
        self.rows
            .iter()
            .enumerate()
            .find(|(_, row)| row.name == name)
    }

    /// Returns the layer named `name`, and its depth from the top.
    #[must_use]
    pub fn layer(&self, name: &str) -> Option<(usize, &Layer)> {
        self.layers
            .iter()
            .enumerate()
            .find(|(_, layer)| layer.name == name)
    }

    /// Returns the row whose folder holds the contexts.
    #[must_use]
    pub fn contexts_row(&self) -> Option<&Row> {
        self.rows.iter().find(|row| row.holds == Holds::Contexts)
    }

    /// Returns the section of the crate whose word is `name`, if it has one.
    #[must_use]
    pub fn own(&self, name: &str) -> Option<&Crate> {
        self.crates.iter().find(|own| own.name == name)
    }

    /// Returns the tool named `name`, if the map lists it.
    #[must_use]
    pub fn tool(&self, name: &str) -> Option<&Tool> {
        self.tools.iter().find(|tool| tool.name == name)
    }
}

/// Returns a `[map]` finding at the line that holds byte `at` of `text`.
#[must_use]
pub fn fault(text: &str, at: usize, message: &str, fix: &str) -> Finding {
    Finding::new(LINT, PATH, line_of(text, at), message, fix)
}

/// Returns the line, counted from 1, that holds byte `at` of `text`.
#[must_use]
pub fn line_of(text: &str, at: usize) -> u32 {
    let count = text.get(..at).unwrap_or(text).split('\n').count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// The byte where each section of the map starts, for the faults of the map
/// read whole.
pub type Lines = Vec<(String, usize)>;

/// Holds the names of the three top-level lists, in order, repeats kept.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Listed {
    /// The names `rows` holds.
    pub rows: Vec<String>,
    /// The names `contexts` holds.
    pub contexts: Vec<String>,
    /// The names `layers` holds.
    pub layers: Vec<String>,
}

/// Returns the items joined as a list in prose: `a`, `a and b`, `a, b and c`;
/// "nothing" for none.
#[must_use]
pub fn joined(items: &[String]) -> String {
    match items.split_last() {
        None => "nothing".to_owned(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::{Within, joined, line_of};

    /// A place whose tests an exception names is spelled as the map spells it.
    ///
    /// Scenario: a row, a context's layer and one crate of a layer are each spelled.
    ///
    /// Expected behavior:
    /// - the row is its name alone;
    /// - the layer is `<context>.<layer>`, and the crate `<context>.<layer>.<crate>`.
    #[test]
    fn a_place_of_an_exception_is_spelled_with_dots() {
        let within = |head: &str, layer: Option<&str>, word: Option<&str>| Within {
            head: head.to_owned(),
            layer: layer.map(str::to_owned),
            word: word.map(str::to_owned),
        };

        assert_eq!(within("faces", None, None).spelled(), "faces");
        assert_eq!(
            within("engine", Some("application"), None).spelled(),
            "engine.application"
        );
        assert_eq!(
            within("engine", Some("application"), Some("run")).spelled(),
            "engine.application.run"
        );
    }

    /// Items are joined as a list in prose, and a byte is found on its line.
    ///
    /// Scenario: none, one, two and three items are joined; the bytes 0, 2 and 3 of a text of two lines are placed.
    ///
    /// Expected behavior:
    /// - the lists read "nothing", `a`, `a and b`, `a, b and c`;
    /// - bytes 0 and 2 are on line 1, and byte 3, after the line break, on line 2.
    #[test]
    fn items_are_joined_in_prose_and_a_byte_is_found_on_its_line() {
        let items = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };

        assert_eq!(joined(&items(&[])), "nothing");
        assert_eq!(joined(&items(&["a"])), "a");
        assert_eq!(joined(&items(&["a", "b"])), "a and b");
        assert_eq!(joined(&items(&["a", "b", "c"])), "a, b and c");
        assert_eq!(line_of("ab\ncd", 0), 1);
        assert_eq!(line_of("ab\ncd", 2), 1);
        assert_eq!(line_of("ab\ncd", 3), 2);
    }
}
