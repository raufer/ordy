// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the codec, a file for each behaviour: the bytes written out
//! by hand, of minor 0 and of what minor 1, minor 2, minor 3 and minor 4 append, the index of every
//! alternative, the versions, the law that
//! facts are pure, and its seeded fuzz with the census of what it drew,
//! with the files and the random facts that they read, and the facts of a
//! file whose text was not read.

mod alternatives;
mod appended;
mod catching;
mod census;
mod conftest;
mod folded;
mod fuzz;
mod golden;
mod guarded;
mod plugin;
mod purity;
mod random;
mod silenced;
mod versions;
