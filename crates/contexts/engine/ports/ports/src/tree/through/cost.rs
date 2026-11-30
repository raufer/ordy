// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a reading costs, as far as the reading itself counts it, where
//! its tests are built and nowhere else: steps, looks, and some of what
//! it holds at once.
//!
//! A step is counted for each turn of the loops that stand in the
//! reading, and for each byte and each comparison of a name that is
//! taken by a counted road: a [`Path`] counts each byte that it hands
//! out, compares or copies, and [`Name::against`] and [`Name::same`]
//! count each comparison. A look is one reach for a folder that a walk
//! is reading ([`Stack`]) or for the folders in which links are open
//! ([`Open`]): the most looks of one turn over an entry are kept.
//!
//! The count does not see a loop that takes no step of its own, over
//! the listing's own tables or over bytes that a counted road has
//! already handed out; nor a comparison of a name's bytes as
//! [`Name::sorted`] gives them; nor the library's sorts, of the entries
//! by their paths, of a folder's names and of the answer's lists. So a
//! reading may cost more than its count says, and the tests of the
//! count hold the loops and the roads as they stand, and no more.
//!
//! Of what a reading holds beside the listing and the answer, the count
//! takes, at each step of a walk, the room of the path that it writes,
//! of the rows of the folders that it reads at once and of the open
//! folders, and the targets that are read at once. It takes nothing
//! that a row or another field keeps on the heap: that is held by what
//! a reading allocates, in a test binary of its own, by
//! `a_reading_holds_at_most_half_its_listing_beyond_its_answer`, which
//! takes the most bytes allocated at once while a reading runs, less
//! the answer that it returns. That sees what is kept only where it
//! passes what the answer still gains: a list kept whole until its
//! folder's reading ends, in a reading that is whole and reads its
//! links last; and not a list dropped entry by entry, a reading that is
//! cut at the bound, or a link read before its folder's files. A build
//! that is no test's holds no counter and counts nothing.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use super::Standing;
use crate::tree::path::TreePath;

/// What the readings of one thread cost.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(in crate::tree) struct Cost {
    /// The steps taken.
    pub(in crate::tree) steps: usize,
    /// The most bytes that a walk held at once, beside the listing and
    /// the answer.
    pub(in crate::tree) held: usize,
    /// The most looks that one turn over an entry took.
    pub(in crate::tree) looks: usize,
}

#[cfg(test)]
thread_local! {
    /// What the readings on this thread cost since it was last asked.
    static SPENT: std::cell::Cell<Cost> = const { std::cell::Cell::new(Cost { steps: 0, held: 0, looks: 0 }) };
    /// The looks of the turn over an entry that is being taken.
    static LOOKS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts that a turn over an entry begins on this thread, the listing's
/// or a walk's: its looks are counted from none.
#[cfg(test)]
pub(super) fn entry() {
    LOOKS.with(|looks| looks.set(0));
}

/// Counts one look of the turn that is being taken on this thread.
#[cfg(test)]
fn look() {
    let taken = LOOKS.with(|looks| {
        looks.set(looks.get() + 1);
        looks.get()
    });
    SPENT.with(|spent| {
        let mut cost = spent.get();
        cost.looks = cost.looks.max(taken);
        spent.set(cost);
    });
}

/// Counts `steps` more steps of the reading on this thread.
#[cfg(test)]
pub(super) fn step(steps: usize) {
    SPENT.with(|spent| {
        let mut cost = spent.get();
        cost.steps += steps;
        spent.set(cost);
    });
}

/// Counts that a walk on this thread holds `bytes` now.
#[cfg(test)]
pub(super) fn hold(bytes: usize) {
    SPENT.with(|spent| {
        let mut cost = spent.get();
        cost.held = cost.held.max(bytes);
        spent.set(cost);
    });
}

/// Returns what the readings on this thread cost since the last call.
#[cfg(test)]
pub(in crate::tree) fn spent() -> Cost {
    SPENT.with(std::cell::Cell::take)
}

/// One entry's path as a reading takes it: each taking counts the bytes
/// that it hands out.
#[derive(Clone, Copy)]
pub(super) struct Path<'tree>(&'tree TreePath);

impl<'tree> Path<'tree> {
    /// Returns the path of an entry, none of its bytes taken.
    pub(super) fn of(path: &'tree TreePath) -> Self {
        Self(path)
    }

    /// Returns the whole path's bytes, each counted.
    pub(super) fn as_bytes(self) -> &'tree [u8] {
        self.after(0)
    }

    /// Returns the path's bytes after its first `skip`, each counted: the
    /// names of an entry under a folder whose own name and `/` are that
    /// long.
    pub(super) fn after(self, skip: usize) -> &'tree [u8] {
        let rest = self.0.as_bytes().get(skip..).unwrap_or_default();
        #[cfg(test)]
        step(rest.len());
        rest
    }

    /// Returns how many bytes the path and `before` share at their start,
    /// each byte compared counted, and one.
    pub(super) fn shared(self, before: Option<Self>) -> usize {
        let before = before.map_or(&[][..], |before| before.0.as_bytes());
        let alike = |(one, other): &(&u8, &u8)| one == other;
        let shared = self.0.as_bytes().iter().zip(before).take_while(alike);
        let shared = shared.count();
        #[cfg(test)]
        step(shared + 1);
        shared
    }

    /// Returns a copy of the path, each byte counted: what an answer
    /// names a link or a refusal by.
    pub(super) fn copied(self) -> TreePath {
        #[cfg(test)]
        step(self.0.as_bytes().len());
        self.0.clone()
    }

    /// Returns the file that stands at `path` and holds this path's
    /// bytes: the answer borrows the path, and none of its bytes is
    /// handed out.
    pub(super) fn standing(self, path: TreePath) -> Standing<'tree> {
        Standing {
            path,
            bytes_of: self.0,
        }
    }
}

/// One name of a folder as a reading compares it: each comparison counts
/// the bytes that it reads, and one.
#[derive(Clone, Copy)]
pub(super) struct Name<'tree>(&'tree [u8]);

impl<'tree> Name<'tree> {
    /// Returns the name that `bytes` spell.
    pub(super) fn of(bytes: &'tree [u8]) -> Self {
        Self(bytes)
    }

    /// Returns how the name stands to `other`, by exact bytes: no more
    /// bytes are read than the shorter of the two holds, and one.
    pub(super) fn against(self, other: &[u8]) -> Ordering {
        #[cfg(test)]
        step(self.0.len().min(other.len()) + 1);
        self.0.cmp(other)
    }

    /// Returns whether the name is `other`, by exact bytes, counted as
    /// one comparison.
    pub(super) fn same(self, other: Self) -> bool {
        self.against(other.0).is_eq()
    }

    /// Returns the name's bytes for the library's sort of a folder's
    /// names, which is not counted, and for nothing else.
    pub(super) fn sorted(self) -> &'tree [u8] {
        self.0
    }
}

/// The folders that a walk is reading, one under another: a walk reaches
/// the last alone, and each reach is one look.
pub(super) struct Stack<T>(Vec<T>);

impl<T> Stack<T> {
    /// Returns the stack of `first` alone.
    pub(super) fn of(first: T) -> Self {
        Self(vec![first])
    }

    /// Returns whether no folder is being read.
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the folder that is being read: the last.
    pub(super) fn last_mut(&mut self) -> Option<&mut T> {
        #[cfg(test)]
        look();
        self.0.last_mut()
    }

    /// Reads `next` under the last.
    pub(super) fn push(&mut self, next: T) {
        #[cfg(test)]
        look();
        self.0.push(next);
    }

    /// Ends the reading of the last.
    pub(super) fn pop(&mut self) {
        #[cfg(test)]
        look();
        self.0.pop();
    }

    /// Returns the room of the stack's own rows, and nothing that a row
    /// keeps on the heap, which the test of what a reading allocates
    /// holds within the limit that this file's own doc names.
    #[cfg(test)]
    pub(super) fn held(&self) -> usize {
        self.0.capacity() * size_of::<T>()
    }
}

/// How many links that are being read through the tree lists in each
/// folder, for the folders with one or more: each asking and each change
/// is one look.
#[derive(Default)]
pub(super) struct Open(BTreeMap<usize, usize>);

impl Open {
    /// Returns whether a link is open in one of `folders`, which are
    /// numbered together: one search.
    pub(super) fn any(&self, folders: RangeInclusive<usize>) -> bool {
        #[cfg(test)]
        look();
        self.0.range(folders).next().is_some()
    }

    /// Counts one link more as being read through in `folder`.
    pub(super) fn open(&mut self, folder: usize) {
        #[cfg(test)]
        look();
        *self.0.entry(folder).or_insert(0) += 1;
    }

    /// Counts one link fewer as being read through in `folder`.
    pub(super) fn shut(&mut self, folder: usize) {
        #[cfg(test)]
        look();
        if let Some(count) = self.0.get_mut(&folder) {
            *count = count.saturating_sub(1);
            if *count == 0 {
                self.0.remove(&folder);
            }
        }
    }

    /// Counts no link as being read through.
    pub(super) fn clear(&mut self) {
        self.0.clear();
    }

    /// Returns how many bytes the open folders hold.
    #[cfg(test)]
    pub(super) fn held(&self) -> usize {
        self.0.len() * size_of::<(usize, usize)>()
    }
}
