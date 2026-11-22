// SPDX-License-Identifier: MIT OR Apache-2.0
//! Known findings and the two trailers: `known.toml` only shrinks, and a
//! change that grows it, or removes, skips or loosens a test, names what it
//! admits.
//!
//! | Id | Lint |
//! |---|---|
//! | `[known]` | the list reads, holds only lints whose entries a stage can judge, and each entry still produces its finding |
//! | `KNOWN-001` | an entry the base lacks, or a size raised above the base's, has a `Known-Finding` trailer that names it |
//! | `TEST-016` | a test the change removes, skips or loosens has a `Test-Change` trailer that names it |
//!
//! Three things keep the list shrinking. A listed key is not reported, and a
//! listed key that no longer produces its finding is itself a finding: both
//! are held inside the stage that produces the lint ([`listed::listed`]). An
//! added key, or a raised size, is `KNOWN-001` ([`growth`]). Both trailers
//! are read by git's own parser over the commits of the branch ([`branch`]).
//!
//! The stage, [`Known`], judges a change against its base, so it reads the
//! change through [`Context::against`](crate::context::Context::against):
//! under `verify --all` that is still the change read against the base, and
//! the stage judges it as on any other run. Whether it runs is decided by
//! the changed set itself: a run over the whole workspace always judges the
//! list's form.
//!
//! What the stage cannot know, it says in its note. Outside a git repository,
//! where the changed set is unknown, it judges the list's form alone: no entry
//! is compared with a base, and no test. On a base of `HEAD` the branch holds
//! no commit of its own, so the change is the uncommitted work, and no trailer
//! is read. In a repository with no commit every entry counts as added, and
//! no trailer can admit one. A shallow history is read as git holds it: a
//! commit cut from it is not read, so its trailers admit nothing.

pub mod branch;
pub mod declared;
pub mod facts;
pub mod growth;
pub mod list;
pub mod listed;
pub mod reader;
mod stage;
pub mod weakened;

pub use stage::Known;
