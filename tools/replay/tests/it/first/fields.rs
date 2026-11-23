// SPDX-License-Identifier: MIT OR Apache-2.0
//! The TOML of a layer read value by value, failing closed: each fault a line of the case, and a key that no reader takes a fault too.

use toml::Spanned;
use toml::de::{DeTable, DeValue};

/// A value of a layer's TOML, with its span in the block's text.
pub(crate) type Value<'t> = Spanned<DeValue<'t>>;

/// Where a layer's block stands: the case's path, the block's text and the
/// line of the case where that text starts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct At<'c> {
    /// The case's path, as a failure names it.
    pub(crate) case: &'c str,
    /// The block's text.
    pub(crate) text: &'c str,
    /// The line of the case that holds the block's first line.
    pub(crate) line: usize,
}

impl At<'_> {
    /// Returns the line of the case that holds the byte `offset` of the block.
    pub(crate) fn line(&self, offset: usize) -> usize {
        self.line
            + self
                .text
                .get(..offset)
                .map_or(0, |before| before.matches('\n').count())
    }

    /// Returns the failure `what`, at the line of the byte `offset` of the block.
    pub(crate) fn fault(&self, offset: usize, what: &str) -> String {
        format!("{}:{}: {what}", self.case, self.line(offset))
    }
}

/// A table read key by key: a key is taken once, and a key that no reader
/// took is a fault, so that a mistyped key never passes as no key.
pub(crate) struct Fields<'a, 't> {
    at: At<'a>,
    table: &'a DeTable<'t>,
    start: usize,
    taken: Vec<&'static str>,
}

impl<'a, 't> Fields<'a, 't> {
    /// Returns the fields of `table`, whose faults stand at the byte `start` of the block.
    pub(crate) const fn new(at: At<'a>, table: &'a DeTable<'t>, start: usize) -> Self {
        Self {
            at,
            table,
            start,
            taken: Vec::new(),
        }
    }

    /// Returns the value of `key`, if the table holds it.
    pub(crate) fn optional(&mut self, key: &'static str) -> Option<&'a Value<'t>> {
        self.taken.push(key);
        self.table
            .iter()
            .find(|(name, _)| name.get_ref() == key)
            .map(|(_, value)| value)
    }

    /// Returns the value of `key`, or a fault where the table lacks it.
    pub(crate) fn required(&mut self, key: &'static str) -> Result<&'a Value<'t>, String> {
        let at = self.at;
        let start = self.start;
        self.optional(key)
            .ok_or_else(|| at.fault(start, &format!("The table lacks the key `{key}`.")))
    }

    /// Returns a fault at the first key that no reader took, if any.
    pub(crate) fn done(self) -> Result<(), String> {
        match self
            .table
            .iter()
            .find(|(name, _)| !self.taken.contains(&name.get_ref().as_ref()))
        {
            Some((name, _)) => Err(self.at.fault(
                name.span().start,
                &format!("`{}` is no key of this table.", name.get_ref()),
            )),
            None => Ok(()),
        }
    }
}

/// Returns the text that `value` holds, or a fault where it holds none.
pub(crate) fn text(at: At<'_>, value: &Value<'_>) -> Result<String, String> {
    value
        .get_ref()
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| at.fault(value.span().start, "The value is no text."))
}

/// Returns the texts of the list `value`, or a fault where it is no list of texts.
pub(crate) fn texts(at: At<'_>, value: &Value<'_>) -> Result<Vec<String>, String> {
    list(at, value)?.iter().map(|item| text(at, item)).collect()
}

/// Returns the items of the list `value`, or a fault where it is no list.
pub(crate) fn list<'a, 't>(at: At<'_>, value: &'a Value<'t>) -> Result<&'a [Value<'t>], String> {
    value
        .get_ref()
        .as_array()
        .map(AsRef::as_ref)
        .ok_or_else(|| at.fault(value.span().start, "The value is no list."))
}

/// Returns the table that `value` holds, or a fault where it holds none.
pub(crate) fn table<'a, 't>(at: At<'_>, value: &'a Value<'t>) -> Result<&'a DeTable<'t>, String> {
    value
        .get_ref()
        .as_table()
        .ok_or_else(|| at.fault(value.span().start, "The value is no table."))
}

/// Returns the whole number that `value` holds, or a fault where it holds none.
pub(crate) fn number(at: At<'_>, value: &Value<'_>) -> Result<usize, String> {
    value
        .get_ref()
        .as_integer()
        .and_then(|number| usize::from_str_radix(number.as_str(), number.radix()).ok())
        .ok_or_else(|| at.fault(value.span().start, "The value is no whole number."))
}

/// Returns the truth that `value` holds, or a fault where it holds none.
pub(crate) fn truth(at: At<'_>, value: &Value<'_>) -> Result<bool, String> {
    if let DeValue::Boolean(truth) = value.get_ref() {
        Ok(*truth)
    } else {
        Err(at.fault(
            value.span().start,
            "The value is neither `true` nor `false`.",
        ))
    }
}

/// Returns the text of `value` if it is one of `known`, or a fault that names them.
pub(crate) fn word(at: At<'_>, value: &Value<'_>, known: &[&str]) -> Result<String, String> {
    let word = text(at, value)?;
    if known.contains(&word.as_str()) {
        Ok(word)
    } else {
        Err(at.fault(
            value.span().start,
            &format!("`{word}` is none of {}.", quoted(known)),
        ))
    }
}

/// Returns `words`, each in backticks, joined by commas.
fn quoted(words: &[&str]) -> String {
    words
        .iter()
        .map(|word| format!("`{word}`"))
        .collect::<Vec<_>>()
        .join(", ")
}
