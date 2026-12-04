// SPDX-License-Identifier: MIT OR Apache-2.0
//! A tree's graph on disk: the bytes that a run kept, under the context of
//! their key, in one file beside the tree's pack.
//!
//! The file is its major, four bytes; the context of the key that the
//! graph was kept under, 32 bytes; and the graph's bytes, to the file's
//! end, as the run gave them, with whatever seal the run puts in them.
//! Bytes of another major, or kept under another context, are no graph of
//! the key asked. The extractor of the key names the folder, as for the
//! pack.

use ports::GraphKey;

/// The major of the files of a graph that this build writes and reads.
const MAJOR: u32 = 1;

/// Where the graph's bytes start: after the major and the context.
const START: usize = 4 + 32;

/// Returns the bytes of the file that keeps `graph` under `key`.
pub(super) fn written(key: &GraphKey, graph: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(START + graph.len());
    bytes.extend(MAJOR.to_le_bytes());
    bytes.extend(key.context.bytes());
    bytes.extend(graph);
    bytes
}

/// Returns the graph that `bytes`, a file's, keep under `key`; none where
/// they are of another major, or kept under another context.
pub(super) fn read(mut bytes: Vec<u8>, key: &GraphKey) -> Option<Vec<u8>> {
    let major = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
    let context = bytes.get(4..START)?;
    if major != MAJOR || context != key.context.bytes() {
        return None;
    }
    Some(bytes.split_off(START))
}
