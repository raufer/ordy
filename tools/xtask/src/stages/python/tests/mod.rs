// SPDX-License-Identifier: MIT OR Apache-2.0
//! What each stage of the Python member reads from its tool's own words,
//! and what a change's tests are: each on text written here, with no
//! program, no file and no clock.

mod built;
mod suite;
mod tools;

use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::finding::Finding;

/// A context of a tree at `/r`.
fn context() -> Context {
    let metadata = r#"{"packages":[{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml"}],
        "workspace_root":"/r","target_directory":"/r/target","version":1}"#;
    Context::from_metadata(metadata, "cargo").expect("the metadata is whole")
}

/// The printed lines of some findings.
fn lines(findings: &[Finding]) -> Vec<String> {
    findings.iter().map(ToString::to_string).collect()
}

/// A changed set of `paths`, each with whether the change deletes it.
fn change(paths: &[(&str, bool)]) -> Change {
    Change::Known {
        base: "main".to_owned(),
        from: "0123456789ab".to_owned(),
        paths: paths
            .iter()
            .map(|(path, deleted)| Changed {
                path: (*path).to_owned(),
                deleted: *deleted,
            })
            .collect(),
    }
}

/// The paths as owned text.
fn owned(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| (*file).to_owned()).collect()
}
