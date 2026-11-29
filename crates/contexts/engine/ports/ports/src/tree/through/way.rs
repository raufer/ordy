// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a link leads, read from its target and the tree's entries alone
//! (1.33 to 1.44 of `docs/spec/graph.md`).

use std::collections::BTreeMap;

use super::NotThrough;
use super::listing::{Listing, above};
use crate::tree::entry::Stands;

/// Names a place inside a tree at which a link's way ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place<'tree> {
    /// A folder, by its path; the top's is empty.
    Folder(&'tree [u8]),
    /// A file of the tree, by its path.
    File(&'tree [u8]),
}

/// One step of the ways that are being read.
enum Step<'tree> {
    /// A part of a target, still to read.
    Part(&'tree [u8]),
    /// The end of the target of the link at this path.
    End(&'tree [u8]),
}

/// Holds where each link read so far leads, each read once.
#[derive(Default)]
pub(super) struct Ways<'tree> {
    /// Where each link leads, by its path; nothing while its way is being
    /// read.
    known: BTreeMap<&'tree [u8], Option<Result<Place<'tree>, NotThrough>>>,
}

impl<'tree> Ways<'tree> {
    /// Returns where the link at `link` of `listing` leads, or why it
    /// leads nowhere inside the tree. A path at which no link stands
    /// leads to nothing.
    ///
    /// The way is read with no recursion, so that a chain of links of any
    /// length is read: the parts still to read stand in one list, a link
    /// met on the way putting its own target's before the rest.
    pub(super) fn leads(
        &mut self,
        listing: &Listing<'tree>,
        link: &'tree [u8],
    ) -> Result<Place<'tree>, NotThrough> {
        if let Some(Some(known)) = self.known.get(link) {
            return *known;
        }
        let mut steps = Vec::new();
        let mut place = Place::Folder(above(link));
        let mut met = self.meets(listing, link, &mut steps);
        while met.is_ok() {
            let Some(step) = steps.pop() else { break };
            met = match (step, place) {
                (Step::End(read), _) => {
                    self.known.insert(read, Some(Ok(place)));
                    Ok(())
                }
                (Step::Part(_), Place::File(_)) => Err(NotThrough::Nothing),
                (Step::Part(part), Place::Folder(folder)) => {
                    self.steps_on(listing, (folder, part), &mut place, &mut steps)
                }
            };
        }
        if let Err(why) = met {
            // Each link whose target is still being read is on the way
            // that failed: it leads as the failure says.
            for step in steps {
                if let Step::End(read) = step {
                    self.known.insert(read, Some(Err(why)));
                }
            }
            return Err(why);
        }
        Ok(place)
    }

    /// Starts on the target of the link at `link`: its parts are put
    /// before the steps still to read, with its end after them.
    fn meets(
        &mut self,
        listing: &Listing<'tree>,
        link: &'tree [u8],
        steps: &mut Vec<Step<'tree>>,
    ) -> Result<(), NotThrough> {
        let Some((_, Stands::Link(target))) = listing.at(link) else {
            return Err(NotThrough::Nothing);
        };
        steps.push(Step::End(link));
        if target.is_empty() {
            return Err(NotThrough::Nothing);
        }
        if target.starts_with(b"/") {
            return Err(NotThrough::Outside);
        }
        self.known.insert(link, None);
        steps.extend(target.rsplit(|byte| *byte == b'/').map(Step::Part));
        Ok(())
    }

    /// Reads the part `part` in the folder `folder`, and moves `place` to
    /// what it names; a link met there is started on, from that folder.
    fn steps_on(
        &mut self,
        listing: &Listing<'tree>,
        (folder, part): (&'tree [u8], &'tree [u8]),
        place: &mut Place<'tree>,
        steps: &mut Vec<Step<'tree>>,
    ) -> Result<(), NotThrough> {
        let named = match part {
            b"" | b"." => return Ok(()),
            b".." if folder.is_empty() => return Err(NotThrough::Outside),
            b".." => {
                *place = Place::Folder(above(folder));
                return Ok(());
            }
            name if folder.is_empty() => name.to_vec(),
            name => [folder, b"/", name].concat(),
        };
        *place = match listing.at(&named) {
            Some((path, Stands::File)) => Place::File(path),
            Some((_, Stands::Nested)) => return Err(NotThrough::Outside),
            Some((path, Stands::Link(_))) => match self.known.get(path) {
                Some(Some(known)) => (*known)?,
                Some(None) => return Err(NotThrough::Loop),
                None => return self.meets(listing, path, steps),
            },
            None => Place::Folder(listing.folder(&named).ok_or(NotThrough::Nothing)?),
        };
        Ok(())
    }
}
