// SPDX-License-Identifier: MIT OR Apache-2.0
//! grimp 3.20's modules, read from the graph's files: `finder.rs` finds each root package on the roots' path and names the modules of its folders as grimp's finder does; `resolve.rs` reads a name that a statement names as grimp's scanner does; `built.rs` makes the graph of those modules that the contracts are judged on (3.5 to 3.7 of `docs/spec/compat.md`).

mod built;
mod finder;
mod resolve;

pub(crate) use built::built;
pub(crate) use finder::Table;
pub(crate) use resolve::Reader;
