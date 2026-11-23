// SPDX-License-Identifier: MIT OR Apache-2.0
//! The seal that the bytes of facts carry of themselves, so that damaged
//! bytes are refused and never read as other facts.

use sha2::{Digest, Sha256};

/// How many bytes of the digest a seal keeps: 8.
///
/// Of all the ways that bytes can be damaged, one in 2⁶⁴ keeps their seal,
/// and 8 bytes are a few in a hundred of the facts of a file.
pub(super) const SEAL: usize = 8;

/// Returns the seal of `parts`: the first 8 bytes of the SHA-256 of the
/// runs of bytes one after the other, in their order, as of one run, with
/// no copy made of them.
///
/// A seal finds damage, not forgery: bytes that do not hold their seal were
/// damaged, and whatever can write a store can write a seal too, so it
/// proves nothing of who wrote them. The codec seals the bytes of facts
/// with it, over the bytes of its version and then every byte after the
/// seal, a later minor's appended values among them; a crate that keeps
/// other bytes seals them the same way.
///
/// # Examples
///
/// ```
/// use importa_facts::seal;
///
/// let whole = seal(&[b"abc"]);
///
/// assert_eq!(whole, [0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea]);
/// assert_eq!(seal(&[b"a", b"bc"]), whole);
/// ```
#[must_use]
pub fn seal(parts: &[&[u8]]) -> [u8; SEAL] {
    let mut hasher = Sha256::new();
    for part in parts {
        hasher.update(part);
    }
    let mut seal = [0; SEAL];
    for (byte, digested) in seal.iter_mut().zip(hasher.finalize()) {
        *byte = digested;
    }
    seal
}
