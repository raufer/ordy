// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor's fuzz, seeded: no input makes it panic, every input is
//! answered with facts that encode and read back, and the same input is
//! answered the same twice. The seeds are fixed, so a failure repeats, and
//! each test counts what its inputs were read as, so that inputs that stop
//! reaching the parser, or its walk, are red. `drawn.rs` draws each seed's
//! inputs whole, in their order; a seed whose inputs take long to read is
//! read in parts, a test for each, and a test holds that the parts cover
//! the inputs.

mod broken;
mod bytes;
mod drawn;
mod mutations;
mod pieces;
