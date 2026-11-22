// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask release`, `CHANGE-003` and `CHANGE-004` over the fake
//! machine.
//!
//! `cases.rs` replays the cases recorded on one scratch git repository, a
//! copy of this tree less the row of the Python package, on which the real
//! command made a first release, was run again, then made a patch and a
//! minor, and was refused a number used twice; and on which the stage read
//! the first release as a change, the released tree as it was left, and a
//! release rewritten after it. A case of the command holds what the run
//! printed, what git and the two lock programs answered it, the files that
//! it read, and, after a section `did`, each file that it wrote and each
//! that it removed. What `cargo metadata` printed is not recorded:
//! [`machine::described`] answers.
//!
//! What no recorded run reaches is on machines built by hand: in
//! `built.rs`, what a release writes and where; in `refused.rs`, what the
//! command refuses before it writes, and what a step that fails says; in
//! `held.rs`, the two lints in the stage; in `generated.rs`, the page as
//! `cargo xtask gen` writes it. `numbers.rs` holds the tree's own manifests
//! to the numbering that `docs/versioning.md` states.

mod built;
mod cases;
mod generated;
mod held;
mod machine;
mod numbers;
mod refused;
mod released;
mod stand_in;
