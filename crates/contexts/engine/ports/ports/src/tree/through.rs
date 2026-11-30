// SPDX-License-Identifier: MIT OR Apache-2.0
//! The reading of a tree through its links: what stands at each path,
//! each link that is left out at a path with why, and whether the reading
//! is cut at the bound, by 1.33 to 1.66 of `docs/spec/graph.md`.
//!
//! Where a link leads is read from the entries alone, in `through/way.rs`,
//! over the folders of `through/listing.rs`: no adapter follows a link,
//! and no system is asked, so a listing gives one answer wherever it is
//! read. The application reads a codebase from this reading, and asks a
//! tree for bytes by [`Standing::bytes_of`] alone.
//!
//! What the reading costs is counted by the reading itself where its
//! tests are built, in `through/cost.rs`, and `tests/through/cost.rs`
//! holds the count to the listing's bytes and the answer's.

mod cost;
mod listing;
mod way;

#[cfg(test)]
pub(super) use self::cost::{Cost, spent};

use std::ops::Range;

use self::cost::{Open, Stack};
use self::listing::Listing;
use self::way::{Place, Ways};
use super::entry::{Entry, Stands};
use super::path::TreePath;

/// The least that the bound is in paths: what links may add to a tree
/// that lists fewer entries.
const LEAST: usize = 10_000;

/// The least that the bound is in bytes: what the paths that links add
/// may hold where the paths that the tree lists hold fewer.
const LEAST_BYTES: usize = 1_048_576;

/// Says why a link is left out at a path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotThrough {
    /// It leads outside the tree: its target is written from a system's
    /// root, climbs above the tree's top, or meets a nested tree.
    Outside,
    /// It leads to nothing: the tree holds nothing under a name of its
    /// target, a `/` follows a file, or the target is empty.
    Nothing,
    /// It is a loop there: its target comes back to the link itself; or
    /// it leads to the folder in which the tree lists it, or a link read
    /// through on the way to that path, or to a folder above one.
    Loop,
    /// It is past the bound there: with it, links would add more paths
    /// than the tree lists entries, or than 10,000 where it lists fewer,
    /// or paths of more bytes than the tree's own hold, or than 1,048,576
    /// where those hold fewer.
    Bound,
}

/// Says why entries are no tree's, with the first path, in the order of
/// paths, that shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotATree {
    /// The path is given twice.
    Twice(TreePath),
    /// The path lies beneath one at which an entry stands: a file, a
    /// link or a nested tree, beneath which a tree holds nothing.
    Beneath(TreePath),
}

/// Holds one file that stands in a tree read through its links.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Standing<'tree> {
    /// The path at which the file stands: its own, or a path through a
    /// link.
    pub path: TreePath,
    /// The path of the file whose bytes it holds, at which
    /// [`Tree::bytes`](super::Tree::bytes) gives them: `path` itself for a
    /// file that the tree lists, and for a file at a path through a link
    /// the path at which the tree lists the file. It is the entry's own
    /// path, so that an answer holds no second copy of it.
    pub bytes_of: &'tree TreePath,
}

/// Holds one link that is left out, at a path at which it stands.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeftOut {
    /// The path: the link's own, or one under a link that is read
    /// through.
    pub path: TreePath,
    /// Why the link is left out there.
    pub why: NotThrough,
}

/// Holds a tree read through its links, each list in the order of its
/// paths, byte by byte.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReadThrough<'tree> {
    /// Each file that stands, with the path of the file whose bytes it
    /// holds.
    pub files: Vec<Standing<'tree>>,
    /// Each nested tree, at its own path and at each path through a link.
    pub nested: Vec<TreePath>,
    /// Each link that is left out, at each path at which it is, with why.
    pub left_out: Vec<LeftOut>,
    /// Whether the reading is cut at the bound: `true` exactly where a
    /// link is left out as past the bound. This is the one statement of
    /// it: who answers from this reading carries it, and works it out
    /// from nothing else.
    pub cut: bool,
}

/// What links add, in paths and in bytes.
#[derive(Clone, Copy, Default)]
struct Added {
    /// How many paths.
    paths: usize,
    /// How many bytes those paths hold together.
    bytes: usize,
}

impl Added {
    /// Returns whether this is more than `bound` allows, in paths or in
    /// bytes.
    fn passes(self, bound: Self) -> bool {
        self.paths > bound.paths || self.bytes > bound.bytes
    }
}

/// What the reading under one link holds from one step to the next: one
/// path, and a few words for each folder that it is reading. A step
/// returns before the next is taken, so whatever a walk keeps between two
/// steps is a field here or of the [`Reader`].
struct Walk {
    /// The path being written: that of the entry last met.
    at: Vec<u8>,
    /// The folders being read, each at a path at which a link stands, one
    /// under another: a step reaches the last alone.
    readings: Stack<Reading>,
}

impl Walk {
    /// Returns the room of the path and of the rows of the folders being
    /// read: what a row keeps on the heap is not read here, and is held
    /// by `a_reading_holds_at_most_half_its_listing_beyond_its_answer`, within
    /// the limit that the doc of `through/cost.rs` names. Each field is
    /// named, so that a field added and not named here does not build
    /// where the tests are built.
    #[cfg(test)]
    fn held(&self) -> usize {
        let Self { at, readings } = self;
        at.capacity() + readings.held()
    }
}

/// One folder that is being read at a path at which a link stands.
struct Reading {
    /// How many bytes of the path being written name that path.
    at: usize,
    /// How many bytes of an entry's path name the folder and the `/`
    /// after it.
    skip: usize,
    /// The entries under the folder that are still to read.
    rest: Range<usize>,
    /// The folder in which the tree lists the link that led here.
    stood: usize,
}

/// What reads one listing through its links.
struct Reader<'listing, 'tree> {
    /// The listing.
    listing: &'listing Listing<'tree>,
    /// Where each link leads.
    ways: Ways,
    /// How many links that are being read through the tree lists in each
    /// folder, for the folders with one or more.
    open: Open,
    /// What stands, as far as it is read.
    read: ReadThrough<'tree>,
}

impl Reader<'_, '_> {
    /// Returns the room of the open folders, which is all that this reads
    /// of the reader: the listing, where its links lead and what stands
    /// are named and not read, and whatever a field that is named so
    /// keeps is counted by nothing here: it is held by what a reading
    /// allocates, by
    /// `a_reading_holds_at_most_half_its_listing_beyond_its_answer`,
    /// within the limit that the doc of `through/cost.rs` names. Each
    /// field is named, so that a field added and not named here does not
    /// build where the tests are built, and no more is held by that.
    #[cfg(test)]
    fn held(&self) -> usize {
        let Self {
            listing: _,
            ways: _,
            open,
            read: _,
        } = self;
        open.held()
    }

    /// Returns whether a link to `folder` is a loop at the path being
    /// read: the tree lists a link that is being read through in that
    /// folder or in one under it. The folders under a folder are numbered
    /// together, so this is one look.
    fn is_open(&self, folder: usize) -> bool {
        #[cfg(test)]
        cost::step(1);
        self.open.any(folder..=self.listing.last(folder))
    }

    /// Puts what stands at the path `at` for the entry at `place`: a
    /// file, a nested tree, or a link, which is read through to a file or
    /// left out. Returns the folder to read at `at`, where the entry is a
    /// link that leads to a folder and is no loop there.
    fn put(&mut self, at: &[u8], place: usize) -> Option<usize> {
        let entry = self.listing.entry(place)?;
        // The path at `at` is copied into the answer, or, for a link that
        // is read through to a folder, looked at and left.
        #[cfg(test)]
        cost::step(at.len());
        let led = match entry.stands {
            Stands::File => Ok(Place::File(place)),
            Stands::Nested => {
                self.read.nested.extend(TreePath::new(at));
                return None;
            }
            Stands::Link(_) => self.ways.leads(self.listing, place),
        };
        let why = match led {
            Ok(Place::File(of)) => {
                let path = TreePath::new(at).ok()?;
                let standing = self.listing.entry(of)?.path.standing(path);
                self.read.files.push(standing);
                return None;
            }
            Ok(Place::Folder(folder)) => {
                let listed_in = self.listing.listed_in(place);
                if !self.listing.holds(folder, listed_in) && !self.is_open(folder) {
                    return Some(folder);
                }
                NotThrough::Loop
            }
            Err(why) => why,
        };
        let path = TreePath::new(at).ok()?;
        self.read.left_out.push(LeftOut { path, why });
        None
    }

    /// Reads `folder` at the path of the link at `link`, and each folder
    /// that a link under it leads to in turn, and counts each path under
    /// the link at which an entry stands into `with`, with its bytes.
    /// Returns the count, or nothing where it passes `bound`, the reading
    /// given up where it does.
    ///
    /// One path is written, and each folder being read holds how much of
    /// it is its own: no step keeps a path of its own.
    fn under(
        &mut self,
        link: usize,
        folder: usize,
        bound: Added,
        mut with: Added,
    ) -> Option<Added> {
        let at = self.listing.entry(link)?.path.as_bytes().to_vec();
        let first = self.reading(at.len(), folder, link);
        let mut walk = Walk {
            at,
            readings: Stack::of(first),
        };
        while !walk.readings.is_empty() {
            #[cfg(test)]
            {
                cost::entry();
                cost::step(1);
                cost::hold(walk.held() + self.held());
            }
            with = self.step(&mut walk, bound, with)?;
        }
        Some(with)
    }

    /// Takes one step of `walk`: the next entry under the folder that it
    /// is reading is written at its path there, counted into `with` and
    /// put, a folder that it leads to being read next; or, where no entry
    /// is left, the folder is done. Returns the count, or nothing where
    /// it passes `bound`.
    fn step(&mut self, walk: &mut Walk, bound: Added, mut with: Added) -> Option<Added> {
        let reading = walk.readings.last_mut()?;
        let Some(place) = reading.rest.next() else {
            let stood = reading.stood;
            walk.readings.pop();
            self.open.shut(stood);
            return Some(with);
        };
        let rest = self.listing.entry(place)?.path.after(reading.skip);
        walk.at.truncate(reading.at);
        walk.at.push(b'/');
        walk.at.extend_from_slice(rest);
        #[cfg(test)]
        cost::step(rest.len() + 1);
        with.paths += 1;
        with.bytes += walk.at.len();
        if with.passes(bound) {
            self.open.clear();
            return None;
        }
        if let Some(next) = self.put(&walk.at, place) {
            let reading = self.reading(walk.at.len(), next, place);
            walk.readings.push(reading);
        }
        Some(with)
    }

    /// Returns the reading of `folder` at a path of `at` bytes, by the
    /// link at `link`, whose own folder it counts as open.
    fn reading(&mut self, at: usize, folder: usize, link: usize) -> Reading {
        let stood = self.listing.listed_in(link);
        self.open.open(stood);
        Reading {
            at,
            skip: self.listing.slashed(folder),
            rest: self.listing.under(folder),
            stood,
        }
    }
}

/// Returns `entries`, a tree's listing, read through its links.
///
/// Where a link leads is read from its target and the entries alone, part
/// by part by `/` and each name by its exact bytes, from the folder in
/// which the tree lists the link: nothing is asked of a system, so the
/// entries of a working tree and of a revision are read alike, on every
/// machine. A link that leads to a file of the tree gives its path that
/// file; one that leads to a folder gives its path what stands under the
/// folder, links among it, each read from the folder in which the tree
/// lists it. Every other link is left out there, with why
/// ([`NotThrough`]).
///
/// The links to folders are taken in the order of their paths, whatever
/// order the entries are given in, and are held to the bound: together
/// they add as many paths as the entries are at most, or 10,000 where
/// they are fewer, and paths of as many bytes as the entries' own at
/// most, or 1,048,576 where those hold fewer, a path being counted
/// wherever an entry stands under a link. The first whose reading would
/// pass either is left out whole, and so is each one after it, and the
/// answer then says that it is cut at the bound ([`ReadThrough::cut`]).
///
/// So the answer's paths hold at most twice the bytes of the entries'
/// own, or 1,048,576 more than them, however the links are laid. The
/// reading looks at no path past the bound, keeps one path while it
/// reads, and finds each name by a search among its own folder's names:
/// so its steps are a multiple of the entries' bytes, of the answer's
/// and, where it is cut at the bound, of the bytes that the bound
/// allows, that grows with the logarithm of the names of one folder, the
/// library's sorts apart; and beside the entries and the answer it holds
/// one path and a few words for each folder that it reads at once.
/// Where its tests are built it counts steps, looks and some of what it
/// holds, as `through/cost.rs` says with what that count does not see,
/// and its tests hold the count on their shapes at their sizes: 12
/// steps and 4 bytes for each such byte, and 4 looks; a test binary of
/// its own holds what it allocates beyond its answer to half of the
/// entries' bytes, on its own shapes. No bytes
/// are read: [`Standing::bytes_of`] names the file to ask a tree for.
///
/// # Errors
///
/// [`NotATree`], where the entries are no tree's: a path is given twice,
/// or lies beneath a path at which an entry stands. The first such path
/// in the order of paths is named, whatever order the entries are given
/// in.
pub fn read_through(entries: &[Entry]) -> Result<ReadThrough<'_>, NotATree> {
    let listing = Listing::of(entries)?;
    let bound = Added {
        paths: listing.len().max(LEAST),
        bytes: listing.bytes().max(LEAST_BYTES),
    };
    let mut reader = Reader {
        ways: Ways::of(&listing),
        open: Open::default(),
        read: ReadThrough::default(),
        listing: &listing,
    };
    let mut added = Added::default();
    for place in 0..listing.len() {
        #[cfg(test)]
        {
            cost::entry();
            cost::step(1);
        }
        let Some(entry) = listing.entry(place) else {
            continue;
        };
        let Some(folder) = reader.put(entry.path.as_bytes(), place) else {
            continue;
        };
        let read = &reader.read;
        let kept = (read.files.len(), read.nested.len(), read.left_out.len());
        let more = (!read.cut)
            .then(|| reader.under(place, folder, bound, added))
            .flatten();
        if let Some(more) = more {
            added = more;
            continue;
        }
        reader.read.files.truncate(kept.0);
        reader.read.nested.truncate(kept.1);
        reader.read.left_out.truncate(kept.2);
        reader.read.cut = true;
        let (path, why) = (entry.path.copied(), NotThrough::Bound);
        reader.read.left_out.push(LeftOut { path, why });
    }
    let mut read = reader.read;
    read.files.sort_unstable();
    read.nested.sort_unstable();
    read.left_out.sort_unstable();
    Ok(read)
}
