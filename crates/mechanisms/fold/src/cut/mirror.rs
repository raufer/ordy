// SPDX-License-Identifier: MIT OR Apache-2.0
//! A value with every string turned around.

use crate::value::{Shape, Value, mirrored};

impl Value {
    /// Returns the value of every string of this one with its characters in
    /// the opposite order: a prefix becomes the suffix, and a suffix the
    /// prefix.
    pub(crate) fn mirrored(&self) -> Self {
        match &self.shape {
            Shape::Known(strings) => {
                Self::known(strings.iter().map(|text| mirrored(text)).collect())
            }
            Shape::Open { prefix, suffix } => Self::opened(mirrored(suffix), mirrored(prefix)),
        }
    }
}
