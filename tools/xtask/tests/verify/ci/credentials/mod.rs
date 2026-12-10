// SPDX-License-Identifier: MIT OR Apache-2.0
//! The holder of credentials: a workflow held to admit no credential by its
//! own allow-lists (`hold.rs`), with the actions it may use and the one form
//! of `with` that each takes (`actions.rs`), and the one job that may
//! publish where the workflow has one, with what is held of it alone
//! (`publishing.rs`). Every workflow but the first
//! is held so, each by its own lists: `../release/credentials.rs` and
//! `../bench/credentials.rs`.

mod actions;
mod hold;
mod publishing;

pub(super) use actions::{ATTEST, CHECKOUT, DOWNLOAD, PUBLISH, UPLOAD};
pub(super) use hold::{Lists, reaching, unlisted};
pub(super) use publishing::Publishing;
