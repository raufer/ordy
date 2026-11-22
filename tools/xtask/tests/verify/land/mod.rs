// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask land` on the fake machine: what `gh` and git answered for
//! real pull requests of this repository, recorded under `cases/land/`, and
//! answers made by hand from those, one changed at a time. `recorded.rs`
//! replays the recordings as they are; `reasons.rs`, `owners.rs`, `held.rs`
//! and `task.rs` hold each reason that keeps a pull request from landing; `landing.rs` holds
//! the merge, and what `land` does when a program fails; `apps.rs` that
//! the head's suites are asked of the check's own app alone; `checkout.rs`
//! holds that the judge is `main`'s; `needs.rs` holds `gh` to its least
//! version through `doctor`; `case.rs` holds the recordings, and the
//! machine that answers each command line of one.

mod apps;
mod case;
mod checkout;
mod held;
mod landing;
mod needs;
mod owners;
mod reasons;
mod recorded;
mod task;

pub(crate) use case::{
    CLOSED, CODEOWNERS, HEAD, MERGED, MESSAGE, OPEN_BEHIND, TIP, answering, assert_edited,
    assert_may_land, owning,
};
