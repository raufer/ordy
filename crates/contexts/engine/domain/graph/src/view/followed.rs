// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a caller follows: the edges up to a point, of the mechanisms that it names.

use std::collections::BTreeSet;

use super::point::Point;

/// What a caller follows: the edges up to a point, of the mechanisms that
/// it names by their labels, or of every mechanism where it names none.
///
/// A label is named as text, and not as the id that one graph gives it, so
/// that a label which a graph holds no edge of is still named: a view of
/// that graph then follows no edge, and never every one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Followed {
    /// The point.
    point: Point,
    /// The labels named; none names every mechanism.
    labels: BTreeSet<String>,
}

impl Followed {
    /// Returns what follows the edges up to `point`, of every mechanism.
    #[must_use]
    pub const fn up_to(point: Point) -> Self {
        Self {
            point,
            labels: BTreeSet::new(),
        }
    }

    /// Returns what follows the edges up to `point`, of the mechanisms
    /// whose labels are `named` alone, or of every mechanism where `named`
    /// holds none.
    #[must_use]
    pub fn naming(point: Point, named: &[&str]) -> Self {
        Self {
            point,
            labels: named.iter().map(|&label| label.to_owned()).collect(),
        }
    }

    /// Returns the point.
    #[must_use]
    pub const fn point(&self) -> Point {
        self.point
    }

    /// Returns the labels named, in their order; none where every
    /// mechanism is followed.
    pub fn labels(&self) -> impl ExactSizeIterator<Item = &str> {
        self.labels.iter().map(String::as_str)
    }
}
