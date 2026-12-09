// SPDX-License-Identifier: MIT OR Apache-2.0
//! A project's file read as TOML, into values of the crate's own, and one tool's table into the values of `ports`.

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

/// Returns `value` as a value of a tool's table.
fn tool_value(value: &DeValue<'_>) -> ports::Value {
    match value {
        DeValue::String(text) => ports::Value::Text(text.to_string()),
        DeValue::Boolean(boolean) => ports::Value::Boolean(*boolean),
        DeValue::Integer(number) => ports::Value::Written(number.to_string()),
        DeValue::Float(number) => ports::Value::Written(number.to_string()),
        DeValue::Datetime(when) => ports::Value::Written(when.to_string()),
        DeValue::Array(items) => ports::Value::List(
            items
                .iter()
                .map(|item| tool_value(item.get_ref()))
                .collect(),
        ),
        DeValue::Table(inner) => ports::Value::Table(
            inner
                .iter()
                .map(|(key, value)| (key.get_ref().to_string(), tool_value(value.get_ref())))
                .collect(),
        ),
    }
}

/// Returns the table that `file`, the bytes of a `pyproject.toml`, holds at
/// `[tool.<name>]`, or none where it holds none.
///
/// # Errors
///
/// Why the file is invalid, as [`read`] says.
pub(crate) fn tool(file: &[u8], name: &str) -> Result<Option<ports::Tool>, String> {
    let text = utf8(file)?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    let tool = under(parsed.get_ref(), "tool")
        .and_then(|tools| under(&tools, name))
        .map(|table| {
            table
                .iter()
                .map(|(key, value)| (key.get_ref().to_string(), tool_value(value.get_ref())))
                .collect()
        });
    Ok(tool)
}

/// Returns the keys of the table that `file`, the bytes of a TOML file,
/// holds at the keys `at`, each table under the one before, the file's top
/// where `at` is empty: each key's name, in the order in which the file
/// writes them, by where each is first written; or none where it holds no
/// table there.
///
/// # Errors
///
/// Why the file is invalid, as [`read`] says.
pub(crate) fn keys(file: &[u8], at: &[&str]) -> Result<Option<Vec<String>>, String> {
    let text = utf8(file)?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    let mut table = parsed.get_ref().clone();
    for key in at {
        let Some(inner) = under(&table, key) else {
            return Ok(None);
        };
        table = inner;
    }
    let mut written: Vec<(usize, String)> = table
        .iter()
        .map(|(key, _)| (key.span().start, key.get_ref().to_string()))
        .collect();
    written.sort_unstable();
    Ok(Some(written.into_iter().map(|(_, key)| key).collect()))
}

/// Returns the table at `key` of `table`, none where it holds none or a
/// value that is no table.
fn under<'i>(table: &DeTable<'i>, key: &str) -> Option<DeTable<'i>> {
    table
        .iter()
        .find(|(held, _)| held.get_ref().as_ref() == key)
        .and_then(|(_, value)| value.get_ref().as_table().cloned())
}

/// Returns `file` as text.
///
/// # Errors
///
/// Where its bytes are not UTF-8, from which byte.
fn utf8(file: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(file).map_err(|refused| {
        format!(
            "the file is not UTF-8 from its byte at offset {}",
            refused.valid_up_to()
        )
    })
}

/// Returns the table of `file`, the bytes of a `pyproject.toml`.
///
/// # Errors
///
/// Why the file is invalid, as a text: its bytes are not UTF-8, or
/// they are no TOML, in the words of the reader of TOML.
pub(crate) fn read(file: &[u8]) -> Result<BTreeMap<String, Value>, String> {
    let text = utf8(file)?;
    let parsed = DeTable::parse(text)
        .map_err(|refused| format!("the file is no TOML: {}", refused.message().trim_end()))?;
    Ok(table(parsed.get_ref()))
}
