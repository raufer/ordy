// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stages `sizes` and `inheritance` and the time allowance, over the
//! fake machine: each lint with a stand-in workspace that must fail, and the
//! controls that must pass. A case under `cases/rules/` holds what cargo
//! printed in the stand-in, what `verify` printed there, and the files that
//! the stages read; the fake machine answers with them, and the run must
//! print what the real one printed. A case of the stage `tracked` holds what
//! git answered a run in a scratch repository, in the form of `cases/known/`.
//! The case of the tests that nextest ended holds the report that nextest
//! wrote, and its test states what `verify` prints of it.

mod forgetful;
mod inheritance;
mod recorded;
mod sizes;
mod time;
mod tracked;
