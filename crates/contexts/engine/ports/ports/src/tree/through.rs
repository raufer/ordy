// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries with its links read through: what stands at each
//! path, each link that is left out with why, and whether the tree is read
//! whole, by 1.33 to 1.57 of `docs/spec/graph.md`.
//!
//! Where a link leads is read from the entries alone, in `through/way.rs`:
//! no adapter follows a link, and no system is asked, so a listing gives
//! one answer wherever it is read.

mod listing;
mod way;

use std::collections::BTreeMap;
use std::collections::btree_map::Range;

use self::listing::{Listing, above, inside};
use self::way::{Place, Ways};
use super::entry::{Entry, Stands};
use super::path::TreePath;

/// The least that the bound is: what links may add to a tree that lists
/// fewer entries.
const LEAST: usize = 10_000;

/// Says why a link is not read through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotThrough {
    /// It leads outside the tree: its target is written from a system's
    /// root, climbs above the tree's top, or meets a nested tree.
    Outside,
    /// It leads to nothing: the tree holds nothing at a part of its
    /// target, a file stands on the way, or the target is empty.
    Nothing,
    /// It is a loop: it leads back to itself, or to a folder in which it,
    /// or a link read through on the way to it, stands, or to one above.
    Loop,
    /// It is past the bound: with it, links would add more paths than the
    /// tree lists itself, or than 10,000 where it lists fewer.
    Bound,
}

/// Holds one file that stands in a tree whose links are read through.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Standing {
    /// The path at which the file stands: its own, or a link's, or one
    /// under a link to a folder.
    pub path: TreePath,
    /// The path of the file whose bytes it holds, at which
    /// [`Tree::bytes`](super::Tree::bytes) gives them: `path` itself for a
    /// file that the tree lists, and another path for a file that stands
    /// at a link's path.
    pub bytes_of: TreePath,
}

/// Holds one link that is not read through, at a path at which it stands.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeftOut {
    /// The path: the link's own, or one under a link to a folder.
    pub path: TreePath,
    /// Why the link is not read through.
    pub why: NotThrough,
}

/// Holds a tree's entries with its links read through, each list in the
/// order of its paths, byte by byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadThrough {
    /// Each file that stands, with the path of the file whose bytes it
    /// holds. A `pyproject.toml` whose two paths differ stands only at a
    /// link's path, and its `bytes_of` is where the tree lists the file.
    pub files: Vec<Standing>,
    /// Each nested tree, at its own path and under a link read through.
    pub nested: Vec<TreePath>,
    /// Each link that is not read through, at each path at which it
    /// stands, with why.
    pub left_out: Vec<LeftOut>,
    /// Whether the tree is read whole: `false` exactly where a link is
    /// left out as past the bound. This is the one statement of it: who
    /// answers from this reading carries it, and works it out from
    /// nothing else.
    pub whole: bool,
}

/// One folder that is being read at a link's path.
struct Reading<'listing, 'tree> {
    /// The path at which what stands under the folder stands too.
    at: Vec<u8>,
    /// How many bytes of an entry's path name the folder and the `/`
    /// after it.
    skip: usize,
    /// The entries under the folder that are still to read.
    rest: Range<'listing, &'tree [u8], &'tree Stands>,
    /// The folder in which the link stands that led here.
    stood: &'tree [u8],
}

/// What reads the links of one listing through.
struct Reader<'listing, 'tree> {
    /// The listing.
    listing: &'listing Listing<'tree>,
    /// Where each link leads.
    ways: Ways<'tree>,
    /// How often each folder is one in which a link being read through
    /// stands, or a folder above one.
    open: BTreeMap<&'tree [u8], usize>,
    /// What stands, as far as it is read.
    read: ReadThrough,
}

impl<'listing, 'tree> Reader<'listing, 'tree> {
    /// Counts `folder` and each folder above it as open once more.
    fn open(&mut self, folder: &'tree [u8]) {
        let mut folder = Some(folder);
        while let Some(open) = folder {
            *self.open.entry(open).or_insert(0) += 1;
            folder = (!open.is_empty()).then(|| above(open));
        }
    }

    /// Counts `folder` and each folder above it as open once less.
    fn shut(&mut self, folder: &'tree [u8]) {
        let mut folder = Some(folder);
        while let Some(open) = folder {
            if let Some(count) = self.open.get_mut(open) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    self.open.remove(open);
                }
            }
            folder = (!open.is_empty()).then(|| above(open));
        }
    }

    /// Puts what stands at `at` for the entry at `real`: a file, a nested
    /// tree, or a link, which is read through or left out. Returns the
    /// folder to read at `at`, where the entry is a link to a folder that
    /// is no loop.
    fn put(&mut self, at: &[u8], real: &'tree [u8], stands: &'tree Stands) -> Option<&'tree [u8]> {
        let Ok(path) = TreePath::new(at) else {
            return None;
        };
        let led = match stands {
            Stands::File => Ok(Place::File(real)),
            Stands::Nested => {
                self.read.nested.push(path);
                return None;
            }
            Stands::Link(_) => self.ways.leads(self.listing, real),
        };
        let why = match led {
            Ok(Place::File(of)) => {
                if let Ok(bytes_of) = TreePath::new(of) {
                    self.read.files.push(Standing { path, bytes_of });
                }
                return None;
            }
            Ok(Place::Folder(folder)) => {
                let stood = above(real);
                if !inside(folder, stood) && !self.open.contains_key(folder) {
                    return Some(folder);
                }
                NotThrough::Loop
            }
            Err(why) => why,
        };
        self.read.left_out.push(LeftOut { path, why });
        None
    }

    /// Reads `folder` at the path of the link `link`, and each folder that
    /// a link under it leads to in turn. Returns how many paths the link
    /// adds, each one under it at which an entry stands; or nothing where
    /// they are more than `room`, the reading given up where it passes
    /// them.
    fn under(&mut self, link: &'tree [u8], folder: &'tree [u8], room: usize) -> Option<usize> {
        let mut added = 0_usize;
        let mut stack = vec![self.reading(link.to_vec(), folder, above(link))];
        while let Some(top) = stack.last_mut() {
            let Some((&real, &stands)) = top.rest.next() else {
                if let Some(done) = stack.pop() {
                    self.shut(done.stood);
                }
                continue;
            };
            let rest = real.get(top.skip..).unwrap_or_default();
            let at = [top.at.as_slice(), b"/", rest].concat();
            added += 1;
            if added > room {
                for reading in stack {
                    self.shut(reading.stood);
                }
                return None;
            }
            if let Some(next) = self.put(&at, real, stands) {
                stack.push(self.reading(at, next, above(real)));
            }
        }
        Some(added)
    }

    /// Returns the reading of `folder` at the path `at`, by a link that
    /// stands in the folder `stood`, which it counts as open.
    fn reading(
        &mut self,
        at: Vec<u8>,
        folder: &'tree [u8],
        stood: &'tree [u8],
    ) -> Reading<'listing, 'tree> {
        self.open(stood);
        Reading {
            at,
            skip: if folder.is_empty() {
                0
            } else {
                folder.len() + 1
            },
            rest: self.listing.under(folder),
            stood,
        }
    }
}

/// Returns `entries`, a tree's listing, with its links read through.
///
/// Where a link leads is read from its target and the entries alone, part
/// by part by `/` and each name by its exact bytes, from the folder in
/// which the link stands: nothing is asked of a system, so the entries of
/// a working tree and of a revision are read alike, on every machine. A
/// link that leads to a file of the tree gives its path that file; one
/// that leads to a folder gives its path what stands under the folder,
/// links among it, each read from the folder in which it stands itself.
/// Every other link is left out, with why ([`NotThrough`]).
///
/// The links to folders are taken in the order of their paths, whatever
/// order the entries are given in, and add as many paths as the entries
/// are at most, or 10,000 where they are fewer, a path being counted
/// wherever an entry stands under a link: the first whose reading would
/// pass that is left out whole, and so is each one after it, and the
/// answer then says that the tree is not read whole
/// ([`ReadThrough::whole`]). So the answer holds at most twice the
/// entries, or 10,000 paths more than them, however the links are laid,
/// and the reading looks at no more.
///
/// The entries are a tree's: each path once, and nothing beneath a file,
/// a link or a nested tree. No bytes are read: [`Standing::bytes_of`]
/// names the file to ask a tree for.
#[must_use]
pub fn read_through(entries: &[Entry]) -> ReadThrough {
    let listing = Listing::of(entries);
    let bound = listing.len().max(LEAST);
    let mut reader = Reader {
        ways: Ways::default(),
        open: BTreeMap::new(),
        read: ReadThrough {
            files: Vec::new(),
            nested: Vec::new(),
            left_out: Vec::new(),
            whole: true,
        },
        listing: &listing,
    };
    let listed: Vec<_> = listing.under(b"").collect();
    let mut added = 0_usize;
    for (&real, &stands) in listed {
        let Some(folder) = reader.put(real, real, stands) else {
            continue;
        };
        let read = &reader.read;
        let kept = (read.files.len(), read.nested.len(), read.left_out.len());
        let room = bound.saturating_sub(added);
        if let Some(more) = read
            .whole
            .then(|| reader.under(real, folder, room))
            .flatten()
        {
            added += more;
            continue;
        }
        reader.read.files.truncate(kept.0);
        reader.read.nested.truncate(kept.1);
        reader.read.left_out.truncate(kept.2);
        reader.read.whole = false;
        if let Ok(path) = TreePath::new(real) {
            let why = NotThrough::Bound;
            reader.read.left_out.push(LeftOut { path, why });
        }
    }
    let mut read = reader.read;
    read.files.sort_unstable();
    read.nested.sort_unstable();
    read.left_out.sort_unstable();
    read
}
