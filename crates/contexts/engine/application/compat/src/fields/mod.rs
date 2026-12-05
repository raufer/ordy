// SPDX-License-Identifier: MIT OR Apache-2.0
//! The fields of import-linter 2.15's contracts, each parsed as its field class parses it: a text, a boolean, a whole number, an alert level, a module expression, an import expression and a layer (3.1 to 3.4 of `docs/spec/compat.md`).

mod parsed;
#[cfg(test)]
mod tests;

pub(crate) use parsed::{
    Alerting, Expression, Import, Layer, Refused, Tail, alerting, boolean, expression, import,
    items, layer, text, whole,
};
