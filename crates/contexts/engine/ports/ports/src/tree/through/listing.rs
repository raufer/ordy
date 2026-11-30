// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries by their places: the folders that they make, what
//! stands under each name of a folder, which entries stand under a
//! folder, and whether the entries are a tree's (1.39 and 1.66 of
//! `docs/spec/graph.md`).
//!
//! A folder is a number, and a name is looked up in its own folder, so
//! that no step costs the length of a whole path: the listing is made in
//! one pass over the entries in the order of their paths, and holds a few
//! words for each entry and each folder. An entry's path is held as a
//! [`Path`], which counts each byte that a reading takes of it.

use std::ops::Range;

use super::NotATree;
use super::cost::{Name, Path};
use crate::tree::entry::{Entry, Stands};

/// The tree's top, a folder.
pub(super) const TOP: usize = 0;

/// Names what stands under one name of a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Child {
    /// An entry, by its place in the order of the paths.
    Entry(usize),
    /// A folder.
    Folder(usize),
}

/// One entry as the listing holds it.
#[derive(Clone, Copy)]
pub(super) struct Listed<'tree> {
    /// Its path, whose bytes are counted where they are taken.
    pub(super) path: Path<'tree>,
    /// What stands there.
    pub(super) stands: &'tree Stands,
}

/// One name of a folder and what stands under it.
struct Named<'tree> {
    /// The folder.
    folder: usize,
    /// The name, by its exact bytes, each comparison of which is counted.
    name: Name<'tree>,
    /// What stands under the name.
    child: Child,
}

/// One folder of a tree.
struct Folder {
    /// The folder above it; the top's is the top.
    above: usize,
    /// How many bytes of a path name the folder and the `/` after it.
    slashed: usize,
    /// The entries that stand under it, by their places.
    under: Range<usize>,
    /// The last folder under it, or itself: the folders are numbered so
    /// that those under a folder follow it with no other between.
    last: usize,
    /// Its names, as places of the listing's names.
    names: Range<usize>,
}

/// Holds a tree's entries by their places.
pub(super) struct Listing<'tree> {
    /// The entries, in the order of their paths.
    entries: Vec<Listed<'tree>>,
    /// The folder in which the tree lists each entry.
    listed_in: Vec<usize>,
    /// The folders, the top first and each before those under it.
    folders: Vec<Folder>,
    /// Each name of each folder, in the order of the folders and then of
    /// the names.
    names: Vec<Named<'tree>>,
    /// How many bytes the entries' paths hold together.
    bytes: usize,
}

impl<'tree> Listing<'tree> {
    /// Returns the listing of `given`, in whatever order they are given.
    ///
    /// # Errors
    ///
    /// [`NotATree`], where a path is given twice or lies beneath a path
    /// at which an entry stands.
    pub(super) fn of(given: &'tree [Entry]) -> Result<Self, NotATree> {
        let mut sorted: Vec<&Entry> = given.iter().collect();
        sorted.sort_unstable_by(|one, other| one.path.cmp(&other.path));
        let listed = |entry: &&'tree Entry| Listed {
            path: Path::of(&entry.path),
            stands: &entry.stands,
        };
        let entries: Vec<Listed<'tree>> = sorted.iter().map(listed).collect();
        // Each entry is taken once here and its bytes are added up once
        // below; the sort above is the library's, and is not counted.
        #[cfg(test)]
        super::cost::step(2 * entries.len());
        let mut listing = Self {
            listed_in: Vec::with_capacity(entries.len()),
            folders: vec![Folder {
                above: TOP,
                slashed: 0,
                under: 0..entries.len(),
                last: TOP,
                names: 0..0,
            }],
            names: Vec::new(),
            bytes: sorted.iter().map(|entry| entry.path.as_bytes().len()).sum(),
            entries,
        };
        listing.place();
        let keyed = |named: &Named<'tree>| (named.folder, named.name.sorted(), named.child);
        listing
            .names
            .sort_unstable_by(|one, other| keyed(one).cmp(&keyed(other)));
        listing.refuse()?;
        listing.span();
        Ok(listing)
    }

    /// Makes the folders and gives each entry and each folder its name
    /// in the folder above it, the entries taken in the order of their
    /// paths: the entries under one folder stand together in that order,
    /// so a folder is made where the first of them is met and is never
    /// met again once an entry that is not under it has come.
    fn place(&mut self) {
        // The folders on the way to the entry before this one.
        let mut way = vec![TOP];
        let mut before: Option<Path<'tree>> = None;
        for place in 0..self.entries.len() {
            #[cfg(test)]
            super::cost::step(1);
            let Some(entry) = self.entries.get(place).copied() else {
                continue;
            };
            let shared = entry.path.shared(before);
            // A folder on that way is on the way to this entry where the
            // two paths share its name and the `/` after it.
            while self.slashed(way.last().copied().unwrap_or(TOP)) > shared {
                #[cfg(test)]
                super::cost::step(1);
                self.close(way.pop(), place);
            }
            let mut within = way.last().copied().unwrap_or(TOP);
            let mut slashed = self.slashed(within);
            // The names under the folder that the entry before shares
            // with this one: the bytes above them are not taken again.
            let mut names = entry
                .path
                .after(slashed)
                .split(|byte| *byte == b'/')
                .peekable();
            while let Some(name) = names.next() {
                #[cfg(test)]
                super::cost::step(1);
                let child = if names.peek().is_none() {
                    Child::Entry(place)
                } else {
                    slashed += name.len() + 1;
                    Child::Folder(self.folders.len())
                };
                self.names.push(Named {
                    folder: within,
                    name: Name::of(name),
                    child,
                });
                if let Child::Folder(folder) = child {
                    self.folders.push(Folder {
                        above: within,
                        slashed,
                        under: place..self.entries.len(),
                        last: folder,
                        names: 0..0,
                    });
                    way.push(folder);
                    within = folder;
                }
            }
            self.listed_in.push(within);
            before = Some(entry.path);
        }
    }

    /// Ends the entries under `folder` before the entry at `place`.
    fn close(&mut self, folder: Option<usize>, place: usize) {
        let folder = folder.and_then(|folder| self.folders.get_mut(folder));
        if let Some(folder) = folder {
            folder.under.end = place;
        }
    }

    /// Returns why the entries are no tree's, where two things stand
    /// under one name of a folder: two entries, whose path is given
    /// twice, or an entry and a folder, the first entry under which lies
    /// beneath the entry. The names stand in their order.
    fn refuse(&self) -> Result<(), NotATree> {
        // The first path that shows it, whether it lies beneath an entry,
        // and its place: a path that is also given twice is named as given
        // twice.
        let mut first: Option<(&[u8], bool, usize)> = None;
        for pair in self.names.windows(2) {
            #[cfg(test)]
            super::cost::step(1);
            let [one, other] = pair else { continue };
            if one.folder != other.folder || !one.name.same(other.name) {
                continue;
            }
            let (place, beneath) = match (one.child, other.child) {
                (Child::Entry(twice), Child::Entry(_)) => (twice, false),
                (Child::Entry(_), Child::Folder(folder))
                | (Child::Folder(folder), Child::Entry(_)) => (self.under(folder).start, true),
                (Child::Folder(_), Child::Folder(_)) => continue,
            };
            let Some(entry) = self.entry(place) else {
                continue;
            };
            let shown = (entry.path.as_bytes(), beneath, place);
            first = Some(first.map_or(shown, |first| first.min(shown)));
        }
        let shown = first.and_then(|(_, beneath, place)| Some((self.entry(place)?, beneath)));
        match shown {
            Some((entry, true)) => Err(NotATree::Beneath(entry.path.copied())),
            Some((entry, false)) => Err(NotATree::Twice(entry.path.copied())),
            None => Ok(()),
        }
    }

    /// Gives each folder its names' places and the last folder under it;
    /// the names stand in their order, and a folder is numbered before
    /// those under it.
    fn span(&mut self) {
        for (place, named) in self.names.iter().enumerate() {
            #[cfg(test)]
            super::cost::step(1);
            if let Some(folder) = self.folders.get_mut(named.folder) {
                if folder.names.is_empty() {
                    folder.names.start = place;
                }
                folder.names.end = place + 1;
            }
        }
        for folder in (1..self.folders.len()).rev() {
            #[cfg(test)]
            super::cost::step(1);
            let Some((above, last)) = self.folders.get(folder).map(|it| (it.above, it.last)) else {
                continue;
            };
            if let Some(above) = self.folders.get_mut(above) {
                above.last = above.last.max(last);
            }
        }
    }

    /// Returns how many entries the tree lists.
    pub(super) fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns how many bytes the entries' paths hold together.
    pub(super) fn bytes(&self) -> usize {
        self.bytes
    }

    /// Returns the entry at `place` in the order of the paths.
    pub(super) fn entry(&self, place: usize) -> Option<Listed<'tree>> {
        self.entries.get(place).copied()
    }

    /// Returns what stands at `place`; a place past the entries holds a
    /// nested tree, which nothing reads.
    pub(super) fn stands(&self, place: usize) -> &'tree Stands {
        self.entry(place)
            .map_or(&Stands::Nested, |entry| entry.stands)
    }

    /// Returns the folder in which the tree lists the entry at `place`.
    pub(super) fn listed_in(&self, place: usize) -> usize {
        self.listed_in.get(place).copied().unwrap_or(TOP)
    }

    /// Returns what stands under `name` in `folder`, the name matched by
    /// its exact bytes: a search among the folder's own names, each
    /// comparison of which reads no more bytes than the shorter of the
    /// two names holds, and one.
    pub(super) fn child(&self, folder: usize, name: &[u8]) -> Option<Child> {
        let names = self.folders.get(folder)?.names.clone();
        let names = self.names.get(names)?;
        let compared = |named: &Named<'tree>| named.name.against(name);
        let at = names.binary_search_by(compared).ok()?;
        names.get(at).map(|named| named.child)
    }

    /// Returns the folder above `folder`; the top has none. Each asking
    /// is one step, so a climb is counted by the folders that it passes.
    pub(super) fn above(&self, folder: usize) -> Option<usize> {
        #[cfg(test)]
        super::cost::step(1);
        let above = self.folders.get(folder)?.above;
        (folder != TOP).then_some(above)
    }

    /// Returns the places of the entries that stand under `folder`.
    pub(super) fn under(&self, folder: usize) -> Range<usize> {
        let under = self.folders.get(folder).map(|folder| folder.under.clone());
        under.unwrap_or_default()
    }

    /// Returns how many bytes of a path name `folder` and the `/` after
    /// it; none for the top.
    pub(super) fn slashed(&self, folder: usize) -> usize {
        self.folders.get(folder).map_or(0, |folder| folder.slashed)
    }

    /// Returns the last folder under `folder`, or itself: with `folder`,
    /// the ends of the folders that it is or stands above.
    pub(super) fn last(&self, folder: usize) -> usize {
        self.folders
            .get(folder)
            .map_or(folder, |folder| folder.last)
    }

    /// Returns whether `folder` is `other` or a folder above it.
    pub(super) fn holds(&self, folder: usize, other: usize) -> bool {
        (folder..=self.last(folder)).contains(&other)
    }
}
