// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads `crates/map.toml`, the map of what each row, context and layer may
//! depend on, and refuses a map that the lint cannot judge by.
//!
//! A map with a fault is a finding of its own, `[map]`, at the faulty line,
//! and no crate is judged by it. Every key the map may hold is read, and an
//! unknown one is a fault, so that a mistyped key never passes as no key; a
//! section out of the order that the map's first comment states is one too
//! (`read/order.rs`).

use toml::de::{DeTable, DeValue};

use crate::finding::Finding;
use crate::map::reader::Reader;
use crate::map::table::{Lines, Table, fault};
use crate::map::whole;

mod moves;
mod order;
mod rank;

/// Reads the map from its text.
///
/// # Errors
///
/// Returns one `[map]` finding for each fault, at its line.
pub fn read(text: &str) -> Result<Table, Vec<Finding>> {
    let document = DeTable::parse(text).map_err(|error| {
        let at = error.span().map_or(0, |span| span.start);
        vec![fault(
            text,
            at,
            &format!(
                "The file is not TOML that can be read: {}",
                error.message().trim()
            ),
            "Correct the TOML at this line.",
        )]
    })?;
    let mut reader = Reader {
        text,
        faults: Vec::new(),
    };
    let (table, listed) = reader.table(document.get_ref());
    if !reader.faults.is_empty() {
        return Err(reader.faults);
    }
    let mut faults = whole::faults(&table, &listed, text, &lines(document.get_ref()));
    faults.extend(order::faults(document.get_ref(), &table, &listed, text));
    if faults.is_empty() {
        Ok(table)
    } else {
        Err(faults)
    }
}

/// The start of each section of the map, named `<section>.<name>`, of the
/// `says` that a section states, named `<section>.<name>.says`, and of each
/// top-level list, named as it is.
fn lines(document: &DeTable<'_>) -> Lines {
    let mut lines = Vec::new();
    for (section, value) in document {
        if let DeValue::Table(entries) = value.get_ref() {
            for (name, held) in entries {
                let named = format!("{}.{}", section.get_ref(), name.get_ref());
                if let DeValue::Table(keys) = held.get_ref()
                    && let Some((says, _)) = keys.iter().find(|(key, _)| &**key.get_ref() == "says")
                {
                    lines.push((format!("{named}.says"), says.span().start));
                }
                lines.push((named, name.span().start));
            }
        } else {
            lines.push((section.get_ref().to_string(), section.span().start));
        }
    }
    lines
}

#[cfg(test)]
mod tests;
