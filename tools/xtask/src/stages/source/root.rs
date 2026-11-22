// SPDX-License-Identifier: MIT OR Apache-2.0
//! A crate's root is navigation (`STRUCT-005`): each item of a `lib.rs` or a
//! `mod.rs` that is neither doc text, a `mod` line nor a re-export is a
//! finding at its line.
//!
//! A root is where a reader finds the way, so it holds the root's `//!`
//! text and comments, its `mod` lines with whatever attributes stand on
//! them, `#[cfg(test)] mod tests;` among them, inner `doc` attributes, and
//! the re-exports of what the crate or the folder gives: a `use` with a
//! visibility, `pub`, `pub(crate)`, `pub(super)` or `pub(in …)`. Anything
//! else is code, and lives in a file of the folder named for what it holds
//! ([`crate::syntax::rust::ROOT`] lists the kinds).
//!
//! **What a root is.** A file named `lib.rs` or `mod.rs`, in any folder of
//! a crate that the stage reads: a crate's library, each folder of its
//! sources, and each folder of its tests, a test binary's and a module of
//! unit tests alike. And each library's own source, as `cargo metadata`
//! gives it, whatever its name: a `[lib] path` that names another file
//! names a root ([`sources`]). A `main.rs` is no root: it holds a program's
//! `main`. A file `foo.rs` that declares its parts in a folder `foo/` is no
//! root either: it is one file with its parts beside it, held by its size
//! alone. So a `mod.rs` renamed to the `foo.rs` beside its folder passes
//! this lint with the code it holds, and that is review's to refuse.
//!
//! **What a reader of syntax does not see,** and this lint therefore does
//! not hold: an item that a macro writes into a root when it expands, and a
//! root that a `#[path]` gives another name.
//!
//! A finding of this lint is mended and never listed in `known.toml`.

use crate::context::Context;
use crate::finding::Finding;
use crate::syntax::found::Match;

/// The id of an item of a crate's root that is not navigation.
pub const LINT: &str = "STRUCT-005";

/// The kinds of target that are a library, as `cargo metadata` names them.
const LIBRARIES: [&str; 6] = ["lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"];

/// Returns the own source of each library of the workspace whose name is
/// neither `lib.rs` nor `mod.rs`, each from the root, sorted and once: the
/// roots that the rule's names do not reach.
#[must_use]
pub fn sources(context: &Context) -> Vec<String> {
    let mut found: Vec<String> = context
        .packages
        .iter()
        .flat_map(|package| &package.built)
        .filter(|built| LIBRARIES.contains(&built.kind.as_str()))
        .map(|built| built.source.clone())
        .filter(|source| {
            let name = source.rsplit('/').next().unwrap_or(source);
            name != "lib.rs" && name != "mod.rs"
        })
        .collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// Returns a finding for each item of the root at `path` that is not
/// navigation, from the file's matches, in their order. The rule matches
/// roots alone, so a file of another name has none.
#[must_use]
pub fn findings(path: &str, matches: &[Match]) -> Vec<Finding> {
    matches
        .iter()
        .filter(|found| found.is("root"))
        .map(|found| {
            Finding::new(
                LINT,
                path,
                found.line,
                "The root holds an item here that is neither doc text, a `mod` line nor a re-export: a `lib.rs` or a `mod.rs` holds those alone, so that a reader finds the way there and the work in the files it names.",
                "Move the item into a file of the folder named for what it holds, declared by a `mod` line here, and re-export it with `pub use` or `pub(crate) use` where the crate takes it by this path; a test module goes to the folder's `tests.rs`, declared by `#[cfg(test)] mod tests;`.",
            )
        })
        .collect()
}
