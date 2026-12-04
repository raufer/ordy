// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a graph overlaid: the graph's own and those that an overlay adds, in the order of their paths.
//!
//! A file added stands among the graph's by its path, so each of the
//! graph's files moves past the files added before it, and keeps its place
//! among the graph's own: every list that a snapshot keeps in the order of
//! the files keeps its order.

use std::collections::BTreeSet;

use super::assumed::Overlay;
use super::error::OverlayError;
use crate::snapshot::{ONE_FILE, Section, Sections, place};

/// The files of a graph overlaid, in the order of their paths.
pub(super) struct Files<'given> {
    /// How many files the graph holds.
    held: u32,
    /// The paths added, rising: none of them a file of the graph.
    pub(super) added: Vec<&'given str>,
    /// For each path added, how many of the graph's files stand before it.
    pub(super) before: Vec<u32>,
    /// For each of the graph's files, its place among the files overlaid;
    /// empty where no file is added, as each keeps its place.
    places: Vec<u32>,
}

impl<'given> Files<'given> {
    /// Returns the files of the graph whose sections are `sections`
    /// overlaid by `overlay`: the files that it adds, and the ends of each
    /// import that it adds, where the graph holds no file at their paths.
    ///
    /// # Errors
    ///
    /// Returns [`OverlayError::Nested`] for the first path added that a
    /// file of the graph overlaid stands under, or that stands under one;
    /// and [`OverlayError::TooLarge`] where the files are more than a
    /// snapshot counts.
    pub(super) fn of(
        sections: &Sections<'_>,
        overlay: &'given Overlay,
    ) -> Result<Self, OverlayError> {
        let files = Self::placed(sections, overlay).ok_or(OverlayError::TooLarge)?;
        if let Some((path, other)) = files.nested(sections) {
            return Err(OverlayError::Nested {
                path: path.to_owned(),
                other,
            });
        }
        Ok(files)
    }

    /// Returns the first path added, in order, that a file of the graph
    /// overlaid stands under, or that stands under one, with the first such
    /// file.
    fn nested(&self, sections: &Sections<'_>) -> Option<(&'given str, String)> {
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        let held =
            |path: &str| paths.find(path).is_some() || self.added.binary_search(&path).is_ok();
        for path in &self.added {
            let folder = format!("{path}/");
            let (mut first, mut high) = (0, paths.len());
            while first < high {
                let middle = first + (high - first) / 2;
                if paths
                    .bytes(middle)
                    .is_some_and(|text| text < folder.as_bytes())
                {
                    first = middle + 1;
                } else {
                    high = middle;
                }
            }
            let under_held = paths.text(first).filter(|text| text.starts_with(&folder));
            let under_added = self
                .added
                .iter()
                .find(|other| other.starts_with(&folder))
                .copied();
            let above = path
                .match_indices('/')
                .map(|(at, _)| path.get(..at).unwrap_or_default())
                .find(|above| held(above));
            let others = [under_held, under_added, above];
            if let Some(other) = others.into_iter().flatten().min() {
                return Some((path, other.to_owned()));
            }
        }
        None
    }

    /// Returns the files overlaid, each added at its place; none where they
    /// are more than a snapshot counts.
    fn placed(sections: &Sections<'_>, overlay: &'given Overlay) -> Option<Self> {
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        let named = overlay.files.iter().map(|path| &**path);
        let ends = overlay.adds.iter().flat_map(|(from, to)| [&**from, &**to]);
        let added: BTreeSet<&str> = named
            .chain(ends)
            .filter(|path| paths.find(path).is_none())
            .collect();
        let added: Vec<&str> = added.into_iter().collect();
        let held = u32::try_from(paths.len()).ok()?;
        let count = u32::try_from(added.len()).ok()?;
        held.checked_add(count).filter(|files| *files < ONE_FILE)?;
        let mut before = Vec::with_capacity(added.len());
        let mut at = 0;
        for path in &added {
            while paths.bytes(at).is_some_and(|held| held < path.as_bytes()) {
                at += 1;
            }
            before.push(u32::try_from(at).ok()?);
        }
        let mut places = Vec::new();
        if !added.is_empty() {
            let mut moved = 0;
            places.reserve(paths.len());
            for file in 0..held {
                while before.get(moved).is_some_and(|first| *first <= file) {
                    moved += 1;
                }
                places.push(file + u32::try_from(moved).ok()?);
            }
        }
        Some(Self {
            held,
            added,
            before,
            places,
        })
    }

    /// Returns whether every file of the graph keeps its place: none is
    /// added.
    pub(super) fn same(&self) -> bool {
        self.added.is_empty()
    }

    /// Returns how many files the graph holds.
    pub(super) const fn held(&self) -> u32 {
        self.held
    }

    /// Returns the place among the files overlaid of the graph's file at
    /// `file`.
    pub(super) fn place(&self, file: u32) -> u32 {
        if self.same() {
            return file;
        }
        self.places.get(place(file)).copied().unwrap_or(file)
    }

    /// Returns the place among the files overlaid of the file added at
    /// `added` of the paths added.
    pub(super) fn added_place(&self, added: usize) -> Option<u32> {
        let before = *self.before.get(added)?;
        before.checked_add(u32::try_from(added).ok()?)
    }

    /// Returns the place among the files overlaid of the file at `path`,
    /// the graph's or one added; none where neither is at it.
    pub(super) fn find(&self, sections: &Sections<'_>, path: &str) -> Option<u32> {
        let paths = sections.texts(Section::PathOffsets, Section::PathText);
        if let Some(file) = paths.find(path) {
            return Some(self.place(u32::try_from(file).ok()?));
        }
        let added = self.added.binary_search(&path).ok()?;
        self.added_place(added)
    }

    /// Returns how many of the graph's files stand before `place` among
    /// the files overlaid.
    pub(super) fn held_before(&self, place: u32) -> u32 {
        if self.same() {
            return place;
        }
        let before = self.places.partition_point(|held| *held < place);
        u32::try_from(before).unwrap_or(self.held)
    }

    /// Returns the graph's file at `place` among the files overlaid; none
    /// where a file added stands there.
    pub(super) fn held_at(&self, place: u32) -> Option<u32> {
        if self.same() {
            return Some(place);
        }
        let file = self.places.binary_search(&place).ok()?;
        u32::try_from(file).ok()
    }
}
