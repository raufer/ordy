// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where each section of the map comes in its one order: its kind, then its places in the lists of rows, contexts and layers, then its name.

use toml::de::{DeTable, DeValue};

use crate::map::table::{Listed, Table};
use crate::map::whole::is_place;

/// The kinds of section, in their order.
const KINDS: [&str; 5] = ["row", "context", "layer", "crate", "tool"];

/// Where a section comes in the order: its kind, then its places in the
/// lists, then its name.
pub(super) type Rank = (usize, usize, usize, usize, String);

/// Holds one section as the map's text spells it.
pub(super) struct Section {
    /// Its header, such as `[row.hosts]`.
    pub(super) header: String,
    /// Where it comes in the order.
    pub(super) rank: Rank,
    /// The byte of the text where its name stands.
    pub(super) at: usize,
}

/// Every section of `document`, each with its rank.
pub(super) fn sections(document: &DeTable<'_>, table: &Table, listed: &Listed) -> Vec<Section> {
    let mut found = Vec::new();
    for (key, value) in document {
        let kind = key.get_ref().as_ref();
        let (Some(order), DeValue::Table(entries)) = (
            KINDS.iter().position(|known| *known == kind),
            value.get_ref(),
        ) else {
            continue;
        };
        for (named, _) in entries {
            let (name, at) = (named.get_ref().as_ref(), named.span().start);
            let header = if kind == "crate" {
                format!("[crate.\"{name}\"]")
            } else {
                format!("[{kind}.{name}]")
            };
            if let Some(rank) = rank(order, kind, name, table, listed) {
                found.push(Section { header, rank, at });
            }
        }
    }
    found
}

/// Where the section `name` of the kind `kind`, the `order`th, comes; none
/// when no list holds its name, or a crate's is at no crate's place.
fn rank(order: usize, kind: &str, name: &str, table: &Table, listed: &Listed) -> Option<Rank> {
    let place = |list: &[String], wanted: &str| list.iter().position(|listed| listed == wanted);
    Some(match kind {
        "row" => (order, place(&listed.rows, name)?, 0, 0, String::new()),
        "context" => (order, place(&listed.contexts, name)?, 0, 0, String::new()),
        "layer" => (order, place(&listed.layers, name)?, 0, 0, String::new()),
        "crate" if !is_place(table, name) => return None,
        "crate" => match name.split('.').collect::<Vec<_>>().as_slice() {
            [context, layer, own] => {
                let row = table.contexts_row().map(|row| row.name.as_str())?;
                (
                    order,
                    place(&listed.rows, row)?,
                    place(&listed.contexts, context)?,
                    place(&listed.layers, layer)?,
                    (*own).to_owned(),
                )
            }
            [row, own] => (order, place(&listed.rows, row)?, 0, 0, (*own).to_owned()),
            _ => (order, place(&listed.rows, name)?, 0, 0, String::new()),
        },
        _ => (order, 0, 0, 0, name.to_owned()),
    })
}
