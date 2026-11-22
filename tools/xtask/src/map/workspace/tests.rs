// SPDX-License-Identifier: MIT OR Apache-2.0
//! A crate's word and name, the line that declares a dependency, the entries
//! of `members`, and cargo's description of a member.

use super::{Dependency, Section, declared_at, entries, members, published, word};
use std::path::Path;

fn dependency(key: &str, section: Section) -> Dependency {
    Dependency {
        name: key.to_owned(),
        key: key.to_owned(),
        section,
        folder: None,
        target: None,
    }
}

/// A crate's word is its name less the product's prefix, and a folder gives the name back.
///
/// Scenario: the names `importa-formats`, `importa` and `xtask` are each cut to a word, and the folders `formats` and `importa` each give a name.
///
/// Expected behavior:
/// - the words are `formats`, `importa` and `xtask`;
/// - the folder `formats` is named `importa-formats`, and the folder `importa`, the program's, `importa` alone.
#[test]
fn a_word_is_a_name_less_the_prefix_and_a_folder_gives_the_name() {
    assert_eq!(word("importa-formats"), "formats");
    assert_eq!(word("importa"), "importa");
    assert_eq!(word("xtask"), "xtask");
    assert_eq!(published("formats"), "importa-formats");
    assert_eq!(published("importa"), "importa");
}

/// A dependency is found on the line of its own section.
///
/// Scenario: a manifest declares `facts` for its tests on line 5 and for its own code on line 8, and declares nothing for its build script.
///
/// Expected behavior:
/// - the normal dependency is on line 8, the tests' on line 5;
/// - the build script's, which the manifest does not declare, falls on line 1.
#[test]
fn a_dependency_is_found_in_its_own_section() {
    let manifest = "[package]\nname = \"graph\"\n\n[dev-dependencies]\nfacts = { path = \"x\" }\n\n[dependencies]\nfacts.workspace = true\n";

    assert_eq!(
        declared_at(manifest, &dependency("facts", Section::Normal)),
        8
    );
    assert_eq!(
        declared_at(manifest, &dependency("facts", Section::Tests)),
        5
    );
    assert_eq!(
        declared_at(manifest, &dependency("facts", Section::Build)),
        1
    );
}

/// A renamed dependency is found at the key that declares it.
///
/// Scenario: line 6 of a manifest declares the crate `importa-formats` under the key `formats`.
///
/// Expected behavior:
/// - the dependency is on line 6, where its key is, whatever its crate is named.
#[test]
fn a_renamed_dependency_is_found_at_its_key_not_its_name() {
    let manifest = "[package]\nname = \"cli\"\n\n[dependencies]\nrun = { path = \"z\" }\nformats = { path = \"y\", package = \"importa-formats\" }\n";
    let renamed = Dependency {
        name: "importa-formats".to_owned(),
        key: "formats".to_owned(),
        section: Section::Normal,
        folder: None,
        target: None,
    };

    assert_eq!(declared_at(manifest, &renamed), 6);
}

/// A dependency declared as a table of its own, or under a target, is found where cargo says it is declared.
///
/// Scenario: a manifest declares `facts` as `[dependencies.facts]` on line 4, `formats` for the tests of `cfg(unix)` on line 8, and `fold` twice: for `cfg(unix)` on line 11 and for `cfg(windows)` on line 14.
///
/// Expected behavior:
/// - `facts` is on line 4, and `formats`, with its target, on line 8;
/// - each declaration of `fold` is on its own line, by its target;
/// - with no target, or with a target that the manifest does not hold, a dependency declared under a target alone falls on line 1;
/// - and so does `facts` when cargo names a target that the manifest does not hold: its line at the top is not taken for it.
#[test]
fn a_dependency_declared_as_a_table_or_under_a_target_is_found() {
    let manifest = "[package]\nname = \"graph\"\n\n[dependencies.facts]\npath = \"x\"\n\n[target.'cfg(unix)'.dev-dependencies]\nformats = { path = \"y\" }\n\n[target.'cfg(unix)'.dependencies]\nfold = { path = \"z\" }\n\n[target.'cfg(windows)'.dependencies]\nfold = { path = \"z\" }\n";
    let under = |key: &str, section, target: &str| Dependency {
        target: Some(target.to_owned()),
        ..dependency(key, section)
    };

    assert_eq!(
        declared_at(manifest, &dependency("facts", Section::Normal)),
        4
    );
    assert_eq!(
        declared_at(manifest, &under("formats", Section::Tests, "cfg(unix)")),
        8
    );
    assert_eq!(
        declared_at(manifest, &under("fold", Section::Normal, "cfg(unix)")),
        11
    );
    assert_eq!(
        declared_at(manifest, &under("fold", Section::Normal, "cfg(windows)")),
        14
    );
    assert_eq!(
        declared_at(manifest, &dependency("fold", Section::Normal)),
        1
    );
    assert_eq!(
        declared_at(
            manifest,
            &under("fold", Section::Normal, "cfg(target_os = \"none\")")
        ),
        1
    );
    assert_eq!(
        declared_at(
            manifest,
            &under("facts", Section::Normal, "cfg(target_os = \"none\")")
        ),
        1
    );
}

/// A target is found by cargo's spelling of it, and else by the one that differs in white space alone.
///
/// Scenario: a manifest declares `paths` under three targets, on lines 5, 8 and 11, each spelled otherwise than cargo prints it: `cfg(target_os="linux")`, `cfg(all(unix,not(target_os="macos")))` and `cfg( unix )`; cargo names them `cfg(target_os = "linux")`, `cfg(all(unix, not(target_os = "macos")))` and `cfg(unix)`.
///
/// Expected behavior:
/// - each declaration is found on its own line by cargo's spelling;
/// - a target that differs by more than white space, `cfg(windows)`, is not found: line 1.
#[test]
fn a_target_is_found_by_the_spelling_that_differs_in_white_space_alone() {
    let manifest = "[package]\nname = \"stamp\"\n\n[target.'cfg(target_os=\"linux\")'.dependencies]\npaths = { path = \"p\" }\n\n[target.'cfg(all(unix,not(target_os=\"macos\")))'.dependencies]\npaths = { path = \"p\" }\n\n[target.'cfg( unix )'.dependencies]\npaths = { path = \"p\" }\n";
    let under = |target: &str| Dependency {
        target: Some(target.to_owned()),
        ..dependency("paths", Section::Normal)
    };

    assert_eq!(
        declared_at(manifest, &under("cfg(target_os = \"linux\")")),
        5
    );
    assert_eq!(
        declared_at(
            manifest,
            &under("cfg(all(unix, not(target_os = \"macos\")))")
        ),
        8
    );
    assert_eq!(declared_at(manifest, &under("cfg(unix)")), 11);
    assert_eq!(declared_at(manifest, &under("cfg(windows)")), 1);
}

/// Each entry of `members` is read with its line.
///
/// Scenario: a root manifest names `crates/formats` on line 3 and again on line 4; then a manifest of one crate, and a text that is not TOML, are read.
///
/// Expected behavior:
/// - both entries are returned, in order, each with its own line;
/// - a manifest with no workspace has no entry, and one that is not TOML is refused.
#[test]
fn each_entry_of_members_comes_with_its_line() {
    let manifest = "[workspace]\nmembers = [\n  \"crates/formats\",\n  \"crates/formats\",\n]\n";

    assert_eq!(
        entries(manifest),
        Ok(vec![
            ("crates/formats".to_owned(), 3),
            ("crates/formats".to_owned(), 4)
        ])
    );
    assert_eq!(entries("[package]\nname = \"a\"\n"), Ok(Vec::new()));
    assert!(entries("[workspace").is_err());
}

/// Cargo's description gives each dependency's section, key and folder, and each example.
///
/// Scenario: the description of `importa-cli` declares `importa-formats` for its tests under the target `cfg(unix)`, the same crate for its build script under the key `f2`, a third-party crate with no path, a library, an example named `ex` and a bench named `speed`.
///
/// Expected behavior:
/// - the member's folder is `crates/faces/cli` and its word `cli`;
/// - its example and its bench are listed as a reader names them, and its library is not;
/// - the three dependencies come in order, each with its section, its key and, for the two by path, its folder from the root;
/// - the first keeps the target that cargo names for it, `cfg(unix)`, and the others have none.
#[test]
fn the_metadata_gives_each_section_rename_folder_and_example() {
    let text = r#"{"packages":[{"name":"importa-cli","manifest_path":"/r/crates/faces/cli/Cargo.toml",
        "dependencies":[{"name":"importa-formats","kind":"dev","rename":null,"path":"/r/crates/formats","target":"cfg(unix)"},
                        {"name":"importa-formats","kind":"build","rename":"f2","path":"/r/crates/formats","target":null},
                        {"name":"memchr","kind":null,"rename":null}],
        "targets":[{"name":"cli","kind":["lib"]},{"name":"ex","kind":["example"]},{"name":"speed","kind":["bench"]}]}]}"#;

    let read = members(text, Path::new("/r")).expect("the metadata is whole");

    assert_eq!(read[0].folder, "crates/faces/cli");
    assert_eq!(read[0].word, "cli");
    assert_eq!(
        read[0].examples_and_benches,
        ["example `ex`", "bench `speed`"]
    );
    let sections: Vec<(Section, &str, Option<&str>)> = read[0]
        .dependencies
        .iter()
        .map(|found| (found.section, found.key.as_str(), found.folder.as_deref()))
        .collect();
    assert_eq!(
        sections,
        [
            (Section::Tests, "importa-formats", Some("crates/formats")),
            (Section::Build, "f2", Some("crates/formats")),
            (Section::Normal, "memchr", None),
        ]
    );
    let targets: Vec<Option<&str>> = read[0]
        .dependencies
        .iter()
        .map(|found| found.target.as_deref())
        .collect();
    assert_eq!(targets, [Some("cfg(unix)"), None, None]);
}

/// A description that lacks a member's dependencies, or holds a kind of dependency that cargo does not have, is refused.
///
/// Scenario: the description of one member holds its targets and no `dependencies`; that of another holds a dependency of the kind `test`; a third is no JSON, and a fourth has no `packages`.
///
/// Expected behavior:
/// - each reading fails, and says what is missing or unknown.
#[test]
fn metadata_without_dependencies_or_with_an_unknown_kind_is_refused() {
    let text = r#"{"packages":[{"name":"a","manifest_path":"/r/a/Cargo.toml","targets":[]}]}"#;
    let kind = r#"{"packages":[{"name":"a","manifest_path":"/r/a/Cargo.toml","dependencies":[{"name":"b","kind":"test"}],"targets":[]}]}"#;

    assert_eq!(
        members(text, Path::new("/r")),
        Err("no `dependencies`".to_owned())
    );
    assert_eq!(
        members(kind, Path::new("/r")),
        Err("a dependency of the unknown kind `test`".to_owned())
    );
    assert!(
        members("warning", Path::new("/r")).is_err_and(|why| why.starts_with("it is not JSON ("))
    );
    assert_eq!(
        members(r#"{"workspace_root":"/r"}"#, Path::new("/r")),
        Err("no `packages`".to_owned())
    );
}
