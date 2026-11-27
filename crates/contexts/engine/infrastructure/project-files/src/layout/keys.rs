// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value at a key of a project's file, and why a file is invalid where a value is of another kind than is read (1.30 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use crate::value::Value;

/// A table of a project's file.
pub(super) type Table = BTreeMap<String, Value>;

/// Why a project's file is invalid (1.30).
pub(super) type Why = String;

/// Returns why a file is invalid where `keys` holds a value of another kind than is read.
pub(super) fn misread(keys: &[&str]) -> Why {
    format!(
        "`{}` holds a value of another kind than is read",
        keys.join(".")
    )
}

/// Returns the value at `keys` of `table`, one key a level down: none where a key is absent.
///
/// # Errors
///
/// Where a value on the way to the last key is no table (1.30).
pub(super) fn at<'v>(table: &'v Table, keys: &[&str]) -> Result<Option<&'v Value>, Why> {
    let Some((last, above)) = keys.split_last() else {
        return Ok(None);
    };
    let mut table = table;
    for (depth, key) in above.iter().enumerate() {
        match table.get(*key) {
            Some(Value::Table(inner)) => table = inner,
            None => return Ok(None),
            Some(Value::Text(_) | Value::List(_) | Value::Other) => {
                return Err(misread(keys.get(..=depth).unwrap_or(keys)));
            }
        }
    }
    Ok(table.get(*last))
}

/// Returns the texts of `value`, the list at `keys`.
///
/// # Errors
///
/// Where it is no list of texts (1.30).
pub(super) fn texts<'v>(value: &'v Value, keys: &[&str]) -> Result<Vec<&'v str>, Why> {
    let Value::List(items) = value else {
        return Err(misread(keys));
    };
    items
        .iter()
        .map(|item| match item {
            Value::Text(text) => Ok(text.as_str()),
            Value::List(_) | Value::Table(_) | Value::Other => Err(misread(keys)),
        })
        .collect()
}

/// Returns the texts of the list at `keys`, where it is given.
///
/// # Errors
///
/// Where a value on the way is no table, or the value is no list of texts (1.30).
pub(super) fn listed<'v>(table: &'v Table, keys: &[&str]) -> Result<Option<Vec<&'v str>>, Why> {
    at(table, keys)?.map(|value| texts(value, keys)).transpose()
}
