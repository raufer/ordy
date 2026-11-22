// SPDX-License-Identifier: MIT OR Apache-2.0
//! The held paths, and the file of code owners that names their owner.

use crate::land::held::{holds, paths};

/// The file that names the files that judge a change.
const GOVERNANCE: &str = include_str!("../../../../../GOVERNANCE.md");

/// The file of code owners, in the first of the places that GitHub reads
/// one.
const CODEOWNERS: &str = include_str!("../../../../../.github/CODEOWNERS");

/// The held paths are what `GOVERNANCE.md` names as the files that judge a
/// change, less what that page lets merge as any other change.
///
/// Scenario: the line of `GOVERNANCE.md` that opens "Every change to the
/// files that judge a change" is read from the file itself. Its first
/// sentence and each that opens "So are" list the files; their code spans
/// are the members, less one that opens with `[`, a table of the root
/// `Cargo.toml` that the first names beside it. The exception is read from
/// the page too: the code spans of the line's sentence that says a change
/// "merges as any other does".
///
/// Expected behavior:
/// - two sentences list the files;
/// - the sentence of the exception names `tools/xtask/` alone;
/// - the two name 40 paths and patterns;
/// - the held paths are exactly those 40 less the exception, as a set.
#[test]
fn the_held_paths_are_what_governance_md_names_as_the_files_that_judge_a_change() {
    let line = GOVERNANCE
        .lines()
        .find(|line| line.contains("**Every change to the files that judge a change:**"))
        .expect("the line is there");
    let spans =
        |text: &'static str| -> Vec<&'static str> { text.split('`').skip(1).step_by(2).collect() };
    let sentences: Vec<&'static str> = line.split(". ").collect();
    let listing: Vec<&'static str> = sentences
        .iter()
        .enumerate()
        .filter(|(at, sentence)| *at == 0 || sentence.starts_with("So are"))
        .map(|(_, sentence)| *sentence)
        .collect();
    let exception = sentences
        .iter()
        .find(|sentence| sentence.contains("merges as any other does"))
        .expect("the page states its exception");
    let excepted = spans(exception);
    let mut named: Vec<&str> = listing
        .iter()
        .flat_map(|sentence| spans(sentence))
        .filter(|span| !span.starts_with('['))
        .collect();
    named.sort_unstable();
    named.dedup();
    let count = named.len();
    named.retain(|span| !excepted.contains(span));
    let mut held = paths().to_vec();
    held.sort_unstable();

    assert_eq!(listing.len(), 2);
    assert_eq!(excepted, ["tools/xtask/"]);
    assert_eq!(count, 40);
    assert_eq!(held, named);
}

/// The file of code owners has a line for each held path and no other, and
/// every line names the same one user.
///
/// Scenario: `.github/CODEOWNERS` is read from the file itself, each line
/// that holds more than a comment as its pattern, its first word, and its
/// owners, the words after it. Each held path is spelt as GitHub reads a
/// pattern: one that opens with `**/` as it is, any other behind a `/`,
/// which anchors it at the top of the tree.
///
/// Expected behavior:
/// - every line names the one user `@raufer` alone, and no team, address
///   or other user;
/// - no held path, so spelt, lacks its line;
/// - no line's pattern is other than a held path so spelt;
/// - the patterns are the held paths so spelt, one line for each, in the
///   order of `held::paths`.
#[test]
fn the_file_of_code_owners_has_a_line_for_each_held_path_and_no_other() {
    let lines: Vec<(&str, Vec<&str>)> = CODEOWNERS
        .lines()
        .filter_map(|line| {
            let words: Vec<&str> = line
                .split_whitespace()
                .take_while(|word| !word.starts_with('#'))
                .collect();
            words
                .split_first()
                .map(|(pattern, owners)| (*pattern, owners.to_vec()))
        })
        .collect();
    let patterns: Vec<&str> = lines.iter().map(|(pattern, _)| *pattern).collect();
    let mut owners: Vec<Vec<&str>> = lines.iter().map(|(_, owners)| owners.clone()).collect();
    owners.dedup();
    let spelt: Vec<String> = paths()
        .iter()
        .map(|path| {
            if path.starts_with("**/") {
                (*path).to_owned()
            } else {
                format!("/{path}")
            }
        })
        .collect();
    let lacking: Vec<&str> = spelt
        .iter()
        .map(String::as_str)
        .filter(|path| !patterns.contains(path))
        .collect();
    let other: Vec<&str> = patterns
        .iter()
        .copied()
        .filter(|pattern| !spelt.iter().any(|path| path == pattern))
        .collect();

    assert_eq!(owners, [["@raufer"]]);
    assert_eq!(lacking, Vec::<&str>::new());
    assert_eq!(other, Vec::<&str>::new());
    assert_eq!(patterns, spelt);
}

/// A path is held when it is a held file, lies in a held folder, or bears a
/// held name in any folder.
///
/// Scenario: each held path that is no pattern is asked of itself; then
/// paths beside them: files in held folders, a settings file of each
/// program at the top and deeper, each place of a file of code owners, one
/// deeper, and the page itself; and paths that a held one only begins or
/// resembles.
///
/// Expected behavior:
/// - each held path that opens with no `**/` holds itself;
/// - each of the thirty-five paths of the first list is held;
/// - none of the ten paths of the second list is held, a `conftest.py`
///   among them.
#[test]
fn a_path_is_held_when_it_is_a_held_file_lies_in_a_held_folder_or_bears_a_held_name() {
    for path in paths().iter().filter(|path| !path.starts_with("**/")) {
        assert!(holds(path), "{path}");
    }
    for path in [
        "deny.toml",
        "Cargo.toml",
        ".github/workflows/ci.yml",
        ".perch/rules/a/b.yaml",
        ".claude/hooks/hook.sh",
        ".claude/settings.local.json",
        "clippy.toml",
        "crates/formats/clippy.toml",
        "crates/formats/.clippy.toml",
        "rustfmt.toml",
        "tools/xtask/.rustfmt.toml",
        "rust-toolchain",
        "crates/hosts/importa/rust-toolchain.toml",
        ".cargo/config",
        "crates/formats/.cargo/config.toml",
        ".github/rules.toml",
        ".github/CODEOWNERS",
        "CODEOWNERS",
        "docs/CODEOWNERS",
        "crates/CODEOWNERS",
        "GOVERNANCE.md",
        "python/pyproject.toml",
        "pyproject.toml",
        "python/ruff.toml",
        "python/src/.ruff.toml",
        "python/pyrightconfig.json",
        "python/pytest.ini",
        "python/pytest.toml",
        ".pytest.toml",
        "setup.cfg",
        "python/.importlinter",
        ".config/nextest.toml",
        "tools/xtask/nextest.toml",
        "crates/formats/.claude/settings.json",
        ".mcp.json",
    ] {
        assert!(holds(path), "{path}");
    }
    for path in [
        "crates/formats/Cargo.toml",
        "deny.toml.orig",
        ".github/workflowsx/a.yml",
        "tools/xtask/src/lib.rs",
        "perch.yml",
        "crates/formats/myclippy.toml",
        ".cargo/config.toml.bak",
        "docs/governance.md",
        "python/tests/conftest.py",
        ".config/other.toml",
    ] {
        assert!(!holds(path), "{path}");
    }
}
