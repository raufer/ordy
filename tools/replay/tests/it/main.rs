// SPDX-License-Identifier: MIT OR Apache-2.0
//! The specification's cases, `docs/spec/cases/`: each case's first layer judged on the reference model, each command line of its second layer handed through bash and zsh to the stand-in program `words`, and the runner held like a guard.
//!
//! `canonical.rs` reads the cases and the pages of `docs/spec/` themselves,
//! as committed, when it runs; every other test reads a case written in its
//! own file. `case.rs` checks one case whole; `first/` reads and judges its
//! first layer, `second.rs` reads its second and runs each line under each
//! shell, and `pages.rs` reads the sections of the pages that a second layer
//! waits for. `programs.rs` holds the tool's two programs: the comparer,
//! which `cargo run -p replay` runs, and the stand-in.
//! `planted/` plants a fault of each sort that the runner must report, and
//! an implementation of the pages that is wrong for a case; `wrong.rs` holds
//! five implementations wrong in the edges that they follow or the files
//! that they judge, which the canonical cases catch.

mod canonical;
mod case;
mod first;
mod pages;
mod planted;
mod programs;
mod second;
mod wrong;
