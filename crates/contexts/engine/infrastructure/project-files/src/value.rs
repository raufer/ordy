// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's file read as TOML, into values of the crate's own.

use std::collections::BTreeMap;

use toml::de::{DeTable, DeValue};

/// A value of a project's file, as its tables give it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// A text.
    Text(String),
    /// A list.
    List(Vec<Value>),
    /// A table, by its keys.
    Table(BTreeMap<String, Value>),
    /// A value of another kind: a number, a boolean, a date.
    Other,
}

/// Returns `table` as a table of values.
fn table(table: &DeTable<'_>) -> BTreeMap<String, Value> {
    table
        .iter()
        .map(|(key, value)| (key.get_ref().to_string(), valued(value.get_ref())))
        .collect()
}

/// Returns `value` as a value of the crate's own.
fn valued(value: &DeValue<'_>) -> Value {
    match value {
        DeValue::String(text) => Value::Text(text.to_string()),
        DeValue::Array(items) => {
            Value::List(items.iter().map(|item| valued(item.get_ref())).collect())
        }
        DeValue::Table(inner) => Value::Table(table(inner)),
        DeValue::Integer(_) | DeValue::Float(_) | DeValue::Boolean(_) | DeValue::Datetime(_) => {
            Value::Other
        }
    }
}

/// Returns the table of `file`, the bytes of a `pyproject.toml`.
///
/// # Errors
///
/// Why the file cannot be read, as a text: its bytes are not UTF-8, or
/// they are no TOML, in the words of the reader of TOML.
pub(crate) fn read(file: &[u8]) -> Result<BTreeMap<String, Value>, String> {
    let text = std::str::from_utf8(file).map_err(|refused| {
        format!(
            "the file is not UTF-8 from its byte at offset {}",
            refused.valid_up_to()
        )
    })?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    Ok(table(parsed.get_ref()))
}
