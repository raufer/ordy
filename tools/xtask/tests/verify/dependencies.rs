// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tools that hold the workspace's dependencies, over the fake machine:
//! `doctor` names cargo-deny when its pin and the version in use differ.

use xtask::finding::Exit;

use crate::fake::{Fake, MANIFEST, exits, manifest, metadata, run};

/// `doctor` holds cargo-deny to its pin.
///
/// Scenario: the manifest pins cargo-deny at 0.20.2, and the cargo-deny in use reports 0.21.0.
///
/// Expected behavior:
/// - `doctor` exits with findings;
/// - its one finding is `PIN-001` at the pin's own line, the eighth of the manifest, and says both versions;
/// - the fix gives the command that installs the pinned version, and the other way, moving the pin.
#[test]
fn doctor_names_cargo_deny_when_its_pin_moves() {
    let fake = Fake::clean()
        .answering(
            "cargo metadata",
            exits(
                0,
                &metadata("0.13.6").replace(r#""cargo-deny":"0.21.0""#, r#""cargo-deny":"0.20.2""#),
            ),
        )
        .with_file(
            MANIFEST,
            &manifest("0.13.6").replace("cargo-deny = \"0.21.0\"", "cargo-deny = \"0.20.2\""),
        );

    let run = run("doctor", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:8: `cargo deny --version` reports 0.21.0, and the pin is 0.20.2. — fix: Install it with `cargo install --locked cargo-deny --version 0.20.2`. Or set the pin to 0.21.0 in the change that moves the tool to it."
        ]
    );
}
