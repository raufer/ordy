// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a link leads, read from its target and the tree's entries alone
//! (1.35 to 1.48 of `docs/spec/graph.md`).

use super::NotThrough;
use super::listing::{Child, Listing, TOP};
use crate::tree::entry::Stands;

/// Names a place inside a tree that a link leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    /// A folder of the listing.
    Folder(usize),
    /// A file of the tree, by its place in the order of the paths.
    File(usize),
}

/// What is known of where one link leads.
#[derive(Clone, Copy)]
enum Known {
    /// Nothing: its target is not read.
    Unread,
    /// Its target is being read.
    Reading,
    /// Where it leads, or why it does not lead inside the tree.
    Led(Result<Place, NotThrough>),
}

/// One target that is being read.
struct Target<'tree> {
    /// The link, by its place.
    link: usize,
    /// What of the target is still to read: nothing once its last part is
    /// read, and the empty part after a `/` at its end before that.
    rest: Option<&'tree [u8]>,
}

/// Holds where each link read so far leads, each target read once.
pub(super) struct Ways {
    /// What is known of each entry that is a link, by its place.
    known: Vec<Known>,
}

impl Ways {
    /// Returns the ways of `listing`, none read.
    pub(super) fn of(listing: &Listing<'_>) -> Self {
        Self {
            known: vec![Known::Unread; listing.len()],
        }
    }

    /// Returns where the link at `link` of `listing` leads, or why it
    /// does not lead inside the tree.
    ///
    /// The targets are read with no recursion, so that a chain of links
    /// of any length is read: the targets being read stand in one list,
    /// a link met at a name putting its own target before the rest of the
    /// one that names it, and each holds only what of it is still to read.
    pub(super) fn leads<'tree>(
        &mut self,
        listing: &Listing<'tree>,
        link: usize,
    ) -> Result<Place, NotThrough> {
        if let Some(Known::Led(led)) = self.known.get(link) {
            return *led;
        }
        let mut reading: Vec<Target<'tree>> = Vec::new();
        let mut place = Place::Folder(TOP);
        let mut met = self.starts(listing, link, &mut reading, &mut place);
        while met.is_ok() {
            #[cfg(test)]
            super::cost::step(1);
            let Some(target) = reading.last_mut() else {
                break;
            };
            let Some(rest) = target.rest else {
                // The target is read to its end: its link leads to the
                // place reached, from which the target that named it
                // goes on.
                let read = target.link;
                reading.pop();
                self.know(read, Known::Led(Ok(place)));
                continue;
            };
            let slash = rest.iter().position(|byte| *byte == b'/');
            let part = slash.and_then(|slash| rest.get(..slash)).unwrap_or(rest);
            #[cfg(test)]
            super::cost::step(part.len() + 1);
            target.rest = slash.and_then(|slash| rest.get(slash + 1..));
            met = self.steps(listing, part, &mut reading, &mut place);
        }
        if let Err(why) = met {
            // Each link whose target is still being read met, at a name,
            // the link that does not lead inside: it leads as that one.
            for target in reading {
                #[cfg(test)]
                super::cost::step(1);
                self.know(target.link, Known::Led(Err(why)));
            }
            return Err(why);
        }
        Ok(place)
    }

    /// Records `known` of the link at `link`.
    fn know(&mut self, link: usize, known: Known) {
        if let Some(of) = self.known.get_mut(link) {
            *of = known;
        }
    }

    /// Starts on the target of the link at `link`, which is read from the
    /// folder in which the tree lists the link.
    fn starts<'tree>(
        &mut self,
        listing: &Listing<'tree>,
        link: usize,
        reading: &mut Vec<Target<'tree>>,
        place: &mut Place,
    ) -> Result<(), NotThrough> {
        let Stands::Link(target) = listing.stands(link) else {
            return Err(NotThrough::Nothing);
        };
        reading.push(Target {
            link,
            rest: Some(target),
        });
        #[cfg(test)]
        super::cost::hold(reading.capacity() * size_of::<Target<'tree>>());
        if target.is_empty() {
            return Err(NotThrough::Nothing);
        }
        if target.starts_with(b"/") {
            return Err(NotThrough::Outside);
        }
        self.know(link, Known::Reading);
        *place = Place::Folder(listing.listed_in(link));
        Ok(())
    }

    /// Reads the part `part` at `place`, and moves `place` to what it
    /// names; a link met there whose target is not read is started on.
    fn steps<'tree>(
        &mut self,
        listing: &Listing<'tree>,
        part: &[u8],
        reading: &mut Vec<Target<'tree>>,
        place: &mut Place,
    ) -> Result<(), NotThrough> {
        let Place::Folder(folder) = *place else {
            return Err(NotThrough::Nothing);
        };
        let named = match part {
            b"" | b"." => return Ok(()),
            b".." => {
                let above = listing.above(folder).ok_or(NotThrough::Outside)?;
                *place = Place::Folder(above);
                return Ok(());
            }
            name => listing.child(folder, name).ok_or(NotThrough::Nothing)?,
        };
        *place = match named {
            Child::Folder(next) => Place::Folder(next),
            Child::Entry(entry) => match listing.stands(entry) {
                Stands::File => Place::File(entry),
                Stands::Nested => return Err(NotThrough::Outside),
                Stands::Link(_) => match self.known.get(entry) {
                    Some(Known::Led(led)) => (*led)?,
                    Some(Known::Reading) => return Err(NotThrough::Loop),
                    Some(Known::Unread) | None => {
                        return self.starts(listing, entry, reading, place);
                    }
                },
            },
        };
        Ok(())
    }
}
