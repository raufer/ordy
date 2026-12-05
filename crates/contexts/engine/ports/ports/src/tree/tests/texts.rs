// SPDX-License-Identifier: MIT OR Apache-2.0
//! The text of each refusal, of a revision and of a token.

use super::given::path;
use crate::tree::{Revision, Token, TreeError};

/// Returns the eight refusals of a revision or of a path, each with its text: the one of missing objects twice, at the top and at a path.
fn of_a_request() -> [(TreeError, &'static str); 9] {
    let revision = || "r1".to_owned();
    [
        (
            TreeError::NoSuchRevision {
                revision: revision(),
            },
            "No revision `r1` is there. Name a revision that the repository holds.",
        ),
        (
            TreeError::Shallow {
                revision: revision(),
            },
            "The history is cut and holds no revision `r1`: the revision may stand before the cut, or the name may be wrong. Fetch the history back to it, the whole of it with `git fetch --unshallow` or as far as it with `git fetch --deepen=<n>`, or check the name.",
        ),
        (
            TreeError::MissingObjects {
                revision: revision(),
                path: None,
            },
            "The history holds revision `r1` and not its top's tree. Fetch every object, as with `git fetch --refetch --no-filter` in a clone made with a filter.",
        ),
        (
            TreeError::MissingObjects {
                revision: revision(),
                path: Some(path("pkg/mod.py")),
            },
            "The history holds revision `r1` and not the object at `pkg/mod.py`. Fetch every object, as with `git fetch --refetch --no-filter` in a clone made with a filter.",
        ),
        (
            TreeError::InvalidPath {
                revision: revision(),
                path: "pkg/.GIT".to_owned(),
                why: "a part is named `.git`".to_owned(),
            },
            "Revision `r1` records `pkg/.GIT`, which no checkout can hold: a part is named `.git`. Name another revision.",
        ),
        (
            TreeError::Outside {
                path: b"../x".to_vec(),
            },
            "`../x` names no place inside a tree: it is empty, holds a NUL byte, or holds a part that is empty, `.` or `..`. Give a path from the tree's top, with `/` between its parts.",
        ),
        (
            TreeError::NoSuchFile {
                path: path("pkg/mod.py"),
            },
            "The tree holds no file at `pkg/mod.py`. Ask for a path that the tree lists as a file, spelled as the tree spells it.",
        ),
        (
            TreeError::NotAFile {
                path: path("pkg/mod.py"),
            },
            "`pkg/mod.py` is a link or a nested tree, and neither is followed. Ask for a path that the tree lists as a file.",
        ),
        (
            TreeError::Beneath {
                path: path("pkg/mod.py"),
                above: path("pkg"),
            },
            "`pkg/mod.py` cannot stand beneath `pkg`, which is a file, a link or a nested tree, and no folder. Put one of the two at another path.",
        ),
    ]
}

/// Returns the six refusals of a folder, each with its text.
fn of_a_folder() -> [(TreeError, &'static str); 6] {
    [
        (
            TreeError::NoSuchFolder {
                folder: "/srv/code".to_owned(),
            },
            "No folder `/srv/code` is there. Give a folder that is there.",
        ),
        (
            TreeError::NotAFolder {
                folder: "/srv/code".to_owned(),
            },
            "`/srv/code` is there, and is no folder. Give a folder.",
        ),
        (
            TreeError::NoRepository {
                folder: "/srv/code".to_owned(),
            },
            "`/srv/code` is a folder, and inside no repository. Give the top folder of a repository.",
        ),
        (
            TreeError::InsideRepository {
                folder: "/srv/code/src".to_owned(),
                top: "/srv/code".to_owned(),
                resolved: true,
            },
            "`/srv/code/src` is inside a repository, and is not its top. Give the repository's top folder, `/srv/code`.",
        ),
        (
            TreeError::NoWorkingTree {
                folder: "/srv/code".to_owned(),
            },
            "`/srv/code` is a repository with no working tree, or lies inside one. Give the top folder of a repository that has a working tree.",
        ),
        (
            TreeError::Unreadable {
                what: "The folder `/srv/code`".to_owned(),
                why: "permission denied".to_owned(),
            },
            "The folder `/srv/code` could not be read: permission denied. Mend what refused, and ask again.",
        ),
    ]
}

/// Each refusal says what happened and what to do, with the name or the path that it is about.
///
/// Scenario: the members are the thirteen alternatives of the tree's error, each made with `r1`, `pkg/mod.py`, `pkg`, the bytes `../x`, or `/srv/code` and `/srv/code/src`, as its alternative takes, and missing objects made twice, at the top and at `pkg/mod.py`; each is written as text.
///
/// Expected behavior:
/// - each text is exactly the one written beside it here.
#[test]
fn each_refusal_says_what_happened_and_what_to_do() {
    for (error, text) in of_a_request().into_iter().chain(of_a_folder()) {
        assert_eq!(error.to_string(), text);
    }
}

/// A refusal writes bytes that are no path as it writes a path.
///
/// Scenario: the refusal of the bytes `a`, `0xFF`, `/`, a NUL, `/..`, a backslash and `b` as a path, which are outside a tree for their NUL and their `..`, is written as text; beside it, the refusal of a file at the path of the bytes `caf`, `0xE9`.
///
/// Expected behavior:
/// - the first names the bytes as `a\xff/\0/..\\b`: the byte that is not UTF-8 and the NUL escaped, and the backslash as two;
/// - the second names its path as `caf\xe9`, by the same way of writing.
#[test]
fn a_refusal_writes_bytes_that_are_no_path_as_it_writes_a_path() {
    let outside = TreeError::Outside {
        path: b"a\xff/\0/..\\b".to_vec(),
    };
    let absent = TreeError::NoSuchFile {
        path: crate::tree::TreePath::new(b"caf\xe9".as_slice())
            .expect("bytes that are not UTF-8 are a path"),
    };

    assert_eq!(
        outside.to_string(),
        r"`a\xff/\0/..\\b` names no place inside a tree: it is empty, holds a NUL byte, or holds a part that is empty, `.` or `..`. Give a path from the tree's top, with `/` between its parts."
    );
    assert_eq!(
        absent.to_string(),
        r"The tree holds no file at `caf\xe9`. Ask for a path that the tree lists as a file, spelled as the tree spells it."
    );
}

/// A revision is written as its id, and the working tree as its name.
///
/// Scenario: the fixed revision `3f2a` and the working revision are each written as text.
///
/// Expected behavior:
/// - the first is `3f2a`, and the second `the working tree`.
#[test]
fn a_revision_is_written_as_its_id_and_the_working_tree_as_its_name() {
    assert_eq!(Revision::Fixed("3f2a".to_owned()).to_string(), "3f2a");
    assert_eq!(Revision::Working.to_string(), "the working tree");
}

/// A token is written for a person as its first eight bytes, in hexadecimal.
///
/// Scenario: a token of ten bytes, `00 01 ab cd ef 10 20 30 40 50`, a token of the one byte `ff`, and a token of no byte are each written in their debug form.
///
/// Expected behavior:
/// - the first is `Token(0001abcdef102030)`, its ninth and tenth bytes left out;
/// - the second is `Token(ff)`, and the third `Token()`.
#[test]
fn a_token_is_written_as_its_first_eight_bytes_in_hexadecimal() {
    let long = Token::new([0x00, 0x01, 0xab, 0xcd, 0xef, 0x10, 0x20, 0x30, 0x40, 0x50]);

    assert_eq!(format!("{long:?}"), "Token(0001abcdef102030)");
    assert_eq!(
        (
            format!("{:?}", Token::new([0xff])),
            format!("{:?}", Token::new(Vec::new()))
        ),
        ("Token(ff)".to_owned(), "Token()".to_owned())
    );
}
