// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which files a path of a row names, which folder and ending it gives, and
//! which files state a surface.

use super::given::{PATH, WHOLE, pattern};
use crate::changelog::surfaces::read;

/// A path of a row names the files that its last name spells, in its own
/// folder alone.
///
/// Scenario: a path with no `*`, and paths with `*` at the end of the last
/// name, at its start, in its middle, alone and twice, are each held against
/// the files listed first, which they name, and against the files listed
/// second, which they do not.
///
/// Expected behavior:
/// - each of the eight pairs listed first is named;
/// - none of the fourteen pairs listed second is named: a file in another
///   folder, in a deeper or a shallower one, one whose name only opens or
///   only ends as the path's does, and one whose name goes on after the
///   path's ending.
#[test]
fn a_path_of_a_row_names_the_files_that_its_last_name_spells_in_its_own_folder_alone() {
    let named = [
        ("a/b.json", "a/b.json"),
        ("a/*.json", "a/b.json"),
        ("a/*.json", "a/.json"),
        ("a/*", "a/b.json"),
        ("a/b.*", "a/b.json"),
        ("a/b*n", "a/b.json"),
        ("a/*.v*.json", "a/output.v1.json"),
        ("a/*b*b", "a/bb"),
    ];
    for (path, file) in named {
        assert!(pattern(path).names(file), "`{path}` names `{file}`");
    }
    let not_named = [
        ("a/b.json", "a/c.json"),
        ("a/b.json", "a/b.json5"),
        ("a/b.json", "a/b.json/c"),
        ("a/b.json", "a"),
        ("a/b.json", "x/a/b.json"),
        ("a/b.json", "ab/b.json"),
        ("a/*.json", "a/b/c.json"),
        ("a/*.json", "a/b.txt"),
        ("a/*.json", "a/json"),
        ("a/*.json", "a/b.json.bak"),
        ("a/*", "a/b/c"),
        ("a/b*", "a/c"),
        ("a/x*x", "a/x"),
        ("a/*b*b", "a/b"),
    ];
    for (path, file) in not_named {
        assert!(
            !pattern(path).names(file),
            "`{path}` does not name `{file}`"
        );
    }
}

/// A path of a row gives the folder of its files and how their names end.
///
/// Scenario: the folder and the ending are asked of a path with no `*`, of
/// one whose last name is `*.json`, of one whose last name has two dots, of
/// one whose last name has no dot, and of one where `*` follows the last
/// dot.
///
/// Expected behavior:
/// - the folder is the path less its last name, in each;
/// - the ending is `.json` for the first three, from the last dot;
/// - the ending is empty for a name with no dot, and for one where `*`
///   follows the last dot.
#[test]
fn a_path_of_a_row_gives_the_folder_of_its_files_and_how_their_names_end() {
    let of = |path: &str| {
        let pattern = pattern(path);
        (pattern.folder().to_owned(), pattern.ending().to_owned())
    };

    assert_eq!(
        of("crates/formats/registry.v1.json"),
        ("crates/formats".to_owned(), ".json".to_owned())
    );
    assert_eq!(of("a/b/*.json"), ("a/b".to_owned(), ".json".to_owned()));
    assert_eq!(of("a/output.v1.json"), ("a".to_owned(), ".json".to_owned()));
    assert_eq!(of("a/goldens*"), ("a".to_owned(), String::new()));
    assert_eq!(of("a/tree.*"), ("a".to_owned(), String::new()));
}

/// A file is of a path's kind when it lies directly in the path's folder,
/// and its name ends as the path's files end.
///
/// Scenario: the path `a/b/*.json` is asked about a file that it names, a
/// file in a folder under its own, a file with another ending, a file in a
/// folder beside its own whose name opens alike, a file above its folder,
/// and a file at the root; and the path `a/b/tree`, whose ending is empty,
/// about a file of any ending in its folder.
///
/// Expected behavior:
/// - the file that it names is of its kind;
/// - the file in a folder under its own, the file with another ending, the
///   file in the folder beside, the file above and the file at the root are
///   not;
/// - with an empty ending, a file of any ending in the folder is of the
///   kind.
#[test]
fn a_file_is_of_a_path_s_kind_directly_in_its_folder_with_its_ending() {
    let json = pattern("a/b/*.json");

    assert!(json.of_its_kind("a/b/tree.json"));
    assert!(!json.of_its_kind("a/b/v2/tree.json"));
    assert!(!json.of_its_kind("a/b/notes.md"));
    assert!(!json.of_its_kind("a/b2/tree.json"));
    assert!(!json.of_its_kind("a/tree.json"));
    assert!(!json.of_its_kind("tree.json"));
    assert!(pattern("a/b/tree").of_its_kind("a/b/notes.md"));
}

/// A surface is stated by a file that one of its paths names, and a table
/// by a file that one of its rows names.
///
/// Scenario: the surface `output.v1` of the table of two rows, with a path
/// of one file and a path of a folder's JSON files, is asked about that
/// file, a JSON file of the folder, a text file of another folder, and the
/// file of the other row; the table is asked about the last two.
///
/// Expected behavior:
/// - the one file and the folder's JSON file state the surface;
/// - the text file and the other row's file do not;
/// - the table is stated by the other row's file, and not by the text file.
#[test]
fn a_surface_is_stated_by_a_file_that_one_of_its_paths_names() {
    let table = read(PATH, WHOLE).expect("the table reads");
    let output = &table.rows[0];

    assert!(output.stated_by("crates/formats/schemas/output.v1.json"));
    assert!(output.stated_by("crates/faces/cli/tests/it/goldens/json/tree.json"));
    assert!(!output.stated_by("crates/faces/cli/tests/it/goldens/human/tree.txt"));
    assert!(!output.stated_by("crates/formats/registry.v2.json"));
    assert!(table.states("crates/formats/registry.v2.json"));
    assert!(!table.states("crates/faces/cli/tests/it/goldens/human/tree.txt"));
}
