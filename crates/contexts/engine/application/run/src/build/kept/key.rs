// SPDX-License-Identifier: MIT OR Apache-2.0
//! The key that a run keeps its graph under: the context, every input of linking that is not the tree, and what the tree holds, every entry and the content id of each file whose bytes linking reads.

use std::collections::BTreeMap;

use facts::{ContentId, Extractor};
use graph::{LINKER, LazyMode};
use ports::{Entry, GraphKey, Stands, Tree, TreePath};

use super::bytes::Writer;
use super::record::{Record, Row};

/// Each path whose bytes linking reads, with the content id of its bytes, in the order of the paths.
pub(crate) type Contents<'t> = Vec<(&'t TreePath, [u8; 32])>;

/// The lazy mode that a run links under.
pub(crate) const LAZY: LazyMode = LazyMode::Normal;

/// Returns the key's context for a graph linked from the facts of `extractor`, with the readings of the reader numbered `reader`, under the roots `given`: the extractor, and the digest of the versions of the snapshot's layout and of the facts' codec, linking's number, the extractor's and the reader's, the lazy mode, and the roots given in their order.
pub(crate) fn context(extractor: Extractor, reader: u32, given: &[String]) -> GraphKey {
    let mut material = Writer::default();
    material.run(b"ordy graph");
    for version in [graph::VERSION, facts::VERSION] {
        material.u32(version.major);
        material.u32(version.minor);
    }
    material.u32(LINKER);
    material.u32(extractor.number());
    material.u32(reader);
    material.bytes.push(match LAZY {
        LazyMode::Normal => 0,
        LazyMode::All => 1,
    });
    material.count(given.len());
    for root in given {
        material.run(root.as_bytes());
    }
    GraphKey {
        extractor,
        context: ContentId::of(&material.bytes),
    }
}

/// Returns the key of a graph kept under `context` for a tree that lists `entries`, in their order, and whose files that linking reads hold the bytes of the content ids `contents`, in the order of their paths: the digest of the context, of each entry's path and what stands there, a link with its target, and of each path with its content id.
pub(crate) fn key(
    context: &GraphKey,
    entries: &[Entry],
    contents: &[(&TreePath, [u8; 32])],
) -> [u8; 32] {
    let mut material = Writer::default();
    material
        .bytes
        .reserve(entries.len() * 64 + contents.len() * 96);
    material.bytes.extend(context.context.bytes());
    material.count(entries.len());
    for entry in entries {
        material.run(entry.path.as_bytes());
        match &entry.stands {
            Stands::File => material.bytes.push(0),
            Stands::Link(target) => {
                material.bytes.push(1);
                material.run(target);
            }
            Stands::Nested => material.bytes.push(2),
        }
    }
    material.count(contents.len());
    for (path, content) in contents {
        material.run(path.as_bytes());
        material.bytes.extend(content);
    }
    *ContentId::of(&material.bytes).bytes()
}

/// Returns the content id of the bytes of each of `needed`, in their order, as the tree `tree` holds them now, with how many files were read for it: a path whose row in `record` holds the stamp that the tree gives it, settled between the start of the run that kept the record and `now`, as the stamp says, is not read; any other is read and its bytes hashed. None where a file's bytes cannot be read.
pub(crate) fn contents<'t>(
    tree: &impl Tree,
    record: &Record,
    needed: &[&'t TreePath],
    now: i128,
) -> Option<(Contents<'t>, usize)> {
    let mut read = 0;
    let contents = needed
        .iter()
        .map(|path| {
            let stamp = tree.stamp(path);
            let kept = record.row(path.as_bytes()).filter(|row| {
                row.stamp.is_some()
                    && row.stamp == stamp
                    && stamp.is_some_and(|stamp| stamp.settled(record.begun, now))
            });
            if let Some(row) = kept {
                return Some((*path, row.content));
            }
            read += 1;
            let bytes = tree.bytes(path).ok()?;
            Some((*path, *ContentId::of(&bytes).bytes()))
        })
        .collect::<Option<Vec<_>>>()?;
    Some((contents, read))
}

/// Returns the table of `needed`, in their order: each path with the content id that `contents` gives it and the stamp that `tree` gives it; none where `contents` gives a path none.
pub(crate) fn table(
    tree: &impl Tree,
    needed: &[&TreePath],
    contents: &BTreeMap<&TreePath, [u8; 32]>,
) -> Option<Vec<Row>> {
    needed
        .iter()
        .map(|path| {
            Some(Row {
                path: path.as_bytes().to_vec(),
                content: *contents.get(path)?,
                stamp: tree.stamp(path),
            })
        })
        .collect()
}
