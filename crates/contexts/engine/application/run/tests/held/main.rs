// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a run holds of its files' bytes while it reads their facts, in a
//! binary of its own: the allocator of a binary counts for its whole
//! process, so the one test that reads that count shares its process with
//! no other.

mod bytes;
