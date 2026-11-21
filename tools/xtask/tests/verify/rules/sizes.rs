// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `sizes`: a file past its lines (`STRUCT-001`), a folder past
//! its files (`STRUCT-006`), a folder that holds its `mod.rs` alone
//! (`STRUCT-009`) and a catch-all name (`NAME-004`), on recorded stand-ins;
//! and what the stage lists, when it runs, and a file it cannot read.

use xtask::context::Context;
use xtask::finding::Exit;
use xtask::rules::size::Sizes;
use xtask::stage::Stage;

use crate::fake::{Fake, heads, run};
use crate::map::{manifest, planted, replayed};
use crate::rules::forgetful::Forgetful;

/// The recorded stand-in with one fault for each lint of the stage.
const FAULTY: &str = include_str!("../cases/rules/sizes.txt");
/// The recorded stand-in that stands at each limit, and passes.
const CONTROL: &str = include_str!("../cases/rules/sizes-control.txt");

/// Each lint of the stage finds its planted fault in the recorded stand-in.
///
/// Scenario: the stand-in crate `sample`, in the row `mechanisms`, holds
/// `src/long.rs` of 501 lines, `src/many/` of 16 Rust files, `src/utils.rs`,
/// `src/helpers/` and `src/walk/mod.rs` alone in its folder. `verify --fast`
/// is replayed on it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - the five findings are `NAME-004` for the folder `helpers`, at its
///   `mod.rs`; `STRUCT-001` at line 501 of `long.rs`; `STRUCT-006` at the
///   `mod.rs` of `many`; `NAME-004` for `utils.rs`; and `STRUCT-009` at the
///   lone `mod.rs`;
/// - the recorded files are what the findings say: `long.rs` has 501 lines,
///   and `many` 16 Rust files.
#[test]
fn each_lint_of_the_sizes_finds_its_planted_fault_in_the_recorded_stand_in() {
    let sample = "crates/mechanisms/sample/src";

    let (run, printed) = replayed(FAULTY);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            format!("[NAME-004] {sample}/helpers/mod.rs:1"),
            format!("[STRUCT-001] {sample}/long.rs:501"),
            format!("[STRUCT-006] {sample}/many/mod.rs:1"),
            format!("[NAME-004] {sample}/utils.rs:1"),
            format!("[STRUCT-009] {sample}/walk/mod.rs:1"),
        ]
    );
    assert_eq!(manifest(FAULTY, &format!("{sample}/long.rs")).len(), 501);
    assert_eq!(FAULTY.matches(&format!("=== {sample}/many/")).count(), 16);
}

/// The recorded control stands at each limit, and gives nothing.
///
/// Scenario: the stand-in crate `text`, in the row `utils`, holds a file of
/// 500 lines, a folder of 15 Rust files, `src/text_utils.rs`, a folder with
/// a `mod.rs` and one more Rust file, and a folder with a `mod.rs` and a
/// file of another kind. `verify --fast` is replayed on it.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits clean;
/// - no finding;
/// - the recorded files are at the limits: `full.rs` has 500 lines, and
///   `many` 15 Rust files.
#[test]
fn the_recorded_control_stands_at_each_limit_and_gives_nothing() {
    let text = "crates/utils/text/src";

    let (run, printed) = replayed(CONTROL);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(heads(&run.out), Vec::<String>::new());
    assert_eq!(manifest(CONTROL, &format!("{text}/full.rs")).len(), 500);
    assert_eq!(CONTROL.matches(&format!("=== {text}/many/")).count(), 15);
}

/// The lines of a file past its allowance, by one.
fn long() -> String {
    "// x\n".repeat(501)
}

/// The stage lists every folder under a crate, and leaves out a hidden
/// entry and `target`.
///
/// Scenario: the tool's crate holds a file of 501 lines four folders down;
/// and a file of 501 lines and a `utils.rs` under each of `.cache/` and
/// `target/`, inside it.
///
/// Expected behavior:
/// - the one finding is the file four folders down;
/// - nothing under `.cache/` or `target/` is found.
#[test]
fn the_stage_lists_every_folder_of_a_crate_but_a_hidden_one_and_target() {
    let mut fake = Fake::clean().with_file("/r/tools/xtask/src/a/b/c/d/deep.rs", &long());
    for left_out in [".cache", "target"] {
        fake = fake
            .with_file(&format!("/r/tools/xtask/{left_out}/big.rs"), &long())
            .with_file(&format!("/r/tools/xtask/{left_out}/utils.rs"), "// x\n");
    }

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[STRUCT-001] tools/xtask/src/a/b/c/d/deep.rs:501: The file holds 501 lines, and a file holds at most 500. — fix: Split the file by concern into files of at most 500 lines each, and move each one's tests with it."
        ]
    );
}

/// The walk goes 32 folders down under a crate, and no further.
///
/// Scenario: the tool's crate holds a chain of 33 folders, each in the one
/// before. A file of 501 lines sits in the 32nd, and another in the 33rd.
///
/// Expected behavior:
/// - the file in the 32nd folder is found;
/// - the file in the 33rd is not: the walk ends there, so that a loop of
///   links ends.
#[test]
fn the_walk_goes_32_folders_down_and_no_further() {
    let chain = "d/".repeat(32);
    let fake = Fake::clean()
        .with_file(&format!("/r/tools/xtask/{chain}edge.rs"), &long())
        .with_file(&format!("/r/tools/xtask/{chain}d/past.rs"), &long());

    let run = run("verify --fast", &fake);

    assert_eq!(
        heads(&run.out),
        [format!("[STRUCT-001] tools/xtask/{chain}edge.rs:501")]
    );
}

/// The stage judges the crates that the change affects, and no other.
///
/// Scenario: the recorded stand-in with its five faults, in git. The one
/// changed path is first a file of the tool, then a file of `sample`, then a
/// document outside every crate.
///
/// Expected behavior:
/// - for the tool's file, the stage runs and finds nothing: `sample` is not
///   judged;
/// - for the file of `sample`, the five findings are printed;
/// - for the document, the stage does not run, and says what the change
///   does not touch.
#[test]
fn the_stage_judges_the_crates_that_the_change_affects_and_no_other() {
    let (fake, _) = planted(FAULTY);
    let fake = fake.in_git("M\0tools/xtask/src/lib.rs\0", "");
    let tool = run("verify --fast", &fake);
    assert_eq!(tool.exit, Exit::Clean);
    assert!(tool.err.contains(
        &"note: `sizes` ran in 0.00 s, with 0 finding(s) and 0 failed tool(s).".to_owned()
    ));

    let (fake, printed) = planted(FAULTY);
    let fake = fake.in_git("M\0crates/mechanisms/sample/src/lib.rs\0", "");
    let sample = run("verify --fast", &fake);
    assert_eq!(sample.out, printed);
    assert_eq!(sample.out.len(), 5);

    let (fake, _) = planted(FAULTY);
    let fake = fake.in_git("M\0README.md\0", "");
    let document = run("verify --fast", &fake);
    assert_eq!(document.exit, Exit::Clean);
    assert!(document.err.contains(
        &"note: `sizes` did not run. The change touches no Rust crate and no file of the workspace's build.".to_owned()
    ));
}

/// A Rust file that the stage cannot read is the tool's own failure, beside
/// what was found.
///
/// Scenario: the tool's crate holds `src/big.rs` of 501 lines and
/// `src/shut.rs`, which the machine lists and cannot read.
///
/// Expected behavior:
/// - the finding of `big.rs` is kept;
/// - the one failed tool is `xtask`, and names the file and the system's
///   reason.
#[test]
fn a_rust_file_that_cannot_be_read_is_the_tool_s_own_failure() {
    let fake = Fake::clean()
        .with_file("/r/tools/xtask/src/big.rs", &long())
        .with_file("/r/tools/xtask/src/shut.rs", "// x\n");
    let context = Context::load(&fake).expect("the fake answers cargo metadata");
    let system = Forgetful::new(fake, &["/r/tools/xtask/src/shut.rs"], &[]);

    let outcome = Sizes.run(&context, &system);

    let found: Vec<(&str, &str)> = outcome
        .findings
        .iter()
        .map(|finding| (finding.lint.as_str(), finding.path.as_str()))
        .collect();
    assert_eq!(found, [("STRUCT-001", "tools/xtask/src/big.rs")]);
    let failed: Vec<String> = outcome.failures.iter().map(ToString::to_string).collect();
    assert_eq!(
        failed,
        [
            "tool `xtask` failed: The file `tools/xtask/src/shut.rs` cannot be read: No such file or directory. — fix: Make `tools/xtask/src/shut.rs` readable, and run `cargo xtask verify` again."
        ]
    );
}
