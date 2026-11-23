// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seal that a snapshot carries of itself, so that damaged bytes are refused and never read as another graph.

use sha2::{Digest, Sha256};

/// How many bytes of the digest the seal keeps: 8.
///
/// The seal finds damage, not forgery: whatever can write a snapshot can
/// write its seal too. Of all the ways that bytes can be damaged, one in
/// 2⁶⁴ keeps their seal.
pub(crate) const SEAL: usize = 8;

/// Returns the seal of a snapshot: the first [`SEAL`] bytes of the SHA-256
/// of `before`, the signature and the version, then `after`, every byte
/// after the seal.
pub(crate) fn seal(before: &[u8], after: &[u8]) -> [u8; SEAL] {
    let digest = Sha256::new()
        .chain_update(before)
        .chain_update(after)
        .finalize();
    let mut seal = [0; SEAL];
    for (byte, digested) in seal.iter_mut().zip(digest) {
        *byte = digested;
    }
    seal
}
