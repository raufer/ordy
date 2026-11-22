// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the command refuses before it writes, and what a step that fails
//! says of what it left, on machines built by hand.

use xtask::finding::Exit;

use super::machine::{Watched, assert_nothing_was_written, ran};
use super::stand_in::{ROOT, entry, tree, waiting, with_python};
use crate::fake::{exits, heads, tool_lines};

/// The command refuses, with nothing written, what does not read or does not agree.
///
/// Scenario: seven trees are released, each the stand-in with one thing altered: the waiting file's `kind` is `fix`; the waiting file names `output.v9`; the entry's day is `2026-13-01`; the root's manifest states the product at `0.2.0-rc.1`; the tree holds no table of surfaces; the root's manifest states the product at `0.3.0`, which is not the newest entry's; the tree holds a second entry, of `0.1.1`, whose one change states `breaks = true`, and the product at `0.1.1`.
///
/// Expected behavior:
/// - each run exits with findings and writes nothing;
/// - the first prints the `CHANGE-001` finding of the kind, at line 2 of the file, and the second that of the surface, at its line 4;
/// - the third prints the `CHANGE-003` finding of the entry, the fourth one `[release]` finding at line 5 of the root's manifest, and the fifth one `[surfaces]` finding at the table;
/// - the sixth prints one `CHANGE-003` finding at line 5 of the root's manifest;
/// - the seventh prints one `CHANGE-003` finding at the entry of `0.1.1`.
#[test]
fn the_command_refuses_what_does_not_read_or_does_not_agree_and_writes_nothing() {
    let kind = tree().with_file(
        "/r/changes/a-fix.toml",
        &waiting("output.v1").replace("\"fixed\"", "\"fix\""),
    );
    let surface = tree().with_file("/r/changes/a-fix.toml", &waiting("output.v9"));
    let day = tree().with_file(
        "/r/releases/0.1.0.toml",
        &entry().replace("2026-11-21", "2026-13-01"),
    );
    let pre = tree().with_file(
        "/r/Cargo.toml",
        &ROOT.replace("\"0.1.0\"", "\"0.2.0-rc.1\""),
    );
    let mut bare = tree();
    bare.files
        .retain(|(path, _)| !path.ends_with("surfaces.toml"));
    let ahead = tree().with_file("/r/Cargo.toml", &ROOT.replace("\"0.1.0\"", "\"0.3.0\""));
    let breaking = tree()
        .with_file("/r/Cargo.toml", &ROOT.replace("\"0.1.0\"", "\"0.1.1\""))
        .with_file(
            "/r/releases/0.1.1.toml",
            &format!(
                "{}\n[[change]]\nname = \"drop\"\nkind = \"removed\"\nbreaks = true\nsurfaces = [\"output.v1\"]\ntext = \"The line loses a field.\"\n",
                entry()
                    .replace("\"0.1.0\"", "\"0.1.1\"")
                    .replace("2026-11-21", "2026-11-22")
            ),
        );

    for (fake, head) in [
        (&kind, "[CHANGE-001] changes/a-fix.toml:2"),
        (&surface, "[CHANGE-001] changes/a-fix.toml:4"),
        (&day, "[CHANGE-003] releases/0.1.0.toml:1"),
        (&pre, "[release] Cargo.toml:5"),
        (&bare, "[surfaces] tools/xtask/surfaces.toml:1"),
        (&ahead, "[CHANGE-003] Cargo.toml:5"),
        (&breaking, "[CHANGE-003] releases/0.1.1.toml:1"),
    ] {
        let machine = Watched::over(fake);

        let run = ran("release --day 2026-11-28", &machine);

        assert_eq!(run.exit, Exit::Findings, "{head}");
        assert_eq!(heads(&run.out), [head]);
        assert_nothing_was_written(&machine);
    }
}

/// Only a host takes the workspace's version: a release is refused where another crate does.
///
/// Scenario: the stand-in is released twice more, with one manifest altered: the crate `cli`, which lies under `crates/faces/`, says `version.workspace = true`; then the tool does.
///
/// Expected behavior:
/// - each run exits with findings and writes nothing;
/// - the first prints one `[release]` finding at the manifest of `cli`, and the second one at the tool's.
#[test]
fn a_release_is_refused_where_a_crate_that_is_no_host_takes_the_workspace_s_version() {
    let inheriting = tree().with_file(
        "/r/crates/faces/cli/Cargo.toml",
        "[package]\nname = \"importa-cli\"\nversion.workspace = true\n",
    );
    let tool = tree().with_file(
        "/r/tools/xtask/Cargo.toml",
        "[package]\nname = \"xtask\"\nversion.workspace = true\n",
    );

    for (fake, head) in [
        (&inheriting, "[release] crates/faces/cli/Cargo.toml:1"),
        (&tool, "[release] tools/xtask/Cargo.toml:1"),
    ] {
        let machine = Watched::over(fake);

        let run = ran("release --day 2026-11-28", &machine);

        assert_eq!(run.exit, Exit::Findings, "{head}");
        assert_eq!(heads(&run.out), [head]);
        assert_nothing_was_written(&machine);
    }
}

/// The command gives every finding of what it reads, in the order of the paths.
///
/// Scenario: the stand-in is released with two things altered: the waiting file's `kind` is `fix`, and `CHANGELOG.md` is a symbolic link. The command reads the waiting files before the page.
///
/// Expected behavior:
/// - the run exits with findings and writes nothing;
/// - it prints both findings, the page's first and the waiting file's second, as their paths order them.
#[test]
fn the_command_gives_every_finding_of_what_it_reads_in_the_order_of_the_paths() {
    let fake = tree()
        .with_file(
            "/r/changes/a-fix.toml",
            &waiting("output.v1").replace("\"fixed\"", "\"fix\""),
        )
        .linking("/r/CHANGELOG.md");
    let machine = Watched::over(&fake);

    let run = ran("release --day 2026-11-28", &machine);

    assert_eq!(run.exit, Exit::Findings);
    assert_eq!(
        heads(&run.out),
        [
            "[CHANGE-003] CHANGELOG.md:1",
            "[CHANGE-001] changes/a-fix.toml:2"
        ]
    );
    assert_nothing_was_written(&machine);
}

/// A release is begun on a tree that is as its commit holds it.
///
/// Scenario: the stand-in with the Python member is released on a machine where git says that the root's manifest is altered and that an entry is not tracked; then on one where git names nothing.
///
/// Expected behavior:
/// - git is asked once, about `releases`, `changes`, `CHANGELOG.md`, the two lock files and each file that states a number;
/// - where git names two paths, the run exits with one `[release]` finding at the first, which names both, and writes nothing;
/// - where git names none, the run exits clean.
#[test]
fn a_release_is_begun_on_a_tree_that_is_as_its_commit_holds_it() {
    let dirty = with_python(tree()).answering(
        "git status --porcelain",
        exits(0, " M Cargo.toml\0?? releases/0.1.1.toml\0"),
    );
    let clean = with_python(tree());
    let (first, second) = (Watched::over(&dirty), Watched::over(&clean));

    let refused = ran("release --day 2026-11-28", &first);
    let released = ran("release --day 2026-11-28", &second);

    assert_eq!(
        dirty.lines("git status"),
        [
            "git status --porcelain --no-renames --untracked-files=all -z -- releases changes CHANGELOG.md Cargo.lock python/uv.lock Cargo.toml crates/faces/cli/Cargo.toml python/pyproject.toml python/src/importa/version.py"
        ]
    );
    assert_eq!(refused.exit, Exit::Findings);
    assert_eq!(
        refused.out,
        [
            "[release] Cargo.toml:1: The tree differs from its commit at `Cargo.toml` and `releases/0.1.1.toml`, and a release is begun on a tree whose release data, manifests and lock files are as the commit holds them. — fix: Commit these paths, or restore them to the commit, before the release is prepared; a run that failed says in its own fix how to restore what it left."
        ]
    );
    assert_nothing_was_written(&first);
    assert_eq!(released.exit, Exit::Clean);
}

/// A step that fails names what the run wrote and removed before it, and the commands that restore the tree.
///
/// Scenario: the stand-in with the Python member is released three times, on machines where one step fails: nothing under `releases/` can be written; `CHANGELOG.md` cannot be written; `uv lock --check` ends with code 2.
///
/// Expected behavior:
/// - each run exits 2, prints no line of JSON, and its one line on standard error is a failure of `release`;
/// - the first says that the entry could not be written and that nothing was written or removed before it;
/// - the second names the entry and the waiting file as written or removed, and gives `git checkout HEAD` for the file and `git clean -f` for the entry;
/// - the third names every path that the release wrote or removed, the two lock files among them, and gives `git checkout HEAD` for all that the commit holds and `git clean -f` for the entry.
#[test]
fn a_step_that_fails_names_what_the_run_did_and_how_to_restore_the_tree() {
    let entry = with_python(tree()).unwritable("/r/releases");
    let page = with_python(tree()).unwritable("/r/CHANGELOG.md");
    let lock = with_python(tree()).answering(
        "uv lock --check",
        crate::fake::Answer::Exits(
            2,
            String::new(),
            "error: the lockfile needs to be updated\n".to_owned(),
        ),
    );
    let failed = |fake: &crate::fake::Fake| {
        let run = ran("release --day 2026-11-28", &Watched::over(fake));
        assert_eq!((run.exit, &run.out), (Exit::ToolFailed, &Vec::new()));
        tool_lines(&run.err)
            .iter()
            .map(|line| (*line).to_owned())
            .collect::<Vec<String>>()
    };

    assert_eq!(
        failed(&entry),
        [
            "tool `release` failed: `releases/0.1.1.toml` could not be written: Permission denied. Before it the run wrote and removed nothing. — fix: Mend what the message names; the tree is as its commit holds it."
        ]
    );
    assert_eq!(
        failed(&page),
        [
            "tool `release` failed: `CHANGELOG.md` could not be written: Permission denied. Before it the run wrote or removed `changes/a-fix.toml` and `releases/0.1.1.toml`. — fix: Restore the tree with `git checkout HEAD -- changes/a-fix.toml` and `git clean -f -- releases/0.1.1.toml`: it is then as its commit holds it. Mend what the message names before a release is prepared from that tree."
        ]
    );
    assert_eq!(
        failed(&lock),
        [
            "tool `release` failed: `uv lock --check` did not end with code 0. It printed: Error: the lockfile needs to be updated. Before it the run wrote or removed `changes/a-fix.toml`, `CHANGELOG.md`, `Cargo.toml`, `crates/faces/cli/Cargo.toml`, `python/pyproject.toml`, `python/src/importa/version.py`, `Cargo.lock`, `python/uv.lock` and `releases/0.1.1.toml`. — fix: Restore the tree with `git checkout HEAD -- changes/a-fix.toml CHANGELOG.md Cargo.toml crates/faces/cli/Cargo.toml python/pyproject.toml python/src/importa/version.py Cargo.lock python/uv.lock` and `git clean -f -- releases/0.1.1.toml`: it is then as its commit holds it. Mend what the message names before a release is prepared from that tree."
        ]
    );
}

/// A first release whose step fails gives `git clean` for the page too, which the commit does not hold.
///
/// Scenario: the stand-in holds no entry and no page, and the product at `0.1.0`; it is released on a machine where `cargo metadata --locked` ends with code 101.
///
/// Expected behavior:
/// - the run exits 2, and its failure names the waiting file, the entry and the page;
/// - its fix gives `git checkout HEAD` for the waiting file, and `git clean -f` for the entry and the page.
#[test]
fn a_first_release_whose_step_fails_gives_git_clean_for_the_page_too() {
    let mut fake = tree().answering(
        "cargo metadata --locked",
        crate::fake::Answer::Exits(
            101,
            String::new(),
            "error: the lock file needs to be updated\n".to_owned(),
        ),
    );
    fake.files
        .retain(|(path, _)| !path.starts_with("/r/releases") && !path.ends_with("CHANGELOG.md"));

    let run = ran("release --day 2026-11-28", &Watched::over(&fake));

    assert_eq!(run.exit, Exit::ToolFailed);
    assert_eq!(
        tool_lines(&run.err),
        [
            "tool `release` failed: `cargo metadata --locked --format-version 1` did not end with code 0. It printed: Error: the lock file needs to be updated. Before it the run wrote or removed `changes/a-fix.toml`, `releases/0.1.0.toml` and `CHANGELOG.md`. — fix: Restore the tree with `git checkout HEAD -- changes/a-fix.toml` and `git clean -f -- releases/0.1.0.toml CHANGELOG.md`: it is then as its commit holds it. Mend what the message names before a release is prepared from that tree."
        ]
    );
}

/// The command reads no link: one under `changes/`, one under `releases/`, and the page.
///
/// Scenario: the stand-in is released three times, on machines where one path is a symbolic link: the waiting file; the entry of `0.1.0`; `CHANGELOG.md`.
///
/// Expected behavior:
/// - each run exits with findings and writes nothing;
/// - the first prints one `CHANGE-001` finding at the waiting file, and so gathers no file through the link;
/// - the second prints one `CHANGE-003` finding at the entry, and the third one at the page.
#[test]
fn the_command_reads_no_link() {
    let file = tree().linking("/r/changes/a-fix.toml");
    let entry = tree().linking("/r/releases/0.1.0.toml");
    let page = tree().linking("/r/CHANGELOG.md");

    for (fake, expected) in [
        (
            &file,
            "[CHANGE-001] changes/a-fix.toml:1: `changes/a-fix.toml` is a symbolic link, and a change's file is never read through a link. — fix: Put the file itself at this path, or remove the link.",
        ),
        (
            &entry,
            "[CHANGE-003] releases/0.1.0.toml:1: `releases/0.1.0.toml` is a symbolic link, and a release's data is never read through a link. — fix: Put the file itself at this path.",
        ),
        (
            &page,
            "[CHANGE-003] CHANGELOG.md:1: `CHANGELOG.md` is a symbolic link, and a release's data is never read through a link. — fix: Put the file itself at this path.",
        ),
    ] {
        let machine = Watched::over(fake);

        let run = ran("release --day 2026-11-28", &machine);

        assert_eq!(run.exit, Exit::Findings, "{expected}");
        assert_eq!(run.out, [expected]);
        assert_nothing_was_written(&machine);
    }
}
