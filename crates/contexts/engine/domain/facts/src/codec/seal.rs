// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seal that the bytes of facts carry of themselves, so that damaged
//! bytes are refused and never read as other facts.

use sha2::{Digest, Sha256};

/// How many bytes of the digest the seal keeps: 8.
///
/// The seal finds damage, not forgery: whatever can write a store can write
/// a seal too, and the content id that keys the facts is a whole SHA-256
/// already. Of all the ways that bytes can be damaged, one in 2⁶⁴ keeps
/// their seal, and 8 bytes are a few in a hundred of the facts of a file.
pub(super) const SEAL: usize = 8;

/// Returns the seal of the bytes of facts: the first [`SEAL`] bytes of the
/// SHA-256 of `version`, the bytes of the codec's version, then `after`,
/// every byte after the seal, a later minor's appended values among them.
pub(super) fn seal(version: &[u8], after: &[u8]) -> [u8; SEAL] {
    let digest = Sha256::new()
        .chain_update(version)
        .chain_update(after)
        .finalize();
    let mut seal = [0; SEAL];
    for (byte, digested) in seal.iter_mut().zip(digest) {
        *byte = digested;
    }
    seal
}
