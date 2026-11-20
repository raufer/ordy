// SPDX-License-Identifier: MIT OR Apache-2.0
//! perch's pin and its row of `[package.metadata.packages]`, as `cargo
//! xtask doctor` holds them: the version in use, the registry's integrity
//! for it, and the Node that runs it.

use xtask::finding::Exit;

use crate::fake::{Answer, Fake, MANIFEST, PERCH_INTEGRITY, exits, manifest, run, tool_lines};

/// On the clean machine `doctor` asks perch's version, Node's and the
/// registry's integrity, and finds nothing.
///
/// Scenario: every tool of the clean machine is as pinned: perch reports
/// 0.5.2, Node 22.23.5, and the registry gives the integrity of the row.
///
/// Expected behavior:
/// - the exit is 0, and nothing is printed;
/// - `doctor` started each of the three commands once: perch's version
///   through `npx` at the pin, `node --version`, and `npm view` of the
///   pinned package's integrity.
#[test]
fn on_the_clean_machine_doctor_asks_perch_node_and_the_registry() {
    let fake = Fake::clean();

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out.len()), (Exit::Clean, 0));
    for command in [
        "npx --yes @lakeday/perch@0.5.2 --version",
        "node --version",
        "npm view @lakeday/perch@0.5.2 dist.integrity",
    ] {
        assert_eq!(fake.lines(command), [command]);
    }
}

/// A perch at another version than its pin is `PIN-001`, at the pin's line.
///
/// Scenario: `npx` runs a perch that reports 0.5.0, and the pin is 0.5.2.
///
/// Expected behavior:
/// - the one finding is `PIN-001` at line 10 of the manifest, the pin's,
///   and is exactly the line below: what the command reports, the pin, and
///   the two ways out;
/// - the exit is 1.
#[test]
fn a_perch_at_another_version_than_its_pin_is_pin_001() {
    let fake = Fake::clean().answering("perch@0.5.2 --version", exits(0, "0.5.0\n"));

    let run = run("doctor", &fake);

    assert_eq!(
        run.out,
        [
            "[PIN-001] tools/xtask/Cargo.toml:10: `npx --yes @lakeday/perch@0.5.2 --version` reports 0.5.0, and the pin is 0.5.2. — fix: Run `npx --yes @lakeday/perch@0.5.2 --version` alone to read why it does not start. Or set the pin to 0.5.0 in the change that moves the tool to it."
        ]
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// An integrity that the registry gives otherwise than the row is
/// `PIN-001`, at the row's `integrity`.
///
/// Scenario: the registry answers another SHA-512 for the pinned version
/// than the row states.
///
/// Expected behavior:
/// - the one finding is `PIN-001` at line 14 of the manifest, and is
///   exactly the line below: the registry's value, the row's, and that the
///   package is not to be run until the two agree;
/// - the exit is 1.
#[test]
fn an_integrity_that_the_registry_gives_otherwise_than_the_row_is_pin_001() {
    let other = format!("sha512-{}==", "A".repeat(86));
    let fake = Fake::clean().answering("npm view", exits(0, &format!("{other}\n")));

    let run = run("doctor", &fake);

    assert_eq!(
        run.out,
        [format!(
            "[PIN-001] tools/xtask/Cargo.toml:14: The registry gives `@lakeday/perch@0.5.2` the integrity `{other}`, and the row states `{PERCH_INTEGRITY}`. — fix: Do not run the package until the two agree: read the release against its source, and set the row to the registry's value only for a release that was read."
        )]
    );
    assert_eq!(run.exit, Exit::Findings);
}

/// The Node in use is held to the row's oldest major version.
///
/// Scenario: the members are four versions that `node --version` reports,
/// against a row whose `node` is 22: 22.0.0, the oldest that runs perch;
/// 26.11.1, a later one; 21.9.0, just under; and 20.19.0.
///
/// Expected behavior:
/// - 22.0.0 and 26.11.1 give no finding, and exit 0;
/// - 21.9.0 and 20.19.0 each give one `PIN-001` at line 15 of the
///   manifest, the row's `node`, which says what the command reports and
///   that perch runs on Node 22 or a later one, and exit 1.
#[test]
fn the_node_in_use_is_held_to_the_row_s_oldest_major_version() {
    for (reported, old) in [
        ("22.0.0", false),
        ("26.11.1", false),
        ("21.9.0", true),
        ("20.19.0", true),
    ] {
        let fake = Fake::clean().answering("node --version", exits(0, &format!("v{reported}\n")));

        let run = run("doctor", &fake);

        let printed = if old {
            vec![format!(
                "[PIN-001] tools/xtask/Cargo.toml:15: `node --version` reports {reported}, and `perch` runs on Node 22 or a later one. — fix: Install Node 22 or a later one, and put `node`, `npm` and `npx` on `PATH`."
            )]
        } else {
            Vec::new()
        };
        assert_eq!(run.out, printed, "{reported}");
        assert_eq!(run.exit == Exit::Findings, old, "{reported}");
    }
}

/// A row that is not as the pin asks is `PIN-001`.
///
/// Scenario: the members are four manifests, each the clean machine's with
/// one thing changed: the row's table taken away, with its three keys; the
/// row's `version` set to 0.5.0; its `integrity` cut to a few characters;
/// and its `node` key taken away.
///
/// Expected behavior:
/// - each member's manifest differs from the clean machine's;
/// - each gives one finding of `PIN-001` and exits 1;
/// - with no table, at line 1, that the manifest holds no such table, and
///   the registry is not asked;
/// - with another version, at line 13, that the row is of 0.5.0 and the
///   pin is 0.5.2, and the registry is asked once;
/// - with a cut integrity, at line 14, that it is no SHA-512 in base64,
///   and the registry is not asked;
/// - with no `node`, at line 12, the table's, that the row states none,
///   and the registry is asked once.
#[test]
fn a_row_that_is_not_as_the_pin_asks_is_pin_001() {
    let clean = manifest("0.13.6");
    let table = "\n[package.metadata.packages.perch]\n";
    let members = [
        (
            clean.split(table).next().unwrap().to_owned(),
            "[PIN-001] tools/xtask/Cargo.toml:1: `npx` fetches `perch`, and the manifest holds no `[package.metadata.packages.perch]`.",
            0,
        ),
        (
            clean.replace("\nversion = \"0.5.2\"\n", "\nversion = \"0.5.0\"\n"),
            "[PIN-001] tools/xtask/Cargo.toml:13: The row of `perch` is of version 0.5.0, and the pin is 0.5.2.",
            1,
        ),
        (
            clean.replace(PERCH_INTEGRITY, "sha512-abc"),
            "[PIN-001] tools/xtask/Cargo.toml:14: The `integrity` of `perch` is not `sha512-` and a SHA-512 in base64.",
            0,
        ),
        (
            clean.replace("node = \"22\"\n", ""),
            "[PIN-001] tools/xtask/Cargo.toml:12: The row of `perch` states no `node`.",
            1,
        ),
    ];
    for (text, opens, asked) in members {
        assert_ne!(text, clean, "{opens}");
        let fake = Fake::clean().with_file(MANIFEST, &text);

        let run = run("doctor", &fake);

        assert_eq!(run.out.len(), 1, "{opens}: {:?}", run.out);
        assert!(run.out[0].starts_with(opens), "{}", run.out[0]);
        assert_eq!(run.exit, Exit::Findings, "{opens}");
        assert_eq!(fake.lines("npm view").len(), asked, "{opens}");
    }
}

/// A machine with no Node has failed, and no finding is made of it.
///
/// Scenario: the program `node` is not on `PATH`.
///
/// Expected behavior:
/// - the exit is 2, and nothing is printed on standard output;
/// - the one failed tool is `node`, and its line says that the program
///   was not found, and which Node to install.
#[test]
fn a_machine_with_no_node_has_failed() {
    let fake = Fake::clean().answering("node --version", Answer::Missing);

    let run = run("doctor", &fake);

    assert_eq!((run.exit, run.out.len()), (Exit::ToolFailed, 0));
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `node` failed: The program `node` was not found on `PATH`. — fix: Install Node 22 or a later one, and put `node`, `npm` and `npx` on `PATH`."
        ]
    );
}
