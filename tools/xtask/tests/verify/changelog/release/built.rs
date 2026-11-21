// SPDX-License-Identifier: MIT OR Apache-2.0
//! What no recorded run reaches, on machines built by hand: where the
//! program's version is raised, a release that gathers no file, what the
//! command refuses before it writes, a file that cannot be written,
//! `CHANGE-003` in the stage, and a waiting file removed beside an entry
//! that the change does not bring.

use xtask::finding::Exit;

use super::described;
use crate::fake::{Fake, exits, heads, run, tool_lines};

/// The licence's line, as every file of the changelog's data opens.
const LICENCE: &str = concat!("# SPDX-", "License-Identifier: MIT OR Apache-2.0\n");

/// A table of one surface, `output.v1`.
const TABLE: &str = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"crates/formats/schemas/output.v1.json\"]\n";

/// Returns a waiting file of the kind `fixed`, which names `surface` and does not break.
fn waiting(surface: &str) -> String {
    format!(
        "{LICENCE}kind = \"fixed\"\nbreaks = false\nsurfaces = [\"{surface}\"]\ntext = \"A refusal names its option.\"\n"
    )
}

/// Returns the entry of `0.1.0`, of 21 November 2026, which gathered no file.
fn entry() -> String {
    format!("{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n")
}

/// Returns a machine whose tree holds the program, at `0.1.0` in the root's manifest, a table of one surface, the entry of `0.1.0`, and one waiting file that names that surface.
fn tree() -> Fake {
    Fake::clean()
        .answering("cargo metadata", exits(0, &described()))
        .with_file("/r/tools/xtask/surfaces.toml", TABLE)
        .with_file(
            "/r/crates/hosts/importa/Cargo.toml",
            "[package]\nname = \"importa\"\nversion.workspace = true\n",
        )
        .with_file(
            "/r/Cargo.toml",
            "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.0\"\n",
        )
        .with_file("/r/releases/0.1.0.toml", &entry())
        .with_file("/r/changes/a-fix.toml", &waiting("output.v1"))
}

/// Holds that the machine was asked to write none of the files that a release writes, and to remove no waiting file.
fn assert_nothing_was_written(fake: &Fake) {
    for path in [
        "/r/releases/0.1.0.toml",
        "/r/releases/0.1.1.toml",
        "/r/CHANGELOG.md",
        "/r/Cargo.toml",
        "/r/crates/hosts/importa/Cargo.toml",
    ] {
        assert_eq!(fake.written(path), None, "{path}");
    }
    assert!(!fake.removed("/r/changes/a-fix.toml"));
}

/// The entry, the page and the manifest of a patch are written whole, as the page of the policy gives them.
///
/// Scenario: the tree holds the entry of `0.1.0`, which gathered no file, and one waiting file of the kind `fixed`; the program's manifest takes its version from the root's, which states `0.1.0`; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean and prints the entry of `0.1.1` as one line of JSON, written out here;
/// - it writes `releases/0.1.1.toml`: the licence's line, the version, the day and the one change with its name and its four keys;
/// - it writes `CHANGELOG.md`: its top, `0.1.1` with the fix under `### Fixed`, then `0.1.0`, which says that no surface changed;
/// - it writes the root's manifest with `version = "0.1.1"`, not the program's own, and removes the waiting file.
#[test]
fn the_entry_the_page_and_the_manifest_of_a_patch_are_written_whole() {
    let fake = tree();

    let run = run("release --day 2026-11-28", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.out,
        [
            "{\"format_version\":1,\"version\":\"0.1.1\",\"day\":\"2026-11-28\",\"changes\":[{\"name\":\"a-fix\",\"kind\":\"fixed\",\"breaks\":false,\"surfaces\":[\"output.v1\"],\"text\":\"A refusal names its option.\"}]}"
        ]
    );
    assert_eq!(
        fake.written("/r/releases/0.1.1.toml"),
        Some(format!(
            "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n\n[[change]]\nname = \"a-fix\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"A refusal names its option.\"\n"
        ))
    );
    assert_eq!(
        fake.written("/r/CHANGELOG.md").as_deref(),
        Some(
            "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask release` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.1.1 - 2026-11-28\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
        )
    );
    assert_eq!(
        fake.written("/r/Cargo.toml").as_deref(),
        Some("[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.1\"\n")
    );
    assert_eq!(fake.written("/r/crates/hosts/importa/Cargo.toml"), None);
    assert!(fake.removed("/r/changes/a-fix.toml"));
}

/// A program whose own manifest states its version is raised there, and the root's manifest is left.
///
/// Scenario: the tree is the same, but the program's manifest states `version = "0.4.2"` itself, and a file waits that breaks; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean, and its note says that the program was raised from `0.4.2` to `0.5.0` in the program's manifest;
/// - it writes that manifest with `version = "0.5.0"`, and not the root's;
/// - it writes the entry `releases/0.5.0.toml`.
#[test]
fn a_program_whose_own_manifest_states_its_version_is_raised_there() {
    let fake = tree()
        .with_file(
            "/r/crates/hosts/importa/Cargo.toml",
            "[package]\nname = \"importa\"\nversion = \"0.4.2\"\n",
        )
        .with_file(
            "/r/changes/a-fix.toml",
            &waiting("output.v1").replace("breaks = false", "breaks = true"),
        );

    let run = run("release --day 2026-11-28", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 1 file(s) of `changes/` into `releases/0.5.0.toml` for 2026-11-28, wrote `CHANGELOG.md` and raised the program from `0.4.2` to `0.5.0` in `crates/hosts/importa/Cargo.toml`."
        ]
    );
    assert_eq!(
        fake.written("/r/crates/hosts/importa/Cargo.toml")
            .as_deref(),
        Some("[package]\nname = \"importa\"\nversion = \"0.5.0\"\n")
    );
    assert_eq!(fake.written("/r/Cargo.toml"), None);
    assert!(fake.written("/r/releases/0.5.0.toml").is_some());
}

/// With `--empty` a release gathers no file, and its entry holds no change.
///
/// Scenario: the tree holds the entry of `0.1.0` and no waiting file; `release --day 2026-11-28 --empty` runs.
///
/// Expected behavior:
/// - it exits clean and prints the entry of `0.1.1` with no change;
/// - it writes `releases/0.1.1.toml` with the licence's line, the version and the day alone;
/// - the page that it writes says under each of the two versions that no surface changed.
#[test]
fn with_empty_a_release_gathers_no_file_and_its_entry_holds_no_change() {
    let mut fake = tree();
    fake.files
        .retain(|(path, _)| !path.starts_with("/r/changes"));

    let run = run("release --day 2026-11-28 --empty", &fake);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.out,
        ["{\"format_version\":1,\"version\":\"0.1.1\",\"day\":\"2026-11-28\",\"changes\":[]}"]
    );
    assert_eq!(
        fake.written("/r/releases/0.1.1.toml"),
        Some(format!(
            "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n"
        ))
    );
    let page = fake.written("/r/CHANGELOG.md").unwrap_or_default();
    assert_eq!(page.matches("\nNo surface changed.\n").count(), 2);
}

/// The command refuses, with nothing written, a waiting file that has not its form or that names no surface of the table, and an entry that does not read.
///
/// Scenario: three trees are released, each the tree of one entry and one waiting file with one thing altered: the waiting file's `kind` is `fix`; the waiting file names `output.v9`; the entry's day is `2026-13-01`.
///
/// Expected behavior:
/// - each run exits with findings and writes nothing;
/// - the first prints the `CHANGE-001` finding of the kind, at line 2 of the file;
/// - the second prints the `CHANGE-001` finding of the surface, at line 4 of the file;
/// - the third prints the `CHANGE-003` finding of the entry, at its line 1.
#[test]
fn the_command_refuses_what_does_not_read_and_writes_nothing() {
    let kind = tree().with_file(
        "/r/changes/a-fix.toml",
        &waiting("output.v1").replace("\"fixed\"", "\"fix\""),
    );
    let surface = tree().with_file("/r/changes/a-fix.toml", &waiting("output.v9"));
    let day = tree().with_file(
        "/r/releases/0.1.0.toml",
        &entry().replace("2026-11-21", "2026-13-01"),
    );

    for (fake, head) in [
        (&kind, "[CHANGE-001] changes/a-fix.toml:2"),
        (&surface, "[CHANGE-001] changes/a-fix.toml:4"),
        (&day, "[CHANGE-003] releases/0.1.0.toml:1"),
    ] {
        let run = run("release --day 2026-11-28", fake);

        assert_eq!(run.exit, Exit::Findings, "{head}");
        assert_eq!(heads(&run.out), [head]);
        assert_nothing_was_written(fake);
    }
}

/// A tree that states no version for the program, or holds no table of surfaces, is refused with nothing written.
///
/// Scenario: the tree of one entry and one waiting file is released twice more: with a root's manifest that states `version = "0.2.0-rc.1"`; and with no table of surfaces.
///
/// Expected behavior:
/// - each run exits with findings and writes nothing;
/// - the first prints one `[release]` finding at line 5 of the root's manifest, where the version is;
/// - the second prints one `[surfaces]` finding at the table.
#[test]
fn a_tree_that_states_no_version_or_holds_no_table_is_refused() {
    let pre = tree().with_file(
        "/r/Cargo.toml",
        "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.2.0-rc.1\"\n",
    );
    let mut bare = tree();
    bare.files
        .retain(|(path, _)| !path.ends_with("surfaces.toml"));

    for (fake, head) in [
        (&pre, "[release] Cargo.toml:5"),
        (&bare, "[surfaces] tools/xtask/surfaces.toml:1"),
    ] {
        let run = run("release --day 2026-11-28", fake);

        assert_eq!(run.exit, Exit::Findings, "{head}");
        assert_eq!(heads(&run.out), [head]);
        assert_nothing_was_written(fake);
    }
}

/// A file that cannot be written is the command's own failure.
///
/// Scenario: the tree of one entry and one waiting file is released on a machine where nothing under `releases/` can be written.
///
/// Expected behavior:
/// - it exits 2 and prints no finding and no line of JSON;
/// - standard error holds one line of a failed tool, `release`, which names the entry that could not be written;
/// - the waiting file is not removed, and no page is written.
#[test]
fn a_file_that_cannot_be_written_is_the_command_s_own_failure() {
    let fake = tree().unwritable("/r/releases");

    let run = run("release --day 2026-11-28", &fake);

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(run.out, Vec::<String>::new());
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `release` failed: `releases/0.1.1.toml` could not be written: Permission denied. — fix: Make the repository's folders writable, restore the tree with git, and run the command again."
        ]
    );
    assert!(!fake.removed("/r/changes/a-fix.toml"));
    assert_eq!(fake.written("/r/CHANGELOG.md"), None);
}

/// The stage finds a page with no entry, an entry that does not read, and what is no entry under `releases/`.
///
/// Scenario: `verify --fast` runs on the clean machine with one thing added each time: `CHANGELOG.md` and no entry; an entry named `0.1.0.toml` that states the version `0.1.1`; a folder under `releases/`, which is no file of text; and, as a control, the entry of `0.1.0` with the page that it gives and a file `.DS_Store` beside the entry.
///
/// Expected behavior:
/// - the first prints one `CHANGE-003` finding at line 1 of `CHANGELOG.md`;
/// - the second prints one at line 1 of the entry, and the third one at line 1 of the folder;
/// - the control prints nothing.
#[test]
fn the_stage_finds_a_page_with_no_entry_and_an_entry_that_does_not_read() {
    let page = "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask release` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n";
    let alone = Fake::clean().with_file("/r/CHANGELOG.md", page);
    let misnamed = Fake::clean().with_file(
        "/r/releases/0.1.0.toml",
        &entry().replace("\"0.1.0\"", "\"0.1.1\""),
    );
    let folder = Fake::clean().with_file("/r/releases/old/0.1.0.toml", &entry());
    let control = Fake::clean()
        .with_file("/r/releases/0.1.0.toml", &entry())
        .with_file("/r/releases/.DS_Store", "\u{1}")
        .with_file("/r/CHANGELOG.md", page);
    let found = |fake: &Fake| heads(&run("verify --fast", fake).out);

    assert_eq!(found(&alone), ["[CHANGE-003] CHANGELOG.md:1"]);
    assert_eq!(found(&misnamed), ["[CHANGE-003] releases/0.1.0.toml:1"]);
    assert_eq!(found(&folder), ["[CHANGE-003] releases/old:1"]);
    assert_eq!(found(&control), Vec::<String>::new());
}

/// The removal of a waiting file is a release's only when the change brings the entry that gathers it.
///
/// Scenario: in git, the tree holds the entry of `0.1.0`, which gathered the file `a-fix` as it was said, and the page that the entry gives; the change against `main` removes `changes/a-fix.toml`, which the base held with those same words. First the change does not touch the entry; then the entry and the page are files of the change.
///
/// Expected behavior:
/// - where the change does not touch the entry: one `CHANGE-002` finding, at the file removed;
/// - where the entry is the change's: the run prints nothing.
#[test]
fn the_removal_of_a_waiting_file_is_a_release_s_only_with_the_entry_that_gathers_it() {
    let table = "[[surface]]\nname = \"output.v1\"\ntier = \"stable\"\nfiles = [\"a/*.json\"]\n";
    let entry = format!(
        "{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n\n[[change]]\nname = \"a-fix\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"A refusal names its option.\"\n"
    );
    let page = "# Changelog\n\nEach release of importa and what it changed on a surface, newest first. `cargo xtask release` writes this file from the entries under `releases/`, and nobody edits it. [The versioning policy](docs/versioning.md) says what a version promises.\n\n## 0.1.0 - 2026-11-21\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n";
    let machine = |untracked: &str| {
        Fake::clean()
            .in_git("D\0changes/a-fix.toml\0", untracked)
            .with_file("/r/tools/xtask/surfaces.toml", table)
            .with_file("/r/a/one.json", "{}\n")
            .with_file("/r/releases/0.1.0.toml", &entry)
            .with_file("/r/CHANGELOG.md", page)
            .answering(
                "git ls-tree -r -z --name-only",
                exits(0, "changes/a-fix.toml\0"),
            )
            .answering(
                "git show 0123456789ab:./changes/a-fix.toml",
                exits(0, &waiting("output.v1")),
            )
    };

    let beside = run("verify --fast", &machine(""));
    let brought = run(
        "verify --fast",
        &machine("releases/0.1.0.toml\0CHANGELOG.md\0"),
    );

    assert_eq!(heads(&beside.out), ["[CHANGE-002] changes/a-fix.toml:1"]);
    assert_eq!(brought.out, Vec::<String>::new());
}
