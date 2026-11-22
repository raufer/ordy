// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage that holds the workspace's dependencies, `deny`: a licence that
//! the policy does not allow, an allowed licence that no crate carries, a
//! crate banned outright, and a supplier's
//! crate that a second crate depends on (`MAP-006`) beside its control. Each case under `cases/deny/`
//! holds what cargo and cargo-deny printed in a stand-in workspace, what
//! `verify --fast` printed there, its manifests and the policy it ran under;
//! it is read and replayed as the map's cases are. `doctor` names cargo-deny when its pin and the
//! version in use differ.
//! What the stage does with the policy's own path, and with a `deny.toml`
//! that is missing or is not read, is in `dependencies/policy.rs`.

mod policy;

use xtask::changed::{self, Base};
use xtask::context::Context;
use xtask::finding::Exit;
use xtask::map::workspace::Section;
use xtask::stage::{Decision, Stage};
use xtask::stages::dependencies::Members;
use xtask::stages::dependencies::deny::Deny;

use crate::fake::{Fake, MANIFEST, exits, heads, manifest, metadata, run};
use crate::map::{planted, replayed};

/// MAP-006: a supplier's crate enters through its one wrapper.
///
/// Scenario: in a stand-in workspace, `cache-disk`, the wrapper that the policy names for `memmap2`, depends on it; so does `run`, on line 16 of its manifest, and so does `ports` in its tests, on line 16 of its own. In the control, `cache-disk` alone does.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `MAP-006` finding for each of the two crates, at the line that declares the dependency, in tests too;
/// - the finding names the crate by its word, gives the policy's reason and the fix;
/// - in the control, the run prints what the real run printed, and exits clean;
/// - the wrapper's own dependency is no finding, in either workspace, and the control prints nothing.
#[test]
fn a_second_crate_that_depends_on_a_supplier_s_crate_is_map_006_and_its_wrapper_is_not() {
    let (run, printed) = replayed(include_str!("cases/deny/deny-supplier.txt"));
    let (control, control_printed) = replayed(include_str!("cases/deny/deny-supplier-control.txt"));

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-006] crates/contexts/engine/application/run/Cargo.toml:16",
            "[MAP-006] crates/contexts/engine/ports/ports/Cargo.toml:16",
        ]
    );
    assert_eq!(
        printed.first().map(String::as_str),
        Some(
            "[MAP-006] crates/contexts/engine/application/run/Cargo.toml:16: `run` depends on the supplier's crate `memmap2`, and a supplier's crate enters through its wrapper alone, the one crate that `deny.toml` names for it. `deny.toml` gives its reason: MAP-006: a file mapped into memory. — fix: Remove this dependency, and reach `memmap2` through its wrapper, the crate that `deny.toml` names for it."
        )
    );
    assert_eq!(control.out, control_printed);
    assert_eq!(control.exit, Exit::Clean);
    assert_eq!(heads(&control.out), Vec::<String>::new());
}

/// A dependency under a licence that the policy does not allow is refused at its line.
///
/// Scenario: in a stand-in workspace, `fold` depends on `unicode-ident`, which carries `Unicode-3.0` beside its other licences, on line 16 of its manifest; and `clock`, a crate of the workspace, states `MPL-2.0` as its own licence on line 8 of its manifest. In a second workspace, `paths` depends on line 16 on `proc-macro2`, which itself depends on `unicode-ident`.
///
/// Expected behavior:
/// - in each workspace, the run prints what the real run printed, and exits with findings;
/// - under cargo-deny's own code, `rejected`, the dependency is refused at line 16 of the manifest of `fold`, and the workspace's own crate at the line that states its licence;
/// - a crate reached through another is refused at the line that declares the one it is reached through.
#[test]
fn a_licence_the_policy_does_not_allow_is_rejected_at_the_line_that_brings_it() {
    let case = include_str!("cases/deny/deny-licence-transitive.txt");

    let (direct, direct_printed) = replayed(include_str!("cases/deny/deny-licence.txt"));
    let (run, printed) = replayed(case);

    assert_eq!(direct.out, direct_printed);
    assert_eq!(direct.exit, Exit::Findings);
    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&direct.out),
        [
            "[rejected] crates/mechanisms/fold/Cargo.toml:16",
            "[rejected] crates/utils/clock/Cargo.toml:8",
        ]
    );
    assert_eq!(
        heads(&run.out),
        ["[rejected] crates/utils/paths/Cargo.toml:16"]
    );
    assert!(printed[0].starts_with(
        "[rejected] crates/utils/paths/Cargo.toml:16: `unicode-ident` 1.0.27 fails `deny.toml`:"
    ));
    assert!(case.contains("\nproc-macro2 = \"1.0.100\"\n"));
}

/// A licence is never placed on a test's dependency, which the policy does not hold.
///
/// Scenario: in a stand-in workspace, `fold` depends on `unicode-ident` in its tests alone, and `paths` depends on it outside them, on line 16 of its manifest.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `rejected` finding, on the line of `paths`, whose removal mends it;
/// - nothing is placed on `fold`, whose test's dependency the policy leaves out.
#[test]
fn a_licence_is_never_placed_on_a_test_s_dependency() {
    let case = include_str!("cases/deny/deny-licence-dev.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[rejected] crates/utils/paths/Cargo.toml:16"]
    );
    assert!(case.contains("=== crates/mechanisms/fold/Cargo.toml\n"));
    assert!(case.contains("[dev-dependencies]\nunicode-ident = \"1.0.24\"\n"));
}

/// A licence is never traced through a test's dependency to the crate above it.
///
/// Scenario: in a stand-in workspace, `fold` depends on `unicode-ident` in its tests alone, the host depends on `fold`, and `text` depends on line 16 on `proc-macro2`, which brings `unicode-ident`.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `rejected` finding, on the line of `text` that brings the crate;
/// - nothing is placed on the host's line for `fold`, whose removal would mend nothing.
#[test]
fn a_licence_is_never_traced_through_a_test_s_dependency() {
    let case = include_str!("cases/deny/deny-licence-through-tests.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[rejected] crates/utils/text/Cargo.toml:16"]
    );
    assert!(case.contains("=== crates/hosts/importa/Cargo.toml\n"));
    assert!(case.contains("\nproc-macro2 = \"1.0.100\"\n"));
}

/// A crate that the policy bans with no wrapper is a finding under cargo-deny's own code.
///
/// Scenario: in a stand-in workspace, the policy bans `libc` with no wrapper, and `fold` depends on it on line 16 of its manifest.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one `banned` finding at line 16 of the manifest of `fold`, with the reason that the policy gives.
#[test]
fn a_crate_banned_with_no_wrapper_is_a_finding_under_cargo_deny_s_code() {
    let case = include_str!("cases/deny/deny-banned.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        ["[banned] crates/mechanisms/fold/Cargo.toml:16"]
    );
    assert!(printed[0].contains("`a stand-in ban, with no wrapper` (reason)"));
}

/// An error that cargo-deny prints with no code of its own carries the stage's id.
///
/// Scenario: no such line was met in a real run. The answer here is written by hand in the shape of the recorded ones: an error with an empty `code`, about no crate, labelled on line 3 of the policy.
///
/// Expected behavior:
/// - the finding's id is `deny`, never an empty one, and it sits on line 3 of `deny.toml`.
#[test]
fn an_error_with_no_code_carries_the_stage_s_id() {
    let printed = concat!(
        r#"{"fields":{"code":"","graphs":[],"labels":[{"column":1,"line":3,"message":"here","span":"all-features"}],"message":"a setting is not understood","severity":"error"},"type":"diagnostic"}"#,
        "\n"
    );
    let fake = Fake::clean().answering(
        "cargo deny --offline",
        crate::fake::Answer::Exits(1, String::new(), printed.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[deny] deny.toml:3: `deny.toml` is not met: a setting is not understood: `all-features` (here). — fix: Run `cargo deny --offline --config deny.toml check licenses bans sources` to read its whole report, and follow its advice."
        ]
    );
}

/// An allowed licence that no crate carries is a finding on its line of the policy.
///
/// Scenario: in a stand-in workspace, line 24 of `deny.toml` allows `MIT-0`, which no dependency carries.
///
/// Expected behavior:
/// - the run prints what the real run printed, and exits with findings;
/// - one finding under cargo-deny's own code, at line 24 of `deny.toml`, with the fix that removes the licence from the list.
#[test]
fn an_allowed_licence_that_no_crate_carries_is_a_finding_on_the_policy_s_line() {
    let case = include_str!("cases/deny/deny-licence-unused.txt");

    let (run, printed) = replayed(case);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(heads(&run.out), ["[license-not-encountered] deny.toml:24"]);
    assert_eq!(
        printed,
        [
            "[license-not-encountered] deny.toml:24: `deny.toml` is not met: license was not encountered: `MIT-0` (unmatched license allowance). — fix: Remove the licence from `[licenses] allow` in `deny.toml`, since no crate carries it."
        ]
    );
}

/// What cargo-deny found decides, and its exit does not: findings with exit 0 are findings.
///
/// Scenario: the answer recorded for the second crate that depends on `memmap2` is given again with cargo-deny's exit set to 0.
///
/// Expected behavior:
/// - the two `MAP-006` findings are printed all the same, and the run exits with findings.
#[test]
fn what_cargo_deny_found_decides_whatever_its_exit() {
    let case = include_str!("cases/deny/deny-supplier.txt");
    assert!(case.contains("bans sources: exit 2\n"));
    let (fake, printed) =
        planted(&case.replace("bans sources: exit 2\n", "bans sources: exit 0\n"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.out, printed);
    assert_eq!(run.exit, Exit::Findings);
}

/// A crate from a source that the policy does not allow gets the fix that names the registry.
///
/// Scenario: no such line of cargo-deny's was recorded, since none could be planted without the network. The answer here is written by hand in the shape of the recorded ones: an error of the code `source-not-allowed` about `left-pad` 1.0.0, reached from `xtask`.
///
/// Expected behavior:
/// - the finding carries cargo-deny's own code, sits on the manifest of the member that reaches the crate, and its fix names the crates.io registry.
#[test]
fn a_crate_from_another_source_gets_the_fix_that_names_the_registry() {
    let printed = concat!(
        r#"{"fields":{"code":"source-not-allowed","graphs":[{"Krate":{"name":"left-pad","version":"1.0.0"},"parents":[{"Krate":{"name":"xtask","version":"0.1.0"}}]}],"labels":[{"column":1,"line":3,"message":"source","span":"git+https://example.invalid/left-pad"}],"message":"detected 'git' source not explicitly allowed","severity":"error"},"type":"diagnostic"}"#,
        "\n"
    );
    let fake = Fake::clean().answering(
        "cargo deny --offline",
        crate::fake::Answer::Exits(1, String::new(), printed.to_owned()),
    );

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[source-not-allowed] tools/xtask/Cargo.toml:1: `left-pad` 1.0.0 fails `deny.toml`: detected 'git' source not explicitly allowed: `git+https://example.invalid/left-pad` (source). — fix: Depend on `left-pad` from the crates.io registry, the one source that `deny.toml` allows."
        ]
    );
}

/// The line of a dependency is the one of the section asked for, where the manifest declares it in two.
///
/// Scenario: the manifest of `run` declares `memmap2` for its own code on line 5 and for its tests on line 8.
///
/// Expected behavior:
/// - asked for the tests' section, the line is 8; asked for the crate's own, 5;
/// - asked for the build script's, which does not declare it, the line is the first that does, 5;
/// - a crate that the manifest does not declare falls on line 1.
#[test]
fn a_dependency_declared_in_two_sections_is_placed_in_the_one_asked_for() {
    let description = r#"{"packages":[{"name":"xtask","manifest_path":"/r/tools/xtask/Cargo.toml","dependencies":[],"targets":[],"metadata":{"pins":{}}},{"name":"importa-run","manifest_path":"/r/crates/contexts/engine/application/run/Cargo.toml","dependencies":[{"name":"memmap2","kind":null,"rename":null},{"name":"memmap2","kind":"dev","rename":null}],"targets":[]}],"workspace_root":"/r","target_directory":"/r/target","version":1}"#;
    let fake = Fake::clean()
        .answering("cargo metadata", exits(0, description))
        .with_file(
            "/r/crates/contexts/engine/application/run/Cargo.toml",
            "[package]\nname = \"importa-run\"\n\n[dependencies]\nmemmap2 = \"0.9.12\"\n\n[dev-dependencies]\nmemmap2 = \"0.9.12\"\n",
        );
    let context = Context::load(&fake).expect("the fake answers cargo metadata");

    let members = Members::read(&context, &fake).unwrap_or_else(|_| panic!("the manifests read"));
    let run = members
        .named("importa-run")
        .expect("the member is described");

    assert_eq!(members.line(run, "memmap2", Section::Tests), 8);
    assert_eq!(members.line(run, "memmap2", Section::Normal), 5);
    assert_eq!(members.line(run, "memmap2", Section::Build), 5);
    assert_eq!(members.line(run, "libc", Section::Normal), 1);
}

/// The policy runs for a manifest, the lockfile or itself, and for nothing else.
///
/// Scenario: in git, the one changed path is in turn `deny.toml`, changed and then deleted, as a change that moves the policy away leaves it, `Cargo.lock`, a crate's manifest, and a crate's source file.
///
/// Expected behavior:
/// - the stage runs for each of the first four;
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
        "D\0deny.toml\0",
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
/// Scenario: the manifest pins cargo-deny at 0.20.2, the cargo-deny in use reports 0.21.0, and the row that CI installs it from is still of 0.21.0.
///
/// Expected behavior:
/// - `doctor` exits with findings;
/// - its first finding is `PIN-001` at the pin's own line, the eighth of the manifest, and says both versions;
/// - the fix gives the command that installs the pinned version, and the other way, moving the pin;
/// - its second finding is `PIN-001` at the row's line, the 28th, and says that the row is of another version than the pin: a pin moves with its row.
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
            "[PIN-001] tools/xtask/Cargo.toml:8: `cargo deny --version` reports 0.21.0, and the pin is 0.20.2. — fix: Install it with `cargo install --locked cargo-deny --version 0.20.2`. Or set the pin to 0.21.0 in the change that moves the tool to it.",
            "[PIN-001] tools/xtask/Cargo.toml:28: The row of `cargo-deny` is of version 0.21.0, and the pin is 0.20.2. — fix: Set the row's `version`, `address` and `sha256` to those of the release that the pin names, with the checksum that the release's own digest gives.",
        ]
    );
}
