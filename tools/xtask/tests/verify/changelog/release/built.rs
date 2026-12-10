// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a release writes, on machines built by hand: each file whole, each
//! number where it is stated, the lock files, and a release that gathers no
//! file.

use xtask::finding::Exit;

use super::machine::{Watched, ran};
use super::stand_in::{LICENCE, TOP, tree, waiting, with_python};
use crate::fake::Fake;

/// Returns the command line of each program that `fake` was asked to start for the lock files, in order.
fn lock_programs(fake: &Fake) -> Vec<String> {
    fake.lines("")
        .into_iter()
        .filter(|line| {
            ["cargo update", "uv lock", "cargo metadata --locked"]
                .iter()
                .any(|start| line.starts_with(start))
        })
        .collect()
}

/// A patch writes its entry, the page and each file that states a number, and brings both lock files in line.
///
/// Scenario: the tree holds a workspace with the Python member: the entry of `0.1.0`, one waiting file of the kind `fixed`, the product at `0.1.0` in the root's manifest, the crate `cli` and the root's requirement on it at `0.0.1`, and the Python package's three places at `0.1.0`. The tool is started with `PYO3_CONFIG_FILE` set; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean and prints the entry of `0.1.1` as one line of JSON, written out here;
/// - it writes six files, in this order, each the text written out here: the entry, the page with `0.1.1` above `0.1.0`, the root's manifest with the product at `0.1.1` and the requirement at `0.0.2`, the crate's manifest at `0.0.2`, and the Python package's two files at `0.1.1`;
/// - it removes the one waiting file, and writes neither the program's own manifest nor any other file;
/// - it then starts four programs, in this order: `cargo update --workspace`, `uv lock`, `cargo metadata --locked --format-version 1` and `uv lock --check`; cargo without `PYO3_CONFIG_FILE`, and uv in `python/`;
/// - its note says what it did.
#[test]
fn a_patch_writes_each_number_where_it_is_stated_and_brings_the_lock_files_in_line() {
    let fake = with_python(tree()).with_var("PYO3_CONFIG_FILE", "/r/pyo3.txt");
    let machine = Watched::over(&fake);

    let run = ran("release --day 2026-11-28", &machine);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.out,
        [
            "{\"format_version\":1,\"version\":\"0.1.1\",\"day\":\"2026-11-28\",\"changes\":[{\"name\":\"a-fix\",\"kind\":\"fixed\",\"breaks\":false,\"surfaces\":[\"output.v1\"],\"text\":\"A refusal names its option.\"}]}"
        ]
    );
    assert_eq!(
        machine.wrote(),
        [
            (
                "/r/releases/0.1.1.toml".to_owned(),
                format!(
                    "{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n\n[[change]]\nname = \"a-fix\"\nkind = \"fixed\"\nbreaks = false\nsurfaces = [\"output.v1\"]\ntext = \"A refusal names its option.\"\n"
                )
            ),
            (
                "/r/CHANGELOG.md".to_owned(),
                format!(
                    "{TOP}\n## 0.1.1 - 2026-11-28\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
                )
            ),
            (
                "/r/Cargo.toml".to_owned(),
                "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.1\"\n\n[workspace.dependencies]\ncli = { package = \"ordy-cli\", path = \"crates/faces/cli\", version = \"0.0.2\" }\n".to_owned()
            ),
            (
                "/r/crates/faces/cli/Cargo.toml".to_owned(),
                "[package]\nname = \"ordy-cli\"\nversion = \"0.0.2\"\n".to_owned()
            ),
            (
                "/r/python/pyproject.toml".to_owned(),
                "[project]\nname = \"ordy-api\"\nversion = \"0.1.1\"\ndependencies = [\"ordy==0.1.1\"]\n".to_owned()
            ),
            (
                "/r/python/src/ordy/version.py".to_owned(),
                "VERSION: Final = \"0.1.1\"\n".to_owned()
            ),
        ]
    );
    assert_eq!(machine.removed(), ["/r/changes/a-fix.toml"]);
    let started = lock_programs(&fake);
    assert_eq!(
        started,
        [
            "cargo update --workspace",
            "uv lock",
            "cargo metadata --locked --format-version 1",
            "uv lock --check"
        ]
    );
    assert_eq!(fake.found("cargo update", "PYO3_CONFIG_FILE"), [None]);
    assert_eq!(
        fake.found("cargo metadata --locked", "PYO3_CONFIG_FILE"),
        [None]
    );
    assert_eq!(
        fake.folders("uv lock"),
        [
            std::path::PathBuf::from("/r/python"),
            std::path::PathBuf::from("/r/python")
        ]
    );
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 1 file(s) of `changes/` into `releases/0.1.1.toml` for 2026-11-28, wrote `CHANGELOG.md`, raised the program from `0.1.0` to `0.1.1` in 4 file(s), and found the lock files in line."
        ]
    );
}

/// An alpha is written as a release is, with the product's version in Cargo's spelling in the manifest and in Python's in the Python package, and the page says that it is an alpha.
///
/// Scenario: the tree is the one of the patch above, with the Python member; `release --day 2026-11-28 --alpha` runs.
///
/// Expected behavior:
/// - it exits clean and prints the entry of `0.1.1-alpha.1`, which gathered the one waiting file;
/// - it writes `releases/0.1.1-alpha.1.toml`, then the page, whose heading of `0.1.1-alpha.1` is followed by the line that says what an alpha promises, written out here;
/// - the root's manifest states the product at `0.1.1-alpha.1` and the requirement at `0.0.2`, and the Python package's two files state `0.1.1a1`;
/// - it removes the one waiting file.
#[test]
fn an_alpha_is_written_as_a_release_with_each_place_in_its_own_spelling() {
    let fake = with_python(tree());
    let machine = Watched::over(&fake);

    let run = ran("release --day 2026-11-28 --alpha", &machine);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.out,
        [
            "{\"format_version\":1,\"version\":\"0.1.1-alpha.1\",\"day\":\"2026-11-28\",\"changes\":[{\"name\":\"a-fix\",\"kind\":\"fixed\",\"breaks\":false,\"surfaces\":[\"output.v1\"],\"text\":\"A refusal names its option.\"}]}"
        ]
    );
    let wrote = machine.wrote();
    let paths: Vec<&str> = wrote.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "/r/releases/0.1.1-alpha.1.toml",
            "/r/CHANGELOG.md",
            "/r/Cargo.toml",
            "/r/crates/faces/cli/Cargo.toml",
            "/r/python/pyproject.toml",
            "/r/python/src/ordy/version.py"
        ]
    );
    assert_eq!(
        wrote[1].1,
        format!(
            "{TOP}\n## 0.1.1-alpha.1 - 2026-11-28\n\nAn alpha: it promises nothing beyond what its reference pages state, and every surface is in preview.\n\n### Fixed\n\n- A refusal names its option. [`output.v1`]\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
        )
    );
    assert_eq!(
        wrote[2].1,
        "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.1-alpha.1\"\n\n[workspace.dependencies]\ncli = { package = \"ordy-cli\", path = \"crates/faces/cli\", version = \"0.0.2\" }\n"
    );
    assert_eq!(
        wrote[4].1,
        "[project]\nname = \"ordy-api\"\nversion = \"0.1.1a1\"\ndependencies = [\"ordy==0.1.1a1\"]\n"
    );
    assert_eq!(wrote[5].1, "VERSION: Final = \"0.1.1a1\"\n");
    assert_eq!(machine.removed(), ["/r/changes/a-fix.toml"]);
}

/// A tree with no Python member starts cargo alone, and a minor raises N by one as a patch does.
///
/// Scenario: the tree is the same without the Python member, and its waiting file states `breaks = true`; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean, and writes the entry of `0.2.0`, the page, and the root's and the crate's manifests, in that order;
/// - the root's manifest states the product at `0.2.0` and the requirement at `0.0.2`;
/// - it starts `cargo update --workspace` and `cargo metadata --locked --format-version 1`, and no `uv`.
#[test]
fn a_tree_with_no_python_member_starts_cargo_alone_and_a_minor_raises_n_by_one() {
    let fake = tree().with_file(
        "/r/changes/a-fix.toml",
        &waiting("output.v1").replace("breaks = false", "breaks = true"),
    );
    let machine = Watched::over(&fake);

    let run = ran("release --day 2026-11-28", &machine);

    assert_eq!(run.exit, Exit::Clean);
    let wrote = machine.wrote();
    let paths: Vec<&str> = wrote.iter().map(|(path, _)| path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "/r/releases/0.2.0.toml",
            "/r/CHANGELOG.md",
            "/r/Cargo.toml",
            "/r/crates/faces/cli/Cargo.toml"
        ]
    );
    assert_eq!(
        wrote[2].1,
        "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.2.0\"\n\n[workspace.dependencies]\ncli = { package = \"ordy-cli\", path = \"crates/faces/cli\", version = \"0.0.2\" }\n"
    );
    assert!(fake.ran("cargo update --workspace"));
    assert!(fake.ran("cargo metadata --locked --format-version 1"));
    assert_eq!(fake.lines("uv lock"), Vec::<String>::new());
}

/// A program whose own manifest states its version is raised there, and the root's product is left.
///
/// Scenario: the tree is the same, but the program's manifest states `version = "0.4.2"` itself, the newest entry is of `0.4.2`, and a file waits that breaks; `release --day 2026-11-28` runs.
///
/// Expected behavior:
/// - it exits clean, and its note says that the program was raised from `0.4.2` to `0.5.0`;
/// - it writes the program's manifest with `version = "0.5.0"`;
/// - the root's manifest that it writes keeps `version = "0.1.0"` under `[workspace.package]`, and states the requirement at `0.0.2`.
#[test]
fn a_program_whose_own_manifest_states_its_version_is_raised_there() {
    let fake = tree()
        .with_file(
            "/r/crates/hosts/ordy/Cargo.toml",
            "[package]\nname = \"ordy\"\nversion = \"0.4.2\"\n",
        )
        .with_file(
            "/r/releases/0.4.2.toml",
            &format!("{LICENCE}version = \"0.4.2\"\nday = \"2026-11-22\"\n"),
        )
        .with_file(
            "/r/CHANGELOG.md",
            &format!(
                "{TOP}\n## 0.4.2 - 2026-11-22\n\nNo surface changed.\n\n## 0.1.0 - 2026-11-21\n\nNo surface changed.\n"
            ),
        )
        .with_file(
            "/r/changes/a-fix.toml",
            &waiting("output.v1").replace("breaks = false", "breaks = true"),
        );
    let machine = Watched::over(&fake);

    let run = ran("release --day 2026-11-28", &machine);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.err,
        [
            "note: `release` gathered 1 file(s) of `changes/` into `releases/0.5.0.toml` for 2026-11-28, wrote `CHANGELOG.md`, raised the program from `0.4.2` to `0.5.0` in 3 file(s), and found the lock files in line."
        ]
    );
    let wrote = machine.wrote();
    let text = |path: &str| {
        wrote
            .iter()
            .find(|(file, _)| file == path)
            .map(|(_, text)| text.as_str())
    };
    assert_eq!(
        text("/r/crates/hosts/ordy/Cargo.toml"),
        Some("[package]\nname = \"ordy\"\nversion = \"0.5.0\"\n")
    );
    assert_eq!(
        text("/r/Cargo.toml"),
        Some(
            "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.1.0\"\n\n[workspace.dependencies]\ncli = { package = \"ordy-cli\", path = \"crates/faces/cli\", version = \"0.0.2\" }\n"
        )
    );
}

/// With `--empty` a release gathers no file, and its entry holds no change.
///
/// Scenario: the tree holds the entry of `0.1.0` and no waiting file; `release --day 2026-11-28 --empty` runs.
///
/// Expected behavior:
/// - it exits clean and prints the entry of `0.1.1` with no change;
/// - it writes `releases/0.1.1.toml` with the licence's line, the version and the day alone;
/// - the page that it writes says under each of the two versions that no surface changed;
/// - it removes no file.
#[test]
fn with_empty_a_release_gathers_no_file_and_its_entry_holds_no_change() {
    let mut fake = tree();
    fake.files
        .retain(|(path, _)| !path.starts_with("/r/changes"));
    let machine = Watched::over(&fake);

    let run = ran("release --day 2026-11-28 --empty", &machine);

    assert_eq!(run.exit, Exit::Clean);
    assert_eq!(
        run.out,
        ["{\"format_version\":1,\"version\":\"0.1.1\",\"day\":\"2026-11-28\",\"changes\":[]}"]
    );
    let wrote = machine.wrote();
    assert_eq!(
        wrote[0],
        (
            "/r/releases/0.1.1.toml".to_owned(),
            format!("{LICENCE}version = \"0.1.1\"\nday = \"2026-11-28\"\n")
        )
    );
    assert_eq!(wrote[1].1.matches("\nNo surface changed.\n").count(), 2);
    assert_eq!(machine.removed(), Vec::<String>::new());
}

/// A release may gather a file of the kind `removed` that names a surface which a release held, and no other name that the table lacks.
///
/// Scenario: the entry of `0.1.0` holds one change that names the surface `records.v1`, which the table no longer holds. The waiting file is of the kind `removed`; it names `records.v1`, and then `records.v9`, which no release held.
///
/// Expected behavior:
/// - with `records.v1` the release exits clean, and its entry holds the change;
/// - with `records.v9` it exits with one `CHANGE-001` finding at line 4 of the waiting file, and writes nothing.
#[test]
fn a_release_gathers_a_removal_of_a_surface_that_a_release_held() {
    let held = format!(
        "{LICENCE}version = \"0.1.0\"\nday = \"2026-11-21\"\n\n[[change]]\nname = \"records\"\nkind = \"added\"\nbreaks = false\nsurfaces = [\"records.v1\"]\ntext = \"Records are written.\"\n"
    );
    let removal = |surface: &str| {
        tree()
            .with_file("/r/releases/0.1.0.toml", &held)
            .with_file(
                "/r/CHANGELOG.md",
                &format!(
                    "{TOP}\n## 0.1.0 - 2026-11-21\n\n### Added\n\n- Records are written. [`records.v1`]\n"
                ),
            )
            .with_file(
                "/r/changes/a-fix.toml",
                &waiting(surface)
                    .replace("\"fixed\"", "\"removed\"")
                    .replace("breaks = false", "breaks = true"),
            )
    };
    let released = removal("records.v1");
    let mistyped = removal("records.v9");
    let (first, second) = (Watched::over(&released), Watched::over(&mistyped));

    let gathered = ran("release --day 2026-11-28", &first);
    let refused = ran("release --day 2026-11-28", &second);

    assert_eq!(gathered.exit, Exit::Clean);
    assert!(
        first.wrote()[0]
            .1
            .contains("kind = \"removed\"\nbreaks = true\nsurfaces = [\"records.v1\"]")
    );
    assert_eq!(refused.exit, Exit::Findings);
    assert_eq!(
        crate::fake::heads(&refused.out),
        ["[CHANGE-001] changes/a-fix.toml:4"]
    );
    super::machine::assert_nothing_was_written(&second);
}
