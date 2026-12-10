// SPDX-License-Identifier: MIT OR Apache-2.0
//! The program's version in a manifest's text: where it reads, the faults,
//! and the text with the version raised.

use super::{inherits, raised, read};
use crate::changelog::release::version::Version;

/// A manifest that states its own version, with the same number in its
/// description above and in a dependency below.
const OWN: &str = "[package]\nname = \"ordy\"\ndescription = \"The program at 0.1.0.\"\nversion = \"0.1.0\"\n\n[dependencies]\ncli = { path = \"../cli\", version = \"0.1.0\" }\n";

/// The manifest of a workspace's root, which states the version that its
/// members take.
const ROOT: &str = "[workspace]\nmembers = [\"crates/hosts/ordy\"]\n\n[workspace.package]\nversion = \"0.3.7\"\nedition = \"2024\"\n";

/// Returns the version of three numbers.
const fn version(major: u64, minor: u64, patch: u64) -> Version {
    Version {
        major,
        minor,
        patch,
        alpha: None,
    }
}

/// The version of a manifest reads at its keys, and raising it alters that one text.
///
/// Scenario: the `package.version` of a manifest that holds `0.1.0` three times, in its description, as its version and in a dependency, is read and raised to `0.2.0`; then the `workspace.package.version` of a root's manifest, `0.3.7`, is read and raised to `0.3.8`.
///
/// Expected behavior:
/// - the first reads as `0.1.0`, in the manifest that was given;
/// - raised, its text is the same but for the line `version = "0.2.0"`: the description and the dependency keep `0.1.0`;
/// - the second reads as `0.3.7`, and raised its text is the same but for `version = "0.3.8"`.
#[test]
fn the_version_of_a_manifest_reads_at_its_keys_and_raising_it_alters_that_one_text() {
    let own = read("crates/hosts/ordy/Cargo.toml", OWN, &["package", "version"])
        .expect("the manifest states its version");
    let root = read("Cargo.toml", ROOT, &["workspace", "package", "version"])
        .expect("the root states the version");

    assert_eq!(
        (own.path.as_str(), own.version),
        ("crates/hosts/ordy/Cargo.toml", version(0, 1, 0))
    );
    assert_eq!(
        raised(&own, version(0, 2, 0)),
        "[package]\nname = \"ordy\"\ndescription = \"The program at 0.1.0.\"\nversion = \"0.2.0\"\n\n[dependencies]\ncli = { path = \"../cli\", version = \"0.1.0\" }\n"
    );
    assert_eq!(root.version, version(0, 3, 7));
    assert_eq!(
        raised(&root, version(0, 3, 8)),
        "[workspace]\nmembers = [\"crates/hosts/ordy\"]\n\n[workspace.package]\nversion = \"0.3.8\"\nedition = \"2024\"\n"
    );
}

/// A manifest that states no version of three numbers at its keys is a finding.
///
/// Scenario: `package.version` is read from a text that is no TOML; from a manifest with no `version`; from one whose `version` is a release candidate, at line 3; and from one whose `version` is a number.
///
/// Expected behavior:
/// - each is one `[release]` finding in the manifest, whose fix says where the version is stated and in what form;
/// - the first says that the manifest is not TOML, and the second that it states no `package.version`, each at line 1;
/// - the third and the fourth say that `package.version` is not a version of three numbers, nor an alpha of one, at line 3.
#[test]
fn a_manifest_that_states_no_version_of_three_numbers_is_a_finding() {
    let fix = "State the program's version as `version = \"MAJOR.MINOR.PATCH\"`, three numbers, or as `\"MAJOR.MINOR.PATCH-alpha.N\"` for an alpha, under `[package]` of the manifest of `ordy`, or under `[workspace.package]` of the root's when that manifest says `version.workspace = true`.";
    let found = |text: &str| {
        read("m/Cargo.toml", text, &["package", "version"])
            .err()
            .map(|finding| finding.to_string())
    };

    assert_eq!(
        found("= = ="),
        Some(format!(
            "[release] m/Cargo.toml:1: `m/Cargo.toml` is not TOML that can be read. — fix: {fix}"
        ))
    );
    assert_eq!(
        found("[package]\nname = \"ordy\"\n"),
        Some(format!(
            "[release] m/Cargo.toml:1: `m/Cargo.toml` states no `package.version`. — fix: {fix}"
        ))
    );
    for text in [
        "[package]\nname = \"ordy\"\nversion = \"0.2.0-rc.1\"\n",
        "[package]\nname = \"ordy\"\nversion = 2\n",
    ] {
        assert_eq!(
            found(text),
            Some(format!(
                "[release] m/Cargo.toml:3: `package.version` of `m/Cargo.toml` is not a version of three numbers, nor an alpha of one. — fix: {fix}"
            ))
        );
    }
}

/// A manifest takes its version from the workspace when it says `workspace = true` for it, and in no other case.
///
/// Scenario: four manifests are read: one whose `version.workspace` is `true`; one whose `version.workspace` is `false`; one that states its own version; and a text that is no TOML.
///
/// Expected behavior:
/// - the first takes its version from the workspace;
/// - none of the three others does.
#[test]
fn a_manifest_takes_its_version_from_the_workspace_only_when_it_says_so() {
    assert!(inherits(
        "[package]\nname = \"ordy\"\nversion.workspace = true\n"
    ));
    assert!(!inherits(
        "[package]\nname = \"ordy\"\nversion.workspace = false\n"
    ));
    assert!(!inherits(
        "[package]\nname = \"ordy\"\nversion = \"0.1.0\"\n"
    ));
    assert!(!inherits("= = ="));
}
