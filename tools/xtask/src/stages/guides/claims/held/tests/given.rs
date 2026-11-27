// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the tests of the holders share: a guide's holders as short texts, a
//! stand-in tree with its machine, and a root manifest.

use pulldown_cmark::Options;

use crate::stages::guides::claims::held::{Given, Holder, named};
use crate::stages::guides::stub::Stub;
use crate::stages::guides::tree::Tree;

/// A root manifest whose workspace names one lint of the compiler and two of Clippy, one of them a group.
pub(super) const MANIFEST: &str = "[workspace]\nmembers = []\n\n[workspace.lints.rust]\nmissing_docs = \"deny\"\n\n[workspace.lints.clippy]\npedantic = { level = \"deny\", priority = -1 }\nunwrap_used = \"deny\"\n";

/// What `text` names as holding a rule, read with `options`: each holder as its line, `:` and its name, with `*` after an opening.
pub(super) fn read_with(text: &str, options: Options) -> Vec<String> {
    named(text, options)
        .iter()
        .map(|holder| {
            let mark = match holder.given {
                Given::Whole => "",
                Given::Opening => "*",
            };
            format!("{}:{}{mark}", holder.line, holder.name)
        })
        .collect()
}

/// What `text`, a guide with no front matter, names as holding a rule.
pub(super) fn read(text: &str) -> Vec<String> {
    read_with(text, Options::empty())
}

/// A holder at `line`, given whole.
pub(super) fn whole(line: u32, name: &str) -> Holder {
    Holder {
        line,
        name: name.to_owned(),
        given: Given::Whole,
    }
}

/// A holder at `line`, given as the opening of names.
pub(super) fn opening(line: u32, name: &str) -> Holder {
    Holder {
        given: Given::Opening,
        ..whole(line, name)
    }
}

/// The tree and the machine of a repository that holds `files`, each by its path from the top.
pub(super) fn holding(files: &[(&'static str, &'static str)]) -> (Tree, Stub) {
    let tree = Tree {
        entries: files.iter().map(|(path, _)| (*path).to_owned()).collect(),
        ..Tree::default()
    };
    let stub = Stub {
        files: files.to_vec(),
        ..Stub::default()
    };
    (tree, stub)
}
