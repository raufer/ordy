// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads each section of the map into the types of [`crate::map::table`],
//! and gathers a `[map]` finding for each key that is unknown, missing, or of
//! the wrong kind.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::table::{
    BoundedContext, Crate, DependedOn, Holds, Layer, Listed, Row, Table, ToolMember, Within, fault,
};
use crate::stages::quoted;

/// What `depends_on` of a crate's section may say.
const ALONE: &str = "nothing of the workspace";

/// What `depended_on` of a tool's section may say.
const IN_TESTS_ALONE: &str = "in tests alone";

/// Reads the map's sections and gathers each fault it meets.
pub(super) struct Reader<'t> {
    pub(super) text: &'t str,
    pub(super) faults: Vec<Finding>,
}

type Entry<'i> = (
    &'i Spanned<std::borrow::Cow<'i, str>>,
    &'i Spanned<DeValue<'i>>,
);

impl Reader<'_> {
    fn refuse(&mut self, at: usize, message: &str, fix: &str) {
        self.faults.push(fault(self.text, at, message, fix));
    }

    pub(super) fn table(&mut self, document: &DeTable<'_>) -> (Table, Listed) {
        let mut table = Table::default();
        for (key, value) in document {
            match key.get_ref().as_ref() {
                "rows" | "contexts" | "layers" => {}
                "row" => table.rows = self.sections(value, Self::row),
                "context" => {
                    table.contexts = self.sections(value, Self::context);
                }
                "layer" => table.layers = self.sections(value, Self::layer),
                "crate" => table.crates = self.sections(value, Self::own),
                "tool" => table.tools = self.sections(value, Self::tool),
                other => self.refuse(
                    key.span().start,
                    &format!("The map has no entry `{other}`."),
                    "Remove it, or spell it as one of `rows`, `contexts`, `layers`, `row`, `context`, `layer`, `crate` and `tool`.",
                ),
            }
        }
        let listed = Listed {
            rows: self.names(document, "rows"),
            contexts: self.names(document, "contexts"),
            layers: self.names(document, "layers"),
        };
        table.rows = ordered(table.rows, &listed.rows, |row| &row.name);
        table.layers = ordered(table.layers, &listed.layers, |layer| &layer.name);
        table.contexts = ordered(table.contexts, &listed.contexts, |context| &context.name);
        (table, listed)
    }

    /// The names a top-level list holds, in order.
    fn names(&mut self, document: &DeTable<'_>, list: &str) -> Vec<String> {
        if let Some(value) = document.get(list) {
            return self.strings(value).unwrap_or_default();
        }
        self.refuse(
            0,
            &format!("The map has no list `{list}`."),
            &format!("Add `{list} = [...]` at the top of the map, in order from the top down."),
        );
        Vec::new()
    }

    /// Reads each entry of a section such as `[row.<name>]`.
    fn sections<T>(
        &mut self,
        value: &Spanned<DeValue<'_>>,
        mut each: impl FnMut(&mut Self, Entry<'_>) -> Option<T>,
    ) -> Vec<T> {
        let DeValue::Table(entries) = value.get_ref() else {
            self.refuse(
                value.span().start,
                "This entry is not a table of named sections.",
                "Write it as `[<section>.<name>]` tables.",
            );
            return Vec::new();
        };
        entries
            .iter()
            .filter_map(|entry| each(self, entry))
            .collect()
    }

    /// The keys of a section, refusing any key outside `known`.
    fn keys<'i>(&mut self, entry: Entry<'i>, known: &[&str]) -> Option<&'i DeTable<'i>> {
        let (name, value) = entry;
        let DeValue::Table(keys) = value.get_ref() else {
            self.refuse(
                name.span().start,
                &format!("`{}` is not a table.", name.get_ref()),
                "Write it as a table of keys.",
            );
            return None;
        };
        for key in keys.keys() {
            if !known.contains(&key.get_ref().as_ref()) {
                self.refuse(
                    key.span().start,
                    &format!("`{}` has no key `{}`.", name.get_ref(), key.get_ref()),
                    &format!("Remove it, or spell it as one of {}.", quoted(known)),
                );
            }
        }
        Some(keys)
    }

    fn row(&mut self, entry: Entry<'_>) -> Option<Row> {
        let keys = self.keys(entry, &["says", "holds", "may_depend_on", "of_a_context"])?;
        let says = self.says(entry, keys);
        let holds = match self.text_of(entry, keys, "holds")?.as_str() {
            "crates" => Holds::Crates,
            "itself" => Holds::Itself,
            "contexts" => Holds::Contexts,
            _ => {
                let at = keys.get("holds").map_or(0, |value| value.span().start);
                self.refuse(
                    at,
                    "`holds` is not one of `crates`, `itself` and `contexts`.",
                    "Set `holds` to `crates`, `itself` or `contexts`.",
                );
                return None;
            }
        };
        Some(Row {
            name: entry.0.get_ref().to_string(),
            says,
            holds,
            may_depend_on: self.list_of(entry, keys, "may_depend_on")?,
            of_a_context: self.optional_list(keys, "of_a_context"),
        })
    }

    fn context(&mut self, entry: Entry<'_>) -> Option<BoundedContext> {
        let keys = self.keys(entry, &["says", "may_depend_on"])?;
        let says = self.says(entry, keys);
        let mut may_depend_on = Vec::new();
        for name in self.list_of(entry, keys, "may_depend_on")? {
            if let Some((context, layer)) = name.split_once('.') {
                may_depend_on.push((context.to_owned(), layer.to_owned()));
            } else {
                let at = keys
                    .get("may_depend_on")
                    .map_or(0, |value| value.span().start);
                self.refuse(
                    at,
                    &format!("`{name}` names no layer of a context."),
                    "Name another context's layer as `<context>.<layer>`.",
                );
            }
        }
        Some(BoundedContext {
            name: entry.0.get_ref().to_string(),
            says,
            may_depend_on,
        })
    }

    fn layer(&mut self, entry: Entry<'_>) -> Option<Layer> {
        let keys = self.keys(
            entry,
            &[
                "says",
                "may_depend_on",
                "depended_on_only_by",
                "test_suffixes",
            ],
        )?;
        let says = self.says(entry, keys);
        Some(Layer {
            name: entry.0.get_ref().to_string(),
            says,
            may_depend_on: self.list_of(entry, keys, "may_depend_on")?,
            depended_on_only_by: self.optional_list(keys, "depended_on_only_by"),
            test_suffixes: self.optional_list(keys, "test_suffixes"),
        })
    }

    /// A crate's own section: it says what the crate holds, as a row's
    /// section does of its row, and may hold nothing else. Whether it owes
    /// its `says` is judged with the map read whole, where a row that is one
    /// crate is known.
    fn own(&mut self, entry: Entry<'_>) -> Option<Crate> {
        if let Some(place) = unquoted(entry) {
            self.refuse(
                entry.0.span().start,
                &format!(
                    "`[crate.{place}]` is written with no quotes, so TOML reads each dot of it as a table inside the one before, and a crate's place is one key."
                ),
                &format!("Write the place in quotes: `[crate.\"{place}\"]`."),
            );
            return None;
        }
        let keys = self.keys(entry, &OWN)?;
        let says = self.said(entry, keys);
        let alone = self.stated(keys, "depends_on", ALONE)?;
        let at = keys.get("tests_of").map_or(0, |value| value.span().start);
        let mut tests_of = Vec::new();
        for place in self.optional_list(keys, "tests_of") {
            let parts: Vec<&str> = place.split('.').collect();
            match parts.as_slice() {
                [head] | [head, _] | [head, _, _] if parts.iter().all(|part| !part.is_empty()) => {
                    tests_of.push(Within {
                        head: (*head).to_owned(),
                        layer: parts.get(1).map(|layer| (*layer).to_owned()),
                        word: parts.get(2).map(|word| (*word).to_owned()),
                    });
                }
                _ => self.refuse(
                    at,
                    &format!("`{place}` names no row, context, layer or crate."),
                    "Name a row, a context, a context's layer as `<context>.<layer>`, or one crate as `<context>.<layer>.<crate>`.",
                ),
            }
        }
        Some(Crate {
            at: entry.0.get_ref().to_string(),
            says,
            alone,
            may_also_depend_on: self.optional_list(keys, "may_also_depend_on"),
            depended_on_only_by: self.optional_list(keys, "depended_on_only_by"),
            tests_of,
        })
    }

    fn tool(&mut self, entry: Entry<'_>) -> Option<ToolMember> {
        let keys = self.keys(entry, &["says", "may_depend_on", "depended_on"])?;
        let says = self.says(entry, keys);
        let depended_on = if self.stated(keys, "depended_on", IN_TESTS_ALONE)? {
            DependedOn::InTestsAlone
        } else {
            DependedOn::Never
        };
        Some(ToolMember {
            name: entry.0.get_ref().to_string(),
            says,
            may_depend_on: self.list_of(entry, keys, "may_depend_on")?,
            depended_on,
        })
    }

    /// Whether a section states `key` with its one value, `only`; `None`,
    /// with a fault, when it states it with any other.
    fn stated(&mut self, keys: &DeTable<'_>, key: &str, only: &str) -> Option<bool> {
        let Some(value) = keys.get(key) else {
            return Some(false);
        };
        if text(value).as_deref() == Some(only) {
            return Some(true);
        }
        self.refuse(
            value.span().start,
            &format!("`{key}` is not `{only}`."),
            &format!("Set `{key}` to `{only}`, or remove it."),
        );
        None
    }

    /// Requires `says`, what this entry holds in one sentence, the line a
    /// hub's map takes for a row, a context and a layer, and returns it;
    /// empty when it is missing, which is a fault.
    fn says(&mut self, entry: Entry<'_>, keys: &DeTable<'_>) -> String {
        self.said(entry, keys).unwrap_or_else(|| {
            self.missing(entry, "says", "\"...\"");
            String::new()
        })
    }

    /// Returns `says` where the section states it. One that is no string,
    /// or that holds no word, no letter and no digit, is a fault at its line.
    fn said(&mut self, entry: Entry<'_>, keys: &DeTable<'_>) -> Option<String> {
        let value = keys.get("says")?;
        let Some(said) = text(value) else {
            self.refuse(
                value.span().start,
                "`says` is not a string.",
                "Write `says` as a quoted string.",
            );
            return Some(String::new());
        };
        if !said.chars().any(char::is_alphanumeric) {
            let name = entry.0.get_ref();
            self.refuse(
                value.span().start,
                &format!("`says` of `{name}` holds no word."),
                &format!("Write in `says` one sentence of what `{name}` holds."),
            );
        }
        Some(said)
    }

    fn text_of(&mut self, entry: Entry<'_>, keys: &DeTable<'_>, key: &str) -> Option<String> {
        let Some(value) = keys.get(key) else {
            self.missing(entry, key, "\"...\"");
            return None;
        };
        let text = text(value);
        if text.is_none() {
            self.refuse(
                value.span().start,
                &format!("`{key}` is not a string."),
                &format!("Write `{key}` as a quoted string."),
            );
        }
        text
    }

    fn list_of(&mut self, entry: Entry<'_>, keys: &DeTable<'_>, key: &str) -> Option<Vec<String>> {
        let Some(value) = keys.get(key) else {
            self.missing(entry, key, "[...]");
            return None;
        };
        self.strings(value)
    }

    fn optional_list(&mut self, keys: &DeTable<'_>, key: &str) -> Vec<String> {
        keys.get(key)
            .and_then(|value| self.strings(value))
            .unwrap_or_default()
    }

    fn missing(&mut self, entry: Entry<'_>, key: &str, shape: &str) {
        self.refuse(
            entry.0.span().start,
            &format!("`{}` has no `{key}`.", entry.0.get_ref()),
            &format!("Add `{key} = {shape}` to `{}`.", entry.0.get_ref()),
        );
    }

    fn strings(&mut self, value: &Spanned<DeValue<'_>>) -> Option<Vec<String>> {
        let found: Option<Vec<String>> = value.get_ref().as_array().and_then(|items| {
            items
                .into_iter()
                .map(|item| item.get_ref().as_str().map(str::to_owned))
                .collect()
        });
        if found.is_none() {
            self.refuse(
                value.span().start,
                "This value is not a list of strings.",
                "Write it as a list of quoted names, such as `[\"utils\"]`.",
            );
        }
        found
    }
}

/// The keys that a crate's own section may hold.
const OWN: [&str; 5] = [
    "says",
    "depends_on",
    "may_also_depend_on",
    "depended_on_only_by",
    "tests_of",
];

/// The place that the header of a crate's section spells when it is written
/// with no quotes, `[crate.mechanisms.fold]`: TOML reads each dot as a table
/// inside the one before, so the section holds a table under a key that is
/// none of its own. `None` for a section whose name is one key.
fn unquoted(entry: Entry<'_>) -> Option<String> {
    let (name, value) = entry;
    let mut parts = vec![name.get_ref().to_string()];
    let mut at = value.get_ref();
    while let DeValue::Table(keys) = at {
        let below = keys.iter().find(|(key, held)| {
            matches!(held.get_ref(), DeValue::Table(_)) && !OWN.contains(&key.get_ref().as_ref())
        });
        let Some((key, held)) = below else {
            break;
        };
        parts.push(key.get_ref().to_string());
        at = held.get_ref();
    }
    (parts.len() > 1).then(|| parts.join("."))
}

/// The value as a string, when it is one.
fn text(value: &Spanned<DeValue<'_>>) -> Option<String> {
    value.get_ref().as_str().map(str::to_owned)
}

/// The entries in the order that the top-level list names them; an entry the
/// list does not name, or a name with no entry, is left to the faults of the
/// map read whole.
fn ordered<T>(entries: Vec<T>, order: &[String], name: impl Fn(&T) -> &String) -> Vec<T> {
    let mut entries: Vec<Option<T>> = entries.into_iter().map(Some).collect();
    let mut sorted = Vec::new();
    for wanted in order {
        if let Some(found) = entries
            .iter_mut()
            .find(|entry| entry.as_ref().is_some_and(|entry| name(entry) == wanted))
        {
            sorted.extend(found.take());
        }
    }
    sorted.extend(entries.into_iter().flatten());
    sorted
}
