// SPDX-License-Identifier: MIT OR Apache-2.0
//! The files of a repository's own folders that the library opens, and
//! how every repository is opened: `trust.rs` holds that what a
//! configuration states is honoured whoever owns the folders and that a
//! program which it names is never started; `index.rs` where a working
//! tree's index stands and what one that cannot be read gives; `shared.rs`
//! the shared index of a split index; `parts.rs` an index that names
//! the null id as its shared index, with an entry that has no path and
//! with no entry; `words.rs` what a refusal says of a
//! working tree that a file states and of what the system refused; `told.rs`
//! how a folder that holds a repository of its own is told, and a
//! repository with no working tree; `told_from.rs` from which folder a
//! `.git` file's path is taken, and what a `commondir`, an `objects`, a
//! `refs` and a `.git` file that are not as git wants them make;
//! `its_own.rs` a folder whose `.git` leads to the repository's own
//! folder; `tops.rs` which top a refusal gives, and that none comes from
//! a file's text; `absent.rs` a configuration that is
//! not there and a folder that offers the library two; `left_off.rs` the
//! rules that the index holds for a folder; and `made.rs` what they
//! prepare.

mod absent;
mod index;
mod its_own;
mod left_off;
pub(crate) mod made;
mod parts;
mod shared;
mod told;
mod told_from;
mod tops;
mod trust;
mod words;
