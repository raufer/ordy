// SPDX-License-Identifier: MIT OR Apache-2.0
//! The upstream lint, `UPSTREAM-001`: holds the ledger, the copies and their
//! pins to each other and to the base of a change.
//!
//! A copy is a folder of `upstream/`: another project's published tests, as
//! the commit of its `PIN.toml` holds them ([`pin`]). The ledger is
//! `upstream/ledger.toml`, one row for each test function of the copies
//! ([`ledger`]). The test functions are read by syntax ([`reader`]), in each
//! file of a copy named `test_*.py` or `*_test.py`. The lint holds that:
//!
//! - every test function of a copy has a row, and every row names a test
//!   function that its copy holds ([`judge::accounted`]);
//! - a row that is `covered` names a test that this repository holds, in a
//!   Rust or a Python file outside `upstream/` ([`judge::covering`],
//!   [`judge::covered`]);
//! - each copy has a pin that reads, and holds no file that its pin leaves
//!   out;
//! - against the base, no row goes back to `not yet covered`, no row is
//!   removed while its copy holds its test, the rows of a copy that are not
//!   yet covered rise only in a change that moves the copy, and no file of a
//!   copy changes in a change that does not ([`base`]). A copy moves when
//!   the `commit` of its pin differs from the base's; a pin that is touched
//!   and whose `commit` stands moves nothing, and admits one file in or out
//!   for each entry that its `omitted` loses or gains ([`moved`]).
//!
//! The base is the one that `verify` measures the change from, read through
//! [`Context::against`](crate::context::Context::against), so that the lint
//! judges the same under `--all`. Where no base is known, as outside a git
//! repository, the last of the four is not judged, and the stage's note
//! says so.
//!
//! Not judged: that a copy's files are byte for byte those of its pin's
//! commit, and that the `commit` is the one its `tag` names, which only the
//! upstream repository can say; a row's `reason`, which a person reads; and
//! whether a test that covers a row holds what the upstream test holds.

pub mod base;
pub mod judge;
pub mod ledger;
pub mod moved;
pub mod pin;
pub mod reader;
mod stage;

#[cfg(test)]
mod tests;

pub use stage::{FOLDER, Upstream, test_file, watched};
