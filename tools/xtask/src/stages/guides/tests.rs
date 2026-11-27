// SPDX-License-Identifier: MIT OR Apache-2.0
//! The hubs that a change's scope judges, the paths that wake the stage,
//! and what the prose of a guide says.

use super::stage::said;
use super::{Guides, NO_COMMIT, Scope, watched};
use crate::changed::{Change, Changed};
use crate::context::Context;
use crate::stage::Stage;
use crate::stages::guides::roster::{Guide, Kind};
use crate::stages::guides::stub::context;
use crate::stages::guides::tree::Tree;
use std::collections::BTreeSet;

/// A change judges the hubs above each changed path, and an unknown one, or one in a repository with no commit, every hub.
///
/// Scenario: one source file four folders deep changed against `main`; then the changed set is unknown; then the repository holds no commit.
///
/// Expected behavior:
/// - the root and each of the four folders above the file are judged, and another row and `tools` are not;
/// - a change of no path judges the root alone;
/// - an unknown changed set, and a repository with no commit, judge every hub.
#[test]
fn a_change_judges_the_hubs_above_each_path_and_an_unknown_one_every_hub() {
    let known = |from: &str, paths: &[&str]| Change::Known {
        base: "main".to_owned(),
        from: from.to_owned(),
        paths: paths
            .iter()
            .map(|path| Changed {
                path: (*path).to_owned(),
                deleted: false,
            })
            .collect(),
    };
    let scope = Scope::of(&known("0123", &["crates/faces/cli/src/lib.rs"]));

    for folder in [
        "",
        "crates",
        "crates/faces",
        "crates/faces/cli",
        "crates/faces/cli/src",
    ] {
        assert!(scope.covers(folder), "{folder}");
    }
    assert!(!scope.covers("crates/formats") && !scope.covers("tools"));
    let nothing = Scope::of(&known("0123", &[]));
    assert!(nothing.covers("") && !nothing.covers("crates"));
    assert_eq!(Scope::of(&Change::Unknown(String::new())), Scope::All);
    assert_eq!(Scope::of(&known(NO_COMMIT, &[])), Scope::All);
    assert!(Scope::All.covers("tools"));
}

/// What a guide's text says is judged in the hubs that the change judges and in every guide that is no hub, and in no hub out of scope.
///
/// Scenario: the hubs of `tools` and of `docs`, and a pattern, each hold a date in their prose and prescribe `cargo test` in a fenced block; the change judges the root and `tools`.
///
/// Expected behavior:
/// - four findings: the date and the run in the pattern, and the date and the run in the hub of `tools`;
/// - the hub of `docs`, out of scope, gives none.
#[test]
fn what_a_guide_says_is_judged_in_the_hubs_in_scope_and_in_every_other_guide() {
    let text = "A part, since 2026-11-20.\n\n```sh\ncargo test\n```\n";
    let mut tree = Tree::default();
    for folder in ["tools", "docs"] {
        tree.hubs.insert(folder.to_owned(), text.to_owned());
    }
    let pattern = Guide {
        path: ".agents/patterns/one-value.md".to_owned(),
        kind: Kind::Pattern,
        text: text.to_owned(),
    };
    let scope = Scope::Owners(BTreeSet::from([String::new(), "tools".to_owned()]));

    let mut places: Vec<String> = said(&tree, &scope, &[pattern])
        .iter()
        .map(|finding| format!("[{}] {}:{}", finding.lint, finding.path, finding.line))
        .collect();
    places.sort();

    assert_eq!(
        places,
        [
            "[GUIDE-005] .agents/patterns/one-value.md:1",
            "[GUIDE-005] tools/AGENTS.md:1",
            "[GUIDE-007] .agents/patterns/one-value.md:4",
            "[GUIDE-007] tools/AGENTS.md:4",
        ]
    );
}

/// Whether a path, changed or deleted as the pair says, wakes the stage.
fn wakes((path, deleted): (&str, bool)) -> bool {
    let changed = Changed {
        path: path.to_owned(),
        deleted,
    };
    watched(&changed)
}

/// A hub, a `CLAUDE.md`, the map, a manifest, a Rust file or a deletion wakes the stage.
///
/// Scenario: the root hub, a hub below, a `CLAUDE.md` at the top and one below, the map, the root manifest, a crate's manifest, a crate's root, a source file that is no root, a test file, an example, and a deleted page are each the one changed path.
///
/// Expected behavior:
/// - each wakes the stage.
#[test]
fn a_hub_a_claude_md_the_map_a_manifest_a_rust_file_or_a_deletion_wakes_the_stage() {
    for (path, deleted) in [
        ("AGENTS.md", false),
        ("crates/formats/AGENTS.md", false),
        ("CLAUDE.md", false),
        ("crates/faces/CLAUDE.md", false),
        ("crates/map.toml", false),
        ("Cargo.toml", false),
        ("crates/faces/cli/Cargo.toml", false),
        ("crates/formats/src/lib.rs", false),
        ("crates/formats/src/output/line.rs", false),
        ("tools/xtask/tests/verify/map.rs", false),
        ("crates/formats/examples/schemas.rs", false),
        ("docs/spec/old.md", true),
    ] {
        assert!(wakes((path, deleted)), "{path}");
    }
}

/// A skill, a pattern and a rule card wake the stage too.
///
/// Scenario: a skill's index, a reference of a skill, a script in a skill's folder, a pattern and a rule card are each the one changed path, none deleted.
///
/// Expected behavior:
/// - each wakes the stage.
#[test]
fn a_skill_a_pattern_and_a_rule_card_wake_the_stage() {
    for path in [
        ".agents/skills/writing-tests/SKILL.md",
        ".agents/skills/writing-tests/references/form.md",
        ".agents/skills/writing-tests/run.sh",
        ".agents/patterns/decide-apart-from-apply.md",
        ".claude/rules/landing.md",
    ] {
        assert!(wakes((path, false)), "{path}");
    }
}

/// A skill and a command file of a harness wake the stage too.
///
/// Scenario: the link that a harness reads the skills through, a file under it, and a command file of the harness are each the one changed path, none deleted.
///
/// Expected behavior:
/// - each wakes the stage.
#[test]
fn a_skill_and_a_command_file_of_a_harness_wake_the_stage() {
    for path in [
        ".claude/skills",
        ".claude/skills/guides/SKILL.md",
        ".claude/commands/deploy.md",
    ] {
        assert!(wakes((path, false)), "{path}");
    }
}

/// A Python source of the member wakes the stage, and no other Python file does.
///
/// Scenario: a module of the member, a test file of it and a stub of it are each the one changed path; then a Python file under `tools/` and one of a copy under `upstream/`.
///
/// Expected behavior:
/// - each of the member's three wakes the stage: the member's hub may state a name that the file defines;
/// - the two others do not.
#[test]
fn a_python_source_of_the_member_wakes_the_stage_and_no_other_python_file() {
    for path in [
        "python/src/ordy/version.py",
        "python/tests/test_version.py",
        "python/src/ordy/_native.pyi",
    ] {
        assert!(wakes((path, false)), "{path}");
    }
    for path in ["tools/probe.py", "upstream/grimp/tests/test_a.py"] {
        assert!(!wakes((path, false)), "{path}");
    }
}

/// Any other file leaves the stage asleep.
///
/// Scenario: a page, the lockfile, Clippy's configuration, a file whose name only ends like a hub's, one whose name only ends like `CLAUDE.md` and one whose name only begins like it, a manifest's namesake and a file whose name only begins like a manifest's, a file whose name only ends like a Rust file's, a file of the tool's sources that is no Rust file, a file of a crate's sources that is no Rust file, a file under `.claude` that is no rule card, a file under `.agents` that is in none of its three folders, two files of the Python member that are no Python source, a Python file under `tools/` and one of a copy under `upstream/` are each the one changed path, none deleted.
///
/// Expected behavior:
/// - none wakes the stage.
#[test]
fn another_file_leaves_the_stage_asleep() {
    for path in [
        "docs/spec/output.md",
        "Cargo.lock",
        "clippy.toml",
        "docs/NOT-AGENTS.md",
        "docs/NOT-CLAUDE.md",
        "docs/CLAUDE.md.txt",
        "crates/formats/NotCargo.toml",
        "crates/formats/Cargo.toml.orig",
        "crates/formats/src/lib.rst",
        "crates/formats/src/notes-rs",
        "tools/xtask/src/rules/sgconfig.yml",
        "crates/formats/src/output/schema.json",
        ".claude/settings.json",
        ".agents/README.md",
        "python/pyproject.toml",
        "python/src/ordy/py.typed",
        "tools/probe.py",
        "upstream/grimp/tests/test_a.py",
    ] {
        assert!(!wakes((path, false)), "{path}");
    }
}

/// The stage's note says which hubs it judged, and that every hub was asked for its holders when the change touches code.
///
/// Scenario: the changed set against `main` holds a hub alone; then a Rust file.
///
/// Expected behavior:
/// - for the hub, the note says that the stage judged the hubs above each changed path and the hubs owed there, and no more;
/// - for the Rust file, it says so, and that what every hub names as holding a rule was judged, since the change touches a Rust or Python file.
#[test]
fn the_note_says_which_hubs_were_judged_and_that_a_change_to_code_asks_every_hub_for_its_holders() {
    let changing = |path: &str| Context {
        change: Change::Known {
            base: "main".to_owned(),
            from: "0123456789ab".to_owned(),
            paths: vec![Changed {
                path: path.to_owned(),
                deleted: false,
            }],
        },
        ..context()
    };

    assert_eq!(
        Guides.detail(&changing("tools/AGENTS.md")).as_deref(),
        Some("It judged the hubs above each changed path, and the hubs owed there.")
    );
    assert_eq!(
        Guides
            .detail(&changing("tools/xtask/src/lib.rs"))
            .as_deref(),
        Some(
            "It judged the hubs above each changed path, and the hubs owed there; and, since the change touches a Rust or Python file, what every hub names as holding a rule."
        )
    );
}
