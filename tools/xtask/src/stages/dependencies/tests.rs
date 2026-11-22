// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files declare what the workspace depends on, and the section that a
//! dependency's kind names.

use super::{declares, section};
use crate::map::workspace::Section;

/// A manifest or the lockfile says what the workspace depends on, and no other file does.
///
/// Scenario: the root manifest, the lockfile and a crate's manifest are each asked, and then the policy, a source file and a file whose name only opens like a manifest's.
///
/// Expected behavior:
/// - the first three declare dependencies;
/// - the last three do not.
#[test]
fn a_manifest_or_the_lockfile_declares_what_the_workspace_depends_on() {
    for path in ["Cargo.toml", "Cargo.lock", "crates/formats/Cargo.toml"] {
        assert!(declares(path), "{path}");
    }
    for path in ["deny.toml", "crates/formats/src/lib.rs", "Cargo.toml.orig"] {
        assert!(!declares(path), "{path}");
    }
}

/// A dependency's kind names the section of the manifest that declares it.
///
/// Scenario: the kinds `dev` and `build`, and no kind, are each read.
///
/// Expected behavior:
/// - `dev` is the tests' section, `build` the build script's, and no kind the crate's own.
#[test]
fn a_kind_names_its_section() {
    assert_eq!(section(Some("dev")), Section::Tests);
    assert_eq!(section(Some("build")), Section::Build);
    assert_eq!(section(None), Section::Normal);
}
