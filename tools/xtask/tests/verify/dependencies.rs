// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage that holds the workspace's dependencies, `deny`: a licence that
//! the policy does not allow, and a supplier's crate that a second crate
//! depends on (`MAP-006`) beside its control. Each case under `cases/deny/`
//! holds what cargo and cargo-deny printed in a stand-in workspace, what
//! `verify --fast` printed there, and its manifests; it is read and replayed
//! as the map's cases are. `doctor` names cargo-deny when its pin and the
//! version in use differ.

use xtask::changed::{self, Base};
use xtask::context::Context;
use xtask::finding::Exit;
use xtask::stage::{Decision, Stage};
use xtask::stages::dependencies::deny::Deny;

use crate::fake::{Fake, MANIFEST, exits, manifest, metadata, run};
use crate::map::{planted, replayed};

/// MAP-006: a supplier's crate enters through its one wrapper.
///
/// Scenario: in a stand-in workspace, `cache-disk`, the wrapper that the policy names for `memmap2`, depends on it, and so does `run`, on line 16 of its manifest. In the control, `cache-disk` alone does.
///
/// Expected behavior:
/// - the run prints what the real run printed: one `MAP-006` finding at line 16 of the manifest of `run`, which names the crate by its word, gives the policy's reason and the fix;
/// - the wrapper's own dependency is no finding, in either workspace, and the control prints nothing.
#[test]
fn a_second_crate_that_depends_on_a_supplier_s_crate_is_map_006_and_its_wrapper_is_not() {
    let case = include_str!("cases/deny/deny-supplier.txt");

    assert_eq!(
        replayed(case),
        ["[MAP-006] crates/contexts/engine/application/run/Cargo.toml:16"]
    );
    let (_, printed) = planted(case);
    assert_eq!(
        printed,
        [
            "[MAP-006] crates/contexts/engine/application/run/Cargo.toml:16: `run` depends on the supplier's crate `memmap2`, and a supplier's crate enters through its wrapper alone, the one crate that `deny.toml` names for it. `deny.toml` gives its reason: MAP-006: a file mapped into memory. — fix: Remove this dependency, and reach `memmap2` through its wrapper, the crate that `deny.toml` names for it."
        ]
    );
    assert_eq!(
        replayed(include_str!("cases/deny/deny-supplier-control.txt")),
        Vec::<String>::new()
    );
}

/// A dependency under a licence that the policy does not allow is refused at its line.
///
/// Scenario: in a stand-in workspace, `fold` depends on `unicode-ident`, which carries `Unicode-3.0` beside its other licences, on line 16 of its manifest.
///
/// Expected behavior:
/// - the run prints what the real run printed: one finding under cargo-deny's own code, `rejected`, at line 16 of the manifest of `fold`.
#[test]
fn a_dependency_under_a_licence_the_policy_does_not_allow_is_rejected_at_its_line() {
    assert_eq!(
        replayed(include_str!("cases/deny/deny-licence.txt")),
        ["[rejected] crates/mechanisms/fold/Cargo.toml:16"]
    );
}

/// The policy runs for a manifest, the lockfile or itself, and for nothing else.
///
/// Scenario: in git, the one changed path is in turn `deny.toml`, `Cargo.lock`, a crate's manifest, and a crate's source file.
///
/// Expected behavior:
/// - the stage runs for each of the first three;
/// - for the source file it does not, and says what the change does not touch.
#[test]
fn the_policy_runs_for_a_manifest_the_lockfile_or_itself_and_for_nothing_else() {
    let decide = |tracked: &str| {
        let fake = Fake::clean().in_git(tracked, "");
        let mut context = Context::load(&fake).expect("the fake answers cargo metadata");
        context.change =
            changed::read(&fake, &context.root, &Base::Default).expect("the fake answers git");
        Deny.decide(&context)
    };

    for path in [
        "M\0deny.toml\0",
        "M\0Cargo.lock\0",
        "M\0crates/formats/Cargo.toml\0",
    ] {
        assert_eq!(decide(path), Decision::Run, "{path}");
    }
    assert_eq!(
        decide("M\0crates/formats/src/lib.rs\0"),
        Decision::Skip(
            "The change touches no manifest, not `Cargo.lock` and not `deny.toml`.".to_owned()
        )
    );
}

/// A cargo-deny that is not installed is a failed tool, and no finding.
///
/// Scenario: on the clean machine, cargo answers that it has no command `deny`.
///
/// Expected behavior:
/// - `verify --fast` exits 2 and prints no finding;
/// - its one failed tool is cargo-deny, with the command that installs the pinned version.
#[test]
fn a_cargo_deny_that_is_not_installed_is_a_failed_tool() {
    let fake = Fake::clean().answering(
        "cargo deny --offline",
        crate::fake::Answer::Exits(
            101,
            String::new(),
            "error: no such command: `deny`\n".to_owned(),
        ),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        crate::fake::tool_lines(&run.err),
        [
            "tool `cargo-deny` failed: `cargo deny` is not a command that cargo has, so `cargo-deny` is not installed. — fix: Install it with `cargo install --locked cargo-deny --version 0.21.0`."
        ]
    );
}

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
