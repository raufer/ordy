// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that each file's lookups asked, in the order of the names, so that the files that asked a name, a name under it or an open start are found by a search.

use crate::build::AskedBy;

/// The dotted names that each file's lookups asked, each with its file's
/// path and how it was asked, in the order of the names.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Asks {
    /// Each name asked, its file's path and how, in their order.
    asked: Vec<(String, String, AskedBy)>,
}

impl Asks {
    /// Returns the names asked, each given as its file's path, the name
    /// and how it was asked, in any order.
    #[must_use]
    pub fn of(asks: Vec<(String, String, AskedBy)>) -> Self {
        let mut asked: Vec<(String, String, AskedBy)> = asks
            .into_iter()
            .map(|(path, name, by)| (name, path, by))
            .collect();
        asked.sort_unstable();
        asked.dedup();
        Self { asked }
    }

    /// Returns the asks whose name starts with `start`, in their order.
    fn starting(&self, start: &str) -> &[(String, String, AskedBy)] {
        let from = self
            .asked
            .partition_point(|(name, ..)| name.as_str() < start);
        let rest = self.asked.get(from..).unwrap_or_default();
        let to = rest.partition_point(|(name, ..)| name.starts_with(start));
        rest.get(..to).unwrap_or_default()
    }

    /// Returns the asks of the name `name` itself, in their order.
    fn exactly(&self, name: &str) -> impl Iterator<Item = &(String, String, AskedBy)> {
        self.starting(name)
            .iter()
            .filter(move |(asked, ..)| asked == name)
    }

    /// Returns the paths of the files that asked `name` or a name under
    /// it, however they asked.
    pub fn at_or_under(&self, name: &str) -> impl Iterator<Item = &str> {
        let under = self.strictly_under(name).collect::<Vec<_>>();
        let at = self.exactly(name).map(|(_, path, _)| path.as_str());
        at.chain(under)
    }

    /// Returns the paths of the files that asked a name under `name`,
    /// however they asked.
    pub fn strictly_under(&self, name: &str) -> impl Iterator<Item = &str> {
        let start = format!("{name}.");
        let under = self
            .starting(&start)
            .iter()
            .map(|(_, path, _)| path.as_str());
        under.collect::<Vec<_>>().into_iter()
    }

    /// Returns the paths of the files that asked `name` as an open start
    /// or as the start of a call listing modules.
    pub fn open_at(&self, name: &str) -> impl Iterator<Item = &str> {
        let open = |(_, _, by): &&(String, String, AskedBy)| {
            matches!(by, AskedBy::Open | AskedBy::Discovery)
        };
        self.exactly(name)
            .filter(open)
            .map(|(_, path, _)| path.as_str())
    }
}
