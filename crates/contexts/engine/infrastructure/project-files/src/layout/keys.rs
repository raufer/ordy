// SPDX-License-Identifier: MIT OR Apache-2.0
//! The value at a key of a project's file, and why a file is invalid where a value is of another kind than is read (1.30 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use crate::value::Value;

/// A table of a project's file.
pub(super) type Table = BTreeMap<String, Value>;

/// Why a project's file is invalid (1.30).
pub(super) type Why = String;

/// How many characters the words of a form that is not read carry of a name that they quote, at most.
const QUOTED: usize = 48;

/// Returns `name` as the reader's words quote it between their backticks, the words of a form that is not read (1.31) and of an invalid file (1.30): each backtick of it written as `\x60`, so that no name ends the words' own backticks, and each backslash as two, so that what is written gives the name back; and no more than the first [`QUOTED`] characters of what is so written, never a part of one `\x60` or of one doubled backslash, with `…` after them where the name is longer. The cut counts the characters as they are written, since it is the written words that an output bounds.
///
/// The longest words around a name hold 68 characters, so the words
/// with their name hold 117 at most, fewer than the 128 at which an
/// output cuts a text: the words that say what is wrong stand whole, and
/// the name is what is cut. Held by
/// `a_long_name_is_cut_inside_the_words_of_a_form_that_is_not_read` and
/// `a_backtick_in_a_name_is_written_so_that_it_ends_no_backticks_of_the_words`,
/// and `a_backslash_in_a_name_is_written_as_two_so_that_the_name_reads_back`,
/// in `src/tests/form.rs`.
pub(super) fn quoted(name: &str) -> String {
    let mut written = String::new();
    let mut held = 0_usize;
    for character in name.chars() {
        let as_written: &str = match character {
            '`' => "\\x60",
            '\\' => "\\\\",
            _ => "",
        };
        let size = as_written.len().max(1);
        if held + size > QUOTED {
            written.push('…');
            return written;
        }
        if as_written.is_empty() {
            written.push(character);
        } else {
            written.push_str(as_written);
        }
        held += size;
    }
    written
}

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
