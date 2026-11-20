// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `inheritance` (`LINTS-001`): a crate whose own `lints` do not
//! inherit the workspace's, on a recorded stand-in; when the stage runs, and
//! a manifest that the machine does not hold.

use std::path::Path;

use xtask::context::Context;
use xtask::finding::{Exit, Outcome};
use xtask::rules::inherit::Inheritance;
use xtask::stage::Stage;

use crate::fake::{Fake, MANIFEST, run};
use crate::map::{manifest, planted, replayed};

/// The recorded stand-in: `stray` and `loose` escape, and `kept` inherits.
const CASE: &str = include_str!("../cases/rules/inheritance.txt");

const FINDING: &str = "The crate's `[lints]` do not inherit the workspace's, so no lint of the workspace reaches its code. — fix: Make the crate's `[lints]` table hold `workspace = true` and nothing else.";

/// A crate whose own lints do not inherit the workspace's is found at the
/// line that names them.
///
/// Scenario: a stand-in workspace of three crates in the row `mechanisms`:
/// `stray`, whose manifest has an empty `[lints]` table; `loose`, with a
/// `[lints.clippy]` of its own; and `kept`, which inherits. `verify --fast`
/// is replayed on it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - `loose` and `stray` each give one `LINTS-001`, at line 12 of their
///   manifests, where the recorded manifests name their lints;
/// - `kept` gives none.
#[test]
fn a_crate_whose_own_lints_do_not_inherit_is_found_at_the_line_that_names_them() {
    assert_eq!(
        replayed(CASE),
        [
            "[LINTS-001] crates/mechanisms/loose/Cargo.toml:12",
            "[LINTS-001] crates/mechanisms/stray/Cargo.toml:12",
        ]
    );
    let (_, printed) = planted(CASE);
    assert_eq!(
        printed,
        [
            format!("[LINTS-001] crates/mechanisms/loose/Cargo.toml:12: {FINDING}"),
            format!("[LINTS-001] crates/mechanisms/stray/Cargo.toml:12: {FINDING}"),
        ]
    );
    for (name, line) in [("loose", "[lints.clippy]"), ("stray", "[lints]")] {
        let lines = manifest(CASE, &format!("crates/mechanisms/{name}/Cargo.toml"));
        assert_eq!(lines.get(11), Some(&line), "{name}");
    }
    let kept = manifest(CASE, "crates/mechanisms/kept/Cargo.toml");
    assert_eq!(kept.get(11..13), Some(&["[lints]", "workspace = true"][..]));
}

/// The stage judges the crates that the change affects, and no other.
///
/// Scenario: the recorded stand-in, in git. The one changed path is first a
/// file of `kept`, then the manifest of `stray`, then a document outside
/// every crate.
///
/// Expected behavior:
/// - for the file of `kept`, the stage runs and finds nothing;
/// - for the manifest of `stray`, the one finding is that of `stray`;
/// - for the document, the stage does not run, and says what the change
///   does not touch.
#[test]
fn the_stage_judges_the_crates_that_the_change_affects_and_no_other() {
    let (fake, _) = planted(CASE);
    let fake = fake.in_git("M\0crates/mechanisms/kept/src/lib.rs\0", "");
    let kept = run("verify --fast", &fake);
    assert_eq!(kept.exit, Exit::Clean);
    assert!(kept.err.contains(
        &"note: `inheritance` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).".to_owned()
    ));

    let (fake, _) = planted(CASE);
    let fake = fake.in_git("M\0crates/mechanisms/stray/Cargo.toml\0", "");
    let stray = run("verify --fast", &fake);
    assert_eq!(
        stray.out,
        [format!(
            "[LINTS-001] crates/mechanisms/stray/Cargo.toml:12: {FINDING}"
        )]
    );

    let (fake, _) = planted(CASE);
    let fake = fake.in_git("M\0README.md\0", "");
    let document = run("verify --fast", &fake);
    assert_eq!(document.exit, Exit::Clean);
    assert!(document.err.contains(
        &"note: `inheritance` did not run. The change touches no Rust crate and no file of the workspace's build.".to_owned()
    ));
}

/// A manifest that the machine does not hold gives nothing.
///
/// Scenario: cargo describes the tool's crate, and the machine holds no
/// file at its manifest's path.
///
/// Expected behavior:
/// - the stage finds nothing, and no tool fails: cargo, which read the
///   manifest to describe the crate, is what refuses one it cannot read.
#[test]
fn a_manifest_that_the_machine_does_not_hold_gives_nothing() {
    let mut fake = Fake::clean();
    fake.files.retain(|(path, _)| path != Path::new(MANIFEST));
    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    assert_eq!(Inheritance.run(&context, &fake), Outcome::default());
}

/// The two stages are lints: `--fast` runs them, and `--tests` does not.
///
/// Scenario: the clean machine, outside git, under `verify --fast` and then
/// under `verify --tests`.
///
/// Expected behavior:
/// - under `--fast` each of `inheritance` and `sizes` ran, and `sizes` adds
///   that it did not judge the tracked files, outside git;
/// - under `--tests` each says that the tests alone run.
#[test]
fn the_two_stages_are_lints() {
    let fast = run("verify --fast", &Fake::clean());
    let tests = run("verify --tests", &Fake::clean());

    for (stage, added) in [
        ("inheritance", ""),
        (
            "sizes",
            " It did not judge the tracked files (`TREE-001`, `TREE-002`): `git rev-parse --show-toplevel` names no repository at `/r`.",
        ),
    ] {
        assert!(fast.err.contains(&format!(
            "note: `{stage}` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).{added}"
        )));
        assert!(tests.err.contains(&format!(
            "note: `{stage}` did not run. `--tests` runs the tests alone."
        )));
    }
}
