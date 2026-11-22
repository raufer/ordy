// SPDX-License-Identifier: MIT OR Apache-2.0
//! The specification's cases, `docs/spec/cases/`: each case's first layer judged on the reference model, each command line of its second layer handed through bash and zsh to the stand-in program `words`, and the runner held like a guard.
//!
//! `canonical.rs` reads the cases themselves, as committed, when it runs;
//! every other test reads a case written in its own file. `case.rs` checks
//! one case whole; `first/` reads and judges its first layer, and
//! `second.rs` reads its second and runs each line under each shell.
//! `planted/` plants a fault of each kind that the runner must report, and
//! an implementation of the pages that is wrong for a case.

mod canonical;
mod case;
mod first;
mod planted;
mod second;
