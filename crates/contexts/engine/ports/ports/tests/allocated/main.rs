// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the reading of a tree through its links allocates, in a binary of
//! its own: the allocator of a binary counts for its whole process, so
//! the one test that reads that count shares its process with no other.

mod reading;
