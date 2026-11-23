// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run drew: how often each operation stood in a tree, and how often a result stood at the width or fell past it.

use std::collections::BTreeMap;

use importa_fold::{Kind, Value, Width};

/// A result that holds exactly as many known strings as the width.
pub(crate) const AT_THE_WIDTH: &str = "at the width";
/// A result of known operands that is a prefix: the fall past the width.
pub(crate) const TO_A_PREFIX: &str = "known strings to a prefix";
/// A result of known operands that is anything.
pub(crate) const TO_ANYTHING: &str = "known strings to anything";

/// Counts what a run drew, each count under its name.
#[derive(Debug, Default)]
pub(crate) struct Census(BTreeMap<&'static str, usize>);

impl Census {
    /// Counts one more of `name`.
    pub(crate) fn saw(&mut self, name: &'static str) {
        *self.0.entry(name).or_default() += 1;
    }

    /// Returns how many of `name` were counted.
    pub(crate) fn of(&self, name: &str) -> usize {
        self.0.get(name).copied().unwrap_or(0)
    }

    /// Counts one operation by its name, and what its result says of the
    /// width: that it stands at it, or that known operands fell past it.
    pub(crate) fn operation(
        &mut self,
        name: &'static str,
        operands: &[&Value],
        result: &Value,
        width: Width,
    ) {
        self.saw(name);
        let held = result.strings().count();
        if held > 0 && held == width.strings() {
            self.saw(AT_THE_WIDTH);
        }
        if operands.iter().any(|operand| open(operand)) {
            return;
        }
        match result.kind() {
            Kind::Prefix { .. } => self.saw(TO_A_PREFIX),
            Kind::Anything { .. } => self.saw(TO_ANYTHING),
            Kind::Nothing | Kind::Exact(_) | Kind::Several(_) => {}
        }
    }
}

/// Returns whether a value is open: a prefix, or anything.
pub(crate) fn open(value: &Value) -> bool {
    match value.kind() {
        Kind::Prefix { .. } | Kind::Anything { .. } => true,
        Kind::Nothing | Kind::Exact(_) | Kind::Several(_) => false,
    }
}
