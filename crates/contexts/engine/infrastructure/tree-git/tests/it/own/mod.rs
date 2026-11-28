// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a repository's own folders that the library opens, and
//! how every repository is opened: `trust.rs` holds that what a
//! configuration states is honoured whoever owns the folders and that a
//! program which it names is never started; `index.rs` where a working
//! tree's index stands and what one that cannot be read gives; `shared.rs`
//! the shared index of a split index; `words.rs` what a refusal says of a
//! working tree that a file states and of what the system refused; `told.rs`
//! how a folder that holds a repository of its own is told, and a
//! repository with no working tree; `absent.rs` a configuration that is
//! not there and a folder that offers the library two; `left_off.rs` the
//! rules that the index holds for a folder; and `made.rs` what they
//! prepare.

mod absent;
mod index;
mod left_off;
pub(crate) mod made;
mod shared;
mod told;
mod trust;
mod words;
