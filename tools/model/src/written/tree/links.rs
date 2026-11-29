// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's entries with its links read through: where each link leads, read from the entries alone, what stands at each path, and each link left out with why (1.33 to 1.57 of `docs/spec/graph.md`).

use super::{Entry, Stands};
use crate::written::TOP;

/// The least that the bound is: the paths that links may add to a tree that
/// lists fewer entries (1.53).
const LEAST: usize = 10_000;

/// Why a link is not read through (1.56).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum NotThrough {
    /// It leads outside the tree (1.37 to 1.39, 1.44).
    Outside,
    /// It leads to nothing (1.40 to 1.42, 1.44).
    Nothing,
    /// It is a loop (1.43, 1.44, 1.48, 1.49).
    Loop,
    /// It is past the bound (1.54, 1.55).
    Bound,
}

/// A tree with its links read through (1.45 to 1.57).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Through {
    /// Each file that stands, at its own path or at a link's, in the order
    /// of the paths: the path, and the path of the file whose bytes it
    /// holds, which is its own for a file that the tree lists (1.51).
    pub files: Vec<(Vec<u8>, Vec<u8>)>,
    /// Each nested tree, at its own path or under a link read through.
    pub nested: Vec<Vec<u8>>,
    /// Each link that is not read through, at each path at which it
    /// stands, with why (1.56).
    pub left_out: Vec<(Vec<u8>, NotThrough)>,
    /// Whether the tree is read whole: no link is past the bound (1.57).
    pub whole: bool,
}

impl Through {
    /// Returns the folders that are projects (1.15), in the order of their
    /// paths: the top, as [`TOP`], and each folder in which the tree itself
    /// lists a `pyproject.toml`. One that stands at a link's path makes no
    /// project (1.52).
    #[must_use]
    pub fn projects(&self) -> Vec<Vec<u8>> {
        let mut folders = vec![TOP.as_bytes().to_vec()];
        for (path, of) in &self.files {
            let (folder, name) = parted(path);
            if path == of && name == b"pyproject.toml" && !folder.is_empty() {
                folders.push(folder.to_vec());
            }
        }
        folders.sort();
        folders
    }
}

/// A place inside a tree that a link's way reaches (1.36).
#[derive(Clone, Debug, PartialEq, Eq)]
enum Place {
    /// A folder, by its path; the top's is empty.
    Folder(Vec<u8>),
    /// A file of the tree, by its path.
    File(Vec<u8>),
}

/// Returns `path` as the folder in which it stands, the top's path being
/// empty, and its own name.
fn parted(path: &[u8]) -> (&[u8], &[u8]) {
    let mut parts = path.rsplitn(2, |byte| *byte == b'/');
    let name = parts.next().unwrap_or(path);
    (parts.next().unwrap_or_default(), name)
}

/// Returns the path of `name` in `folder`.
fn joined(folder: &[u8], name: &[u8]) -> Vec<u8> {
    if folder.is_empty() {
        name.to_vec()
    } else {
        [folder, b"/", name].concat()
    }
}

/// Returns the path of `path` from `folder`, where it stands under it.
fn under<'path>(folder: &[u8], path: &'path [u8]) -> Option<&'path [u8]> {
    if folder.is_empty() {
        return Some(path);
    }
    path.strip_prefix(folder)?.strip_prefix(b"/")
}

/// Returns what stands at `place` of `entries`.
fn stands<'tree>(entries: &'tree [Entry], place: &[u8]) -> Option<&'tree Stands> {
    let found = entries.iter().find(|entry| entry.path == place);
    found.map(|entry| &entry.stands)
}

/// Returns whether `place` is a folder of `entries`: the top, or a place
/// under which an entry stands (1.36).
fn is_folder(entries: &[Entry], place: &[u8]) -> bool {
    let holds = |entry: &Entry| under(place, &entry.path).is_some();
    place.is_empty() || entries.iter().any(holds)
}

/// Returns where the link at `link` of `entries` leads by its `target`,
/// read from the folder in which it stands (1.34 to 1.44); `reading` are
/// the links whose ways are being read, this one's on the way to them.
fn leads(
    entries: &[Entry],
    link: &[u8],
    target: &[u8],
    reading: &mut Vec<Vec<u8>>,
) -> Result<Place, NotThrough> {
    if target.is_empty() {
        return Err(NotThrough::Nothing);
    }
    if target.starts_with(b"/") {
        return Err(NotThrough::Outside);
    }
    if reading.iter().any(|read| read == link) {
        return Err(NotThrough::Loop);
    }
    reading.push(link.to_vec());
    let mut place = Place::Folder(parted(link).0.to_vec());
    for part in target.split(|byte| *byte == b'/') {
        let Place::Folder(folder) = &place else {
            return Err(NotThrough::Nothing);
        };
        place = match part {
            b"" | b"." => continue,
            b".." if folder.is_empty() => return Err(NotThrough::Outside),
            b".." => Place::Folder(parted(folder).0.to_vec()),
            name => {
                let at = joined(folder, name);
                match stands(entries, &at) {
                    Some(Stands::File) => Place::File(at),
                    Some(Stands::Nested) => return Err(NotThrough::Outside),
                    Some(Stands::Link(next)) => leads(entries, &at, next, reading)?,
                    None if is_folder(entries, &at) => Place::Folder(at),
                    None => return Err(NotThrough::Nothing),
                }
            }
        };
    }
    reading.pop();
    Ok(place)
}

/// Returns whether a link to `folder` is a loop where the links on the way
/// to it, itself among them, stand in the folders `stood`: the folder is
/// one of those, or a folder above one (1.48, 1.49).
fn is_loop(folder: &[u8], stood: &[Vec<u8>]) -> bool {
    let open = |held: &Vec<u8>| held == folder || under(folder, held).is_some();
    stood.iter().any(open)
}

/// Puts into `read` what stands under `folder` at the same paths under
/// `at`, the path of a link that leads to it and is read through
/// (1.46, 1.47, 1.49); `stood` are the folders of the links read through
/// on the way. Each entry met is one path more in `added` (1.53). Returns
/// whether those are `room` at most.
fn stands_under(
    entries: &[Entry],
    (at, folder): (&[u8], &[u8]),
    stood: &[Vec<u8>],
    (room, added): (usize, &mut usize),
    read: &mut Through,
) -> bool {
    for entry in entries {
        let Some(rest) = under(folder, &entry.path) else {
            continue;
        };
        *added += 1;
        if *added > room {
            return false;
        }
        let here = joined(at, rest);
        match &entry.stands {
            Stands::File => read.files.push((here, entry.path.clone())),
            Stands::Nested => read.nested.push(here),
            Stands::Link(target) => match leads(entries, &entry.path, target, &mut Vec::new()) {
                Err(why) => read.left_out.push((here, why)),
                Ok(Place::File(of)) => read.files.push((here, of)),
                Ok(Place::Folder(next)) => {
                    let mut stood = stood.to_vec();
                    stood.push(parted(&entry.path).0.to_vec());
                    if is_loop(&next, &stood) {
                        read.left_out.push((here, NotThrough::Loop));
                    } else if !stands_under(entries, (&here, &next), &stood, (room, added), read) {
                        return false;
                    }
                }
            },
        }
    }
    true
}

/// Returns `entries` with their links read through: each file and each
/// nested tree that stands, at its own path and at each path that a link
/// read through gives it (1.45 to 1.47), and each link that is not read
/// through, with why (1.56), the links to folders taken in the order of
/// their paths and held to the bound (1.53 to 1.55, 1.57).
#[must_use]
pub fn through(entries: &[Entry]) -> Through {
    let mut sorted: Vec<&Entry> = entries.iter().collect();
    sorted.sort();
    let bound = entries.len().max(LEAST);
    let mut read = Through {
        whole: true,
        ..Through::default()
    };
    let mut added = 0;
    for Entry { path, stands } in sorted {
        let target = match stands {
            Stands::File => {
                read.files.push((path.clone(), path.clone()));
                continue;
            }
            Stands::Nested => {
                read.nested.push(path.clone());
                continue;
            }
            Stands::Link(target) => target,
        };
        let stood = [parted(path).0.to_vec()];
        match leads(entries, path, target, &mut Vec::new()) {
            Err(why) => read.left_out.push((path.clone(), why)),
            Ok(Place::File(of)) => read.files.push((path.clone(), of)),
            Ok(Place::Folder(folder)) if is_loop(&folder, &stood) => {
                read.left_out.push((path.clone(), NotThrough::Loop));
            }
            Ok(Place::Folder(_)) if !read.whole => {
                read.left_out.push((path.clone(), NotThrough::Bound));
            }
            Ok(Place::Folder(folder)) => {
                let (mut beneath, mut more) = (Through::default(), 0);
                let room = (bound - added, &mut more);
                if stands_under(entries, (path, &folder), &stood, room, &mut beneath) {
                    added += more;
                    read.files.append(&mut beneath.files);
                    read.nested.append(&mut beneath.nested);
                    read.left_out.append(&mut beneath.left_out);
                } else {
                    read.whole = false;
                    read.left_out.push((path.clone(), NotThrough::Bound));
                }
            }
        }
    }
    read.files.sort();
    read.nested.sort();
    read.left_out.sort();
    read
}
