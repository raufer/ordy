// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recording asked by path: its paths in one text, in their order, and its uses' places in one list, and the parts that it is made of.

use std::collections::BTreeMap;

use super::recorded::{Actor, Recorded, Use, Used};

/// The parts that a recording is made of, as [`Recording::parts`] gives
/// them and [`Recording::of_parts`] takes them back.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parts<'r> {
    /// Every path, one after another, in their order.
    pub paths: &'r str,
    /// Where each path ends in `paths`, in the order of the paths.
    pub ends: &'r [u32],
    /// Where each use of each path ends in `places`, four for a path, in
    /// the order of the paths and of [`Use::ALL`].
    pub marks: &'r [u32],
    /// The places of the actors of every use, path after path and use
    /// after use.
    pub places: &'r [u32],
}

/// What one recorded run of the suite was seen to use, asked by path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recording {
    /// What was recorded.
    pub(super) recorded: Recorded,
    /// Every path, one after another, in their order.
    pub(super) paths: String,
    /// Where each path ends in `paths`, in the order of the paths.
    pub(super) ends: Vec<u32>,
    /// Where each use of each path ends in `places`, four for a path, in the order of the paths and of [`Use::ALL`].
    pub(super) marks: Vec<u32>,
    /// The places of the actors of every use, path after path and use after use.
    pub(super) places: Vec<u32>,
}

impl Recording {
    /// Returns the recording of `recorded` whose paths were used as `used` says: each path with the places of the actors of each use, in the order of [`Use::ALL`].
    ///
    /// A path given twice holds what each gave, and each use's places are
    /// kept in their order and once each, whatever order they were given in.
    #[must_use]
    pub fn new(
        recorded: Recorded,
        used: impl IntoIterator<Item = (String, [Vec<u32>; 4])>,
    ) -> Self {
        let mut joined: BTreeMap<String, [Vec<u32>; 4]> = BTreeMap::new();
        for (path, by) in used {
            let held = joined.entry(path).or_default();
            for (places, given) in held.iter_mut().zip(by) {
                places.extend(given);
            }
        }
        let mut recording = Self {
            recorded,
            paths: String::new(),
            ends: Vec::with_capacity(joined.len()),
            marks: Vec::with_capacity(joined.len() * 4),
            places: Vec::new(),
        };
        for (path, by) in joined {
            recording.paths.push_str(&path);
            recording.ends.push(width(recording.paths.len()));
            for mut places in by {
                places.sort_unstable();
                places.dedup();
                recording.places.extend(places);
                recording.marks.push(width(recording.places.len()));
            }
        }
        recording
    }

    /// Returns the recording of `recorded` made of `paths` and of its ends,
    /// marks and places, as [`Recording::parts`] gives them: none where they
    /// do not hold together, as where the last end does not close the text
    /// of the paths, the marks are not four for a path or the last does not
    /// close the places, a path or a use is not found where its ends and
    /// marks say, or the paths do not stand in their order once each.
    ///
    /// # Examples
    ///
    /// ```
    /// use ordy_impact::{Ran, Recorded, Recording};
    ///
    /// let recorded = Recorded { name: "r7".to_owned(), revision: "9a0b".to_owned(), ran: Ran::Whole, actors: Vec::new() };
    /// let recording = Recording::new(recorded.clone(), [("a.yaml".to_owned(), [vec![0], vec![], vec![], vec![]])]);
    ///
    /// let parts = recording.parts();
    /// let numbers = [parts.ends, parts.marks, parts.places].map(<[u32]>::to_vec);
    /// let again = Recording::of_parts(recorded.clone(), parts.paths.to_owned(), numbers);
    /// assert_eq!(again, Some(recording));
    /// let cut = Recording::of_parts(recorded, "a.yam".to_owned(), [vec![6], vec![1, 1, 1, 1], vec![0]]);
    /// assert_eq!(cut, None);
    /// ```
    #[must_use]
    pub fn of_parts(
        recorded: Recorded,
        paths: String,
        [ends, marks, places]: [Vec<u32>; 3],
    ) -> Option<Self> {
        let recording = Self {
            recorded,
            paths,
            ends,
            marks,
            places,
        };
        recording.holds().then_some(recording)
    }

    /// Returns the parts that the recording is made of: the text of its
    /// paths, and its ends, marks and places.
    #[must_use]
    pub fn parts(&self) -> Parts<'_> {
        Parts {
            paths: &self.paths,
            ends: &self.ends,
            marks: &self.marks,
            places: &self.places,
        }
    }

    /// Returns what was recorded: its name, its revision, how much of the suite ran, and its actors.
    #[must_use]
    pub const fn recorded(&self) -> &Recorded {
        &self.recorded
    }

    /// Returns the actor at `place`, none where the recording holds no actor there.
    #[must_use]
    pub fn actor(&self, place: u32) -> Option<&Actor> {
        self.recorded.actors.get(usize::try_from(place).ok()?)
    }

    /// Returns how many paths the recording holds.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.ends.len()
    }

    /// Returns whether the recording holds no path.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }

    /// Returns what the recording says of `path`, none where no actor used it.
    #[must_use]
    pub fn used(&self, path: &str) -> Option<Used<'_>> {
        let (mut low, mut high) = (0, self.len());
        while low < high {
            let middle = low + (high - low) / 2;
            let found = self.at(middle)?;
            match found.path.cmp(path) {
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
                std::cmp::Ordering::Equal => return Some(found),
            }
        }
        None
    }

    /// Returns what the recording says of each path, in the order of the paths.
    pub fn paths(&self) -> impl Iterator<Item = Used<'_>> {
        (0..self.len()).filter_map(|index| self.at(index))
    }

    /// Returns whether the recording holds together: the last end closes the text of the paths, the marks are four for a path and the last closes the places, every path and use is found where its ends and marks say, and the paths stand in their order once each.
    fn holds(&self) -> bool {
        let last = |ends: &[u32]| ends.last().map_or(0, |end| end_of(*end));
        last(&self.ends) == self.paths.len()
            && self.marks.len() == self.ends.len() * 4
            && last(&self.marks) == self.places.len()
            && self.paths().count() == self.len()
            && self
                .paths()
                .zip(self.paths().skip(1))
                .all(|(one, next)| one.path < next.path)
    }

    /// Returns what the recording says of its path at `index` in the order of the paths.
    fn at(&self, index: usize) -> Option<Used<'_>> {
        let start = index.checked_sub(1).map_or(Some(0), |before| {
            self.ends.get(before).map(|end| end_of(*end))
        })?;
        let path = self.paths.get(start..end_of(*self.ends.get(index)?))?;
        let mut by: [&[u32]; 4] = [&[]; 4];
        let mut from = (index * 4).checked_sub(1).map_or(Some(0), |before| {
            self.marks.get(before).map(|mark| end_of(*mark))
        })?;
        for (places, used) in by.iter_mut().zip(Use::ALL) {
            let to = end_of(*self.marks.get(index * 4 + used.at())?);
            *places = self.places.get(from..to)?;
            from = to;
        }
        Some(Used { path, by })
    }
}

/// Returns `length` as an end that a recording keeps, which no recording of fewer than 4 GiB of paths or places passes.
fn width(length: usize) -> u32 {
    u32::try_from(length).unwrap_or(u32::MAX)
}

/// Returns an end that a recording keeps as an index.
fn end_of(end: u32) -> usize {
    usize::try_from(end).unwrap_or(usize::MAX)
}
