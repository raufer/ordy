// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workspace's own description, `cargo metadata --no-deps`, says of
//! each member beyond its name: whether it has a library that
//! `cargo test --doc` tests. Read when a change touches some crates, for the
//! doc tests, which leave out a crate with no library.

use serde_json::Value;

use crate::affected::{Scope, scope};
use crate::context::Context;
use crate::json;
use crate::stages::cargo;
use crate::system::System;

/// The kinds of target that `cargo test --doc` tests. A crate with none of
/// them, a binary alone or a `cdylib`, is refused: "no library targets found".
const DOC_TESTED: [&str; 3] = ["lib", "rlib", "proc-macro"];

/// Holds one member as the workspace's own description gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// The crate's name.
    pub name: String,
    /// Whether it has a library that `cargo test --doc` tests.
    pub doc_tested: bool,
}

/// Names what is known of the workspace's members beyond their names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Graph {
    /// Not read: the change's scope is no crate or every crate, and only a
    /// scope of some crates needs it.
    Unread,
    /// The members, in the order of the description.
    Known(Vec<Member>),
    /// It could not be read; the text says why, as a sentence.
    Unknown(String),
}

impl Graph {
    /// Reads the graph from `cargo metadata --no-deps` when the change's
    /// scope is some crates, and else reads nothing.
    #[must_use]
    pub fn read(context: &Context, system: &dyn System) -> Self {
        if !matches!(scope(context), Scope::Crates(_)) {
            return Self::Unread;
        }
        let invocation = cargo(context, &["metadata", "--format-version", "1", "--no-deps"]);
        match system.run(&invocation) {
            Ok(output) if output.succeeded() => {
                Self::from_metadata(&output.stdout).unwrap_or_else(|why| {
                    Self::Unknown(format!(
                        "What `cargo metadata` printed cannot be read: {why}."
                    ))
                })
            }
            Ok(output) => {
                Self::Unknown(format!("`cargo metadata` failed: {}", output.last_words()))
            }
            Err(_) => Self::Unknown("`cargo metadata` could not start.".to_owned()),
        }
    }

    /// Reads the graph from what `cargo metadata --no-deps` printed: each
    /// member's name and its targets.
    ///
    /// # Errors
    ///
    /// Returns what is missing when the text is not cargo's description of a
    /// workspace.
    pub fn from_metadata(text: &str) -> Result<Self, String> {
        let metadata: Value = json::read(text)?;
        let packages = metadata
            .get("packages")
            .and_then(Value::as_array)
            .ok_or("no `packages`")?;
        let members = packages
            .iter()
            .map(|package| {
                let name = package
                    .get("name")
                    .and_then(Value::as_str)
                    .ok_or("no `name`")?;
                Ok(Member {
                    name: name.to_owned(),
                    doc_tested: doc_tested(package),
                })
            })
            .collect::<Result<Vec<Member>, String>>()?;
        Ok(Self::Known(members))
    }
}

/// Whether a member of the description has a target of a kind that
/// `cargo test --doc` tests.
fn doc_tested(package: &Value) -> bool {
    package
        .get("targets")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|target| target.get("kind").and_then(Value::as_array))
        .flatten()
        .any(|kind| kind.as_str().is_some_and(|kind| DOC_TESTED.contains(&kind)))
}

#[cfg(test)]
mod tests {
    use super::{Graph, Member};

    /// Four crates as `cargo metadata --no-deps` describes them, cut to the
    /// fields read: a library, a binary, a library beside a `cdylib`, and a
    /// procedural macro.
    const STAND_INS: &str = r#"{"packages":[
        {"name":"facts","manifest_path":"/r/crates/facts/Cargo.toml","targets":[{"kind":["lib"]}]},
        {"name":"program","manifest_path":"/r/crates/program/Cargo.toml","targets":[{"kind":["bin"]}]},
        {"name":"extension","manifest_path":"/r/crates/extension/Cargo.toml","targets":[{"kind":["cdylib","rlib"]}]},
        {"name":"derive","manifest_path":"/r/crates/derive/Cargo.toml","targets":[{"kind":["proc-macro"]}]}]}"#;

    /// The description gives each member's name, and whether it has a library.
    ///
    /// Scenario: the graph is read from `STAND_INS`, in this file, a description of four crates: `facts`, a library; `program`, a binary; `extension`, a `cdylib` beside an `rlib`; and `derive`, a procedural macro.
    ///
    /// Expected behavior:
    /// - the graph is known, and its members are those four, in the description's order;
    /// - `facts`, `extension` and `derive` each have a library that `cargo test --doc` tests, and `program` has none.
    #[test]
    fn the_description_gives_each_member_s_name_and_whether_it_has_a_library() {
        let read = match Graph::from_metadata(STAND_INS) {
            Ok(Graph::Known(members)) => members,
            other => panic!("the description is whole: {other:?}"),
        };

        let member = |name: &str, doc_tested| Member {
            name: name.to_owned(),
            doc_tested,
        };
        assert_eq!(
            read,
            [
                member("facts", true),
                member("program", false),
                member("extension", true),
                member("derive", true),
            ]
        );
    }

    /// A description without `packages`, or with a member that has no name, is refused.
    ///
    /// Scenario: the graph is read from three texts: a description that holds no `packages`, a description whose one member has no `name`, and the word `warning`, which is no JSON.
    ///
    /// Expected behavior:
    /// - the first is refused with `` no `packages` ``;
    /// - the second is refused with `` no `name` ``;
    /// - the third is refused with `it is not JSON (expected value at line 1 column 1)`.
    #[test]
    fn a_description_without_packages_or_a_name_is_refused() {
        assert_eq!(
            Graph::from_metadata(r#"{"workspace_root":"/r"}"#),
            Err("no `packages`".to_owned())
        );
        assert_eq!(
            Graph::from_metadata(r#"{"packages":[{"targets":[]}]}"#),
            Err("no `name`".to_owned())
        );
        assert_eq!(
            Graph::from_metadata("warning"),
            Err("it is not JSON (expected value at line 1 column 1)".to_owned())
        );
    }
}
