// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case checked whole: read into its two layers, its first judged on an implementation of the pages, and its second read.

use model::Implementation;
use replay::cases::{Layer, Unread, read};

use crate::first::{Held, first_layer};
use crate::second::{Line, second_layer};

/// What a case that held gives: what its first layer compared, the delivery
/// that its second layer names, and its command lines.
pub(crate) type Checked = (Held, String, Vec<Line>);

/// Returns what the case `text`, at `case`, gives on `implementation`, or
/// each of its failures, a line of the case.
pub(crate) fn checked(
    case: &str,
    text: &str,
    implementation: &dyn Implementation,
) -> Result<Checked, Vec<String>> {
    let layers = read(text).map_err(|unread| vec![unread_at(case, &unread)])?;
    let held = first_layer(case, &layers.first, implementation);
    let second = second_layer(case, &layers.second);
    match (held, second) {
        (Ok(held), Ok((delivery, lines))) => Ok((held, delivery, lines)),
        (held, second) => Err(held
            .err()
            .unwrap_or_default()
            .into_iter()
            .chain(second.err())
            .collect()),
    }
}

/// Returns the failure of a case that could not be read into its two layers.
fn unread_at(case: &str, unread: &Unread) -> String {
    let named = |layer: &Layer| match layer {
        Layer::First => "first layer, `toml layer-1`",
        Layer::Second => "second layer, `toml layer-2`",
    };
    match unread {
        Unread::Empty => format!("{case}:1: The case holds nothing."),
        Unread::Missing(layer) => {
            format!("{case}:1: The case holds no block of its {}.", named(layer))
        }
        Unread::Twice(layer, line) => format!(
            "{case}:{line}: The case holds a second block of its {}.",
            named(layer)
        ),
    }
}
