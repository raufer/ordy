// SPDX-License-Identifier: MIT OR Apache-2.0
//! The lints that read the source's syntax: `TEST-017` and `TEST-005` over
//! two samples that the real ast-grep read with the stage's own rules
//! (`cases/source/samples.txt`), and what the stage `source` reads and
//! starts, on the fake machine.

mod samples;
mod stage;
