// SPDX-License-Identifier: MIT OR Apache-2.0
//! The memory of a tree's folders, kept between runs: what each folder
//! listed, with what stands at each name and the folder's own stamp, taken
//! before it was read, and when the run that kept it began.
//!
//! A run that is given the memory looks at each folder that it holds, one
//! `lstat` each, and takes from it each folder whose stamp is the one kept
//! and settled, as `Stamp::settled` says, against the start of the run
//! that kept it and of this one; every other folder is read as a tree with
//! no memory reads it, and the listing is derived anew over both. A folder
//! that lists a `.git`, in any case, is read again at every run, so that a
//! nested repository is judged anew. A folder's stamp moves when a name in
//! it is added, removed or renamed, or another thing stands at a name, and
//! not when a file's bytes change nor when anything changes beneath it: a
//! folder beneath is judged by its own stamp.
//!
//! The memory is its major, four bytes; its seal, the first eight bytes of
//! the SHA-256 of the major and every byte after the seal, as `facts::seal`
//! makes it; and its body: the start of the run that kept it, in
//! nanoseconds since the Unix epoch; the count of its folders; and each
//! folder in the order of their paths, its path, its stamp as
//! `Stamp::encode` writes it, the name of its own exclude rules where it
//! lists one, and its names in their order, each with what stands there.
//! Every number is little-endian, each count and each run of bytes eight
//! bytes long before what it counts. Bytes of another major, that do not
//! hold their seal, or that do not end where the body does, are no memory,
//! and a tree given them reads every folder. On a system other than Unix
//! no memory is kept or taken: the time of a file's creation stands there
//! for the time its record changed, which a time set back would hide.

use std::collections::BTreeMap;

use ports::Stamp;

use super::{Disk, Listed, What, looked, stamped};
use crate::tree::fold::OWN;

/// The major of the memories that this build writes and reads.
const MAJOR: u32 = 1;

/// How many bytes of the SHA-256 seal a memory.
const SEAL: usize = 8;

/// Holds one folder of a memory: its path, its stamp, the name of its own
/// exclude rules and its names, each with what stands there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Folder {
    /// Its path from the top, the top's own under no bytes.
    pub(super) path: Vec<u8>,
    /// Its own stamp, taken before it was read.
    pub(super) stamp: Stamp,
    /// The one of its names that git opens as its exclude rules.
    pub(super) rules: Option<Vec<u8>>,
    /// Its names, each with what stands there.
    pub(super) names: BTreeMap<Vec<u8>, What>,
}

/// Returns the byte that stands for `what` in a memory: none for what no
/// folder's read gives.
const fn kind(what: What) -> Option<u8> {
    match what {
        What::File => Some(0),
        What::Link => Some(1),
        What::Folder => Some(2),
        What::Other => Some(3),
        What::LinkText | What::Nested => None,
    }
}

/// Returns what the byte `byte` stands for in a memory.
const fn what(byte: u8) -> Option<What> {
    match byte {
        0 => Some(What::File),
        1 => Some(What::Link),
        2 => Some(What::Folder),
        3 => Some(What::Other),
        _ => None,
    }
}

/// Returns the bytes of the memory of `folders`, kept by a run that began
/// at `begun`.
pub(super) fn encoded(begun: i128, folders: &[Folder]) -> Vec<u8> {
    let mut body = Vec::new();
    let count = |body: &mut Vec<u8>, count: usize| {
        body.extend(u64::try_from(count).unwrap_or(u64::MAX).to_le_bytes());
    };
    let run = |body: &mut Vec<u8>, bytes: &[u8]| {
        count(body, bytes.len());
        body.extend(bytes);
    };
    body.extend(begun.to_le_bytes());
    count(&mut body, folders.len());
    for folder in folders {
        run(&mut body, &folder.path);
        body.extend(folder.stamp.encode());
        match &folder.rules {
            Some(rules) => {
                body.push(1);
                run(&mut body, rules);
            }
            None => body.push(0),
        }
        let names: Vec<(&Vec<u8>, u8)> = folder
            .names
            .iter()
            .filter_map(|(name, what)| Some((name, kind(*what)?)))
            .collect();
        count(&mut body, names.len());
        for (name, kind) in names {
            body.push(kind);
            run(&mut body, name);
        }
    }
    let major = MAJOR.to_le_bytes();
    let mut bytes = major.to_vec();
    bytes.extend(facts::seal(&[&major, &body]));
    bytes.extend(body);
    bytes
}

/// Reads a memory's bytes from the front.
struct Cursor<'b> {
    /// What is left to read.
    bytes: &'b [u8],
}

impl<'b> Cursor<'b> {
    /// Returns the next `length` bytes, or none past the end.
    fn taken(&mut self, length: usize) -> Option<&'b [u8]> {
        let (head, rest) = self.bytes.split_at_checked(length)?;
        self.bytes = rest;
        Some(head)
    }

    /// Returns the next count, or none past the end.
    fn count(&mut self) -> Option<usize> {
        let count = u64::from_le_bytes(self.taken(8)?.try_into().ok()?);
        let count = usize::try_from(count).ok()?;
        // No count is larger than what is left to read, so that a damaged
        // count asks for nothing it cannot hold.
        (count <= self.bytes.len()).then_some(count)
    }

    /// Returns the next run of bytes, after its length.
    fn run(&mut self) -> Option<Vec<u8>> {
        let length = self.count()?;
        self.taken(length).map(<[u8]>::to_vec)
    }
}

/// Returns the start of the run that kept the memory that `bytes` hold,
/// and its folders: none where they hold none.
pub(super) fn decoded(bytes: &[u8]) -> Option<(i128, Vec<Folder>)> {
    let major = bytes.get(..4)?;
    let (seal, body) = (bytes.get(4..4 + SEAL)?, bytes.get(4 + SEAL..)?);
    if major != MAJOR.to_le_bytes() || seal != facts::seal(&[major, body]) {
        return None;
    }
    let mut at = Cursor { bytes: body };
    let begun = i128::from_le_bytes(at.taken(16)?.try_into().ok()?);
    let count = at.count()?;
    let mut folders = Vec::new();
    for _ in 0..count {
        let path = at.run()?;
        let stamp = Stamp::decode(at.taken(Stamp::ENCODED)?.try_into().ok()?);
        let rules = match at.taken(1)? {
            [0] => None,
            [1] => Some(at.run()?),
            _ => return None,
        };
        let mut names = BTreeMap::new();
        for _ in 0..at.count()? {
            let what = what(*at.taken(1)?.first()?)?;
            names.insert(at.run()?, what);
        }
        folders.push(Folder {
            path,
            stamp,
            rules,
            names,
        });
    }
    at.bytes.is_empty().then_some((begun, folders))
}

impl Disk {
    /// Takes `memory`, the bytes of a memory that an earlier run of the
    /// tree's place kept, for a run that began at `begun`: each folder that
    /// it holds whose stamp is the one kept, and settled, and that lists no
    /// `.git`, is taken as listed; every other is read when it is reached.
    /// Bytes that hold no memory are taken as no memory.
    pub(in crate::tree) fn recall(&mut self, memory: &[u8], begun: i128) {
        if cfg!(not(unix)) {
            return;
        }
        let Some((kept, folders)) = decoded(memory) else {
            return;
        };
        let mut stamps = BTreeMap::new();
        for folder in folders {
            stamps.insert(folder.path.clone(), folder.stamp);
            if folder
                .names
                .keys()
                .any(|name| name.eq_ignore_ascii_case(OWN))
            {
                continue;
            }
            let place = match gix::path::from_byte_slice(&folder.path) {
                Ok(_) if folder.path.is_empty() => self.top.clone(),
                Ok(named) => self.top.join(named),
                Err(_) => continue,
            };
            let Ok(Some(metadata)) = looked(&place, &folder.path) else {
                continue;
            };
            let now = stamped(&metadata);
            if !metadata.is_dir() || now != folder.stamp || !now.settled(kept, begun) {
                continue;
            }
            let listed = Listed {
                names: folder.names,
                repository: false,
                rules: folder.rules,
                stamp: Some(now),
                recalled: true,
            };
            self.listed.insert(folder.path, listed);
        }
        self.kept = Some((kept, stamps));
    }

    /// Returns the bytes of the memory of every folder that this tree
    /// listed or took, kept by a run that began at `begun`: none where no
    /// folder was read anew save one read again with the stamp and the
    /// settling that the memory given held for it, so that an unchanged
    /// tree writes nothing; and none on a system other than Unix.
    pub(in crate::tree) fn memory(&self, begun: i128) -> Option<Vec<u8>> {
        if cfg!(not(unix)) {
            return None;
        }
        let again = |path: &Vec<u8>, listed: &Listed| {
            self.kept.as_ref().is_some_and(|(kept, stamps)| {
                stamps.get(path).is_some_and(|stamp| {
                    listed.stamp == Some(*stamp) && stamp.settled(*kept, begun)
                })
            })
        };
        let anew = self
            .listed
            .iter()
            .any(|(path, listed)| !listed.recalled && !again(path, listed));
        if !anew {
            return None;
        }
        let folders: Vec<Folder> = self
            .listed
            .iter()
            .filter_map(|(path, listed)| {
                Some(Folder {
                    path: path.clone(),
                    stamp: listed.stamp?,
                    rules: listed.rules.clone(),
                    names: listed.names.clone(),
                })
            })
            .collect();
        Some(encoded(begun, &folders))
    }

    /// Returns what stands at `name` in the folder whose path is `folder`,
    /// where that folder was taken from a memory: none where it was read,
    /// or lists no such name.
    pub(in crate::tree) fn recalled(&self, folder: &[u8], name: &[u8]) -> Option<What> {
        let listed = self.listed.get(folder)?;
        if !listed.recalled {
            return None;
        }
        listed.names.get(name).copied()
    }
}
