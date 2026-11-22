// SPDX-License-Identifier: MIT OR Apache-2.0
//! The stage `map` around its judgments, over the fake machine: when it
//! runs, what it does with a map or a manifest that it cannot read, and which
//! crates it finds on disk.

use xtask::finding::Exit;

use crate::fake::{Fake, MAP, ROOT_MANIFEST, heads, run, tool_lines};
use crate::map::planted;

/// The tree's own map holds the tree's own crates.
///
/// Scenario: `verify --fast` runs on the clean machine, which holds the tree's map and root manifest and describes the tool alone.
///
/// Expected behavior:
/// - it exits clean;
/// - the note of `map` says that it ran and found nothing.
#[test]
fn the_tree_s_own_map_holds_its_own_crates() {
    let run = run("verify --fast", &Fake::clean());

    assert_eq!(run.exit, Exit::Clean);
    assert!(
        run.err
            .iter()
            .any(|line| line.starts_with("note: `map` ran in ")
                && line.ends_with("with 0 finding(s) and 0 failed tool(s)."))
    );
}

/// A map that cannot be judged by is a finding, and no crate is judged by it.
///
/// Scenario: the stand-in of `MAP-001`, which earns ten findings, is judged by a map in which the row `mechanisms` may depend on `faces`, a row above it.
///
/// Expected behavior:
/// - the one finding is `[map]` at the line of `[row.mechanisms]`, with its fix;
/// - none of the ten findings is printed.
#[test]
fn a_map_that_cannot_be_judged_by_is_a_finding_and_no_crate_is_judged() {
    let map = MAP.1.replace(
        "says = \"Closed formal machinery that knows no word of importa.\"\nholds = \"crates\"\nmay_depend_on = []",
        "says = \"Closed formal machinery that knows no word of importa.\"\nholds = \"crates\"\nmay_depend_on = [\"faces\"]",
    );
    let (fake, _) = planted(include_str!("../cases/map/map-001.txt"));
    let fake = fake.with_file(MAP.0, &map);

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [format!(
            "[map] crates/map.toml:{}: `mechanisms` may depend on `faces`, a row above it, and dependencies run downward. — fix: Remove `faces` from `may_depend_on` of `mechanisms`.",
            map.lines()
                .position(|line| line == "[row.mechanisms]")
                .map_or(0, |at| at + 1)
        )]
    );
}

/// A missing map is a finding.
///
/// Scenario: the clean machine loses `crates/map.toml`.
///
/// Expected behavior:
/// - `verify --fast` exits with one `[map]` finding on line 1, that the map cannot be read, with the system's reason and the fix.
#[test]
fn a_missing_map_is_a_finding() {
    let mut fake = Fake::clean();
    fake.files.retain(|(path, _)| path.to_str() != Some(MAP.0));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        run.out,
        [
            "[map] crates/map.toml:1: The map cannot be read: No such file or directory. — fix: Restore `crates/map.toml`, which says what each row, context and layer may depend on."
        ]
    );
}

/// A root manifest that cannot be read is the tool's own failure, and no finding.
///
/// Scenario: the clean machine loses the root `Cargo.toml`.
///
/// Expected behavior:
/// - `verify --fast` exits 2, with no finding;
/// - its one failed tool is `xtask`, with the system's reason and the fix.
#[test]
fn a_root_manifest_that_cannot_be_read_is_the_tool_s_failure() {
    let mut fake = Fake::clean();
    fake.files
        .retain(|(path, _)| path.to_str() != Some(ROOT_MANIFEST.0));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The root `Cargo.toml` cannot be read: No such file or directory. — fix: Make the root `Cargo.toml` readable TOML, and run `cargo xtask verify` again."
        ]
    );
}

/// A change to a manifest or to the map runs the lint, and any other change does not.
///
/// Scenario: in git, the one changed path is first `crates/map.toml`, and then `tools/AGENTS.md`.
///
/// Expected behavior:
/// - both runs exit clean;
/// - for the map, the lint asks cargo for the members, after the one description that every run reads: two in all;
/// - for the hub, it asks nothing more, and its note says what the change does not touch.
#[test]
fn a_change_to_a_manifest_or_the_map_runs_the_lint_and_any_other_does_not() {
    let fake = Fake::clean().in_git("M\0crates/map.toml\0", "");

    let watched = run("verify --fast", &fake);

    assert_eq!(watched.exit, Exit::Clean);
    assert_eq!(fake.lines("cargo metadata").len(), 2);

    let fake = Fake::clean().in_git("M\0tools/AGENTS.md\0", "");

    let unwatched = run("verify --fast", &fake);

    assert_eq!(unwatched.exit, Exit::Clean);
    assert_eq!(fake.lines("cargo metadata").len(), 1);
    assert!(unwatched.err.contains(
        &"note: `map` did not run. The change touches no `Cargo.toml`, not `crates/map.toml`, and no example or bench.".to_owned()
    ));
}

/// A manifest that cannot be read is the tool's own failure, beside what was found.
///
/// Scenario: the stand-in of `MAP-003` loses the manifest of the face `cli`, whose three dependencies each break the map, and keeps the host's and that of `runner`, whose one dependency each breaks it too.
///
/// Expected behavior:
/// - the findings of the host and of `runner` are printed, and the run exits with findings;
/// - the face's three are one failed tool, `xtask`, that names the manifest and the fix, since no line can be given.
#[test]
fn a_manifest_that_cannot_be_read_is_the_tool_s_failure_beside_what_was_found() {
    let (mut fake, _) = planted(include_str!("../cases/map/map-003.txt"));
    fake.files
        .retain(|(path, _)| path.to_str() != Some("/r/crates/faces/cli/Cargo.toml"));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[MAP-001] crates/contexts/engine/application/runner/Cargo.toml:16",
            "[MAP-001] crates/hosts/importa/Cargo.toml:16",
        ]
    );
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `xtask` failed: The manifest `crates/faces/cli/Cargo.toml` cannot be read: No such file or directory. — fix: Make `crates/faces/cli/Cargo.toml` readable, and run `cargo xtask verify` again."
        ]
    );
}

/// The crates on disk are every folder with a manifest under `crates/` and `tools/`, and nothing inside one.
///
/// Scenario: the disk holds a crate in `crates/formats` with a second manifest under its `examples/`, a manifest under `crates/target/`, one under a folder whose name opens with a dot, one under `docs/`, and the tool.
///
/// Expected behavior:
/// - the crates found are `crates/formats` and `tools/xtask`, in order;
/// - the folder inside a crate, `target`, the dotted folder and the folder outside both roots add none.
#[test]
fn the_crates_on_disk_are_the_folders_with_a_manifest_and_nothing_inside_one() {
    let fake = Fake::clean()
        .with_file("/r/crates/formats/Cargo.toml", "")
        .with_file("/r/crates/formats/examples/inner/Cargo.toml", "")
        .with_file("/r/crates/target/package/built/Cargo.toml", "")
        .with_file("/r/crates/.cache/kept/Cargo.toml", "")
        .with_file("/r/docs/sample/Cargo.toml", "");

    let found = xtask::map::workspace::on_disk(&fake, std::path::Path::new("/r"));

    assert_eq!(found, ["crates/formats", "tools/xtask"]);
}

/// A description that lacks a member's dependencies is cargo's failure, and no crate is judged.
///
/// Scenario: on the clean machine, cargo's description of the tool has no `dependencies`.
///
/// Expected behavior:
/// - `verify --fast` exits 2 and prints no finding;
/// - its one failed tool is `cargo`, and says what the description lacks.
#[test]
fn a_description_without_dependencies_is_cargo_s_failure() {
    let description = crate::fake::metadata("0.13.6").replace(r#""dependencies":[],"#, "");
    let fake = Fake::clean().answering("cargo metadata", crate::fake::exits(0, &description));

    let run = run("verify --fast", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `cargo` failed: What `cargo metadata` printed cannot be read: no `dependencies`. — fix: Run `cargo metadata --format-version 1 --no-deps` alone, and correct the manifest that it names."
        ]
    );
}

/// A finding of the map is the same fields in each format.
///
/// Scenario: the stand-in of `MAP-004`, whose first finding is at line 16 of the manifest of `facts`, is judged with `--format json` and with `--format github`.
///
/// Expected behavior:
/// - as JSON, the first line is one object whose `lint`, `path` and `line` are `MAP-004`, the manifest and 16, with the message and the fix that the text form prints;
/// - for GitHub, the first line is an error annotation on that file and line, titled `MAP-004`.
#[test]
fn a_finding_of_the_map_is_the_same_fields_in_each_format() {
    let (fake, printed) = planted(include_str!("../cases/map/map-004.txt"));
    let (message, fix) = printed[0]
        .split_once(": ")
        .and_then(|(_, rest)| rest.split_once(" — fix: "))
        .expect("a finding has a message and a fix");

    let json = run("verify --fast --format json", &fake);
    let github = run("verify --fast --format github", &fake);

    assert_eq!(json.exit, Exit::Findings);
    assert_eq!(
        json.out[0],
        format!(
            r#"{{"fix":"{fix}","line":16,"lint":"MAP-004","message":"{message}","path":"crates/contexts/engine/domain/facts/Cargo.toml"}}"#
        )
    );
    assert_eq!(github.exit, Exit::Findings);
    assert_eq!(
        github.out[0],
        format!(
            "::error file=crates/contexts/engine/domain/facts/Cargo.toml,line=16,title=MAP-004::{message} — fix: {fix}"
        )
    );
}
