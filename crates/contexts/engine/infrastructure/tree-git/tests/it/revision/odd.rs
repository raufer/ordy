// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names of a revision's tree that git records and that no checkout
//! of every system can hold, which are listed by their bytes; and those
//! that would leave the tree or name a repository's own folder, which
//! are refused. The trees are written by hand, as no checkout makes them.

use ordy_tree_git::{FixedTree, Repository};
use ports::{Revisions, Stands, Tree, TreeError, TreePath};
use ports_suite::tree::Folder;

use super::{recorded, tree_of, written};
use crate::git::repository;
use crate::room::room;

/// The mode that git records for a file.
const FILE: &str = "100644";

/// Returns a repository named `name`, with nothing recorded.
fn made(name: &str) -> Folder {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    folder
}

/// Returns the tree at the revision that records the tree object whose
/// entries are `entries`, in the repository `folder`, or its refusal.
fn at(folder: &Folder, entries: &[(&str, &[u8], &str)]) -> Result<FixedTree, TreeError> {
    let tree = written(folder.home(), folder.path(), "tree", &tree_of(entries));
    let revision = recorded(folder.home(), folder.path(), &tree);
    Repository::open(folder.path())?.tree(&revision)
}

/// Names that differ only by case, by the form of a letter, or that are no text are each an entry, read by its bytes.
///
/// Scenario: a revision is written by hand that records `A.py` and `a.py`, `café.py` with its `é` composed and with it as `e` and U+0301, `b\xff.py`, whose bytes are no UTF-8, each with bytes of its own, and `vendor`, a submodule's entry whose revision the repository does not hold; the tree at it is asked for its entries and each file's bytes.
///
/// Expected behavior:
/// - the entries are the six, in the order of their bytes: five files and `vendor` as a nested tree;
/// - each file gives the bytes recorded for it.
#[test]
fn names_that_differ_only_by_case_or_form_or_are_no_text_are_each_an_entry() {
    let folder = made("revision-odd-names");
    let names: [&[u8]; 5] = [
        b"A.py",
        b"a.py",
        b"b\xff.py",
        "café.py".as_bytes(),
        "cafe\u{301}.py".as_bytes(),
    ];
    let blobs: Vec<String> = (0..names.len())
        .map(|at| {
            written(
                folder.home(),
                folder.path(),
                "blob",
                format!("n = {at}\n").as_bytes(),
            )
        })
        .collect();
    let mut entries: Vec<(&str, &[u8], &str)> = names
        .iter()
        .zip(&blobs)
        .map(|(name, blob)| (FILE, *name, blob.as_str()))
        .collect();
    let elsewhere = "1234567890123456789012345678901234567890";
    entries.push(("160000", b"vendor", elsewhere));

    let tree = at(&folder, &entries).expect("every name stays in the tree");

    let mut expected: Vec<(Vec<u8>, Stands)> = names
        .iter()
        .map(|name| (name.to_vec(), Stands::File))
        .collect();
    expected.push((b"vendor".to_vec(), Stands::Nested));
    expected.sort();
    let listed: Vec<(Vec<u8>, Stands)> = tree
        .entries()
        .unwrap()
        .into_iter()
        .map(|entry| (entry.path.as_bytes().to_vec(), entry.stands))
        .collect();
    assert_eq!(listed, expected);
    for (at, name) in names.iter().enumerate() {
        let bytes = tree.bytes(&TreePath::new(*name).unwrap());
        assert_eq!(bytes, Ok(format!("n = {at}\n").into_bytes()), "{name:?}");
    }
}

/// A name that would leave the tree, or that names a repository's own folder in any case, is refused, and so is a link whose target is too long.
///
/// Scenario: in a folder `pkg`, a revision written by hand records, apart, each of a file named `..`, one named `a/b`, one with an empty name, a folder named `.GIT`, and a link `l` whose target holds 4096 bytes; the tree at each is asked.
///
/// Expected behavior:
/// - `..`, `a/b` and the empty name are refused as outside the tree, with the path that they make;
/// - `.GIT` is refused as unreadable, naming the tree object of `pkg` and the path, as a repository's own folder;
/// - the link is refused as unreadable, naming its path and the most bytes that a target holds.
#[test]
fn a_name_that_leaves_the_tree_or_names_a_repository_s_folder_is_refused() {
    let folder = made("revision-odd-refused");
    let (home, path) = (folder.home(), folder.path());
    let blob = written(home, path, "blob", b"x = 1\n");
    let empty = written(home, path, "tree", &[]);
    let long = written(home, path, "blob", &[b'a'; 4096]);
    let in_pkg = |entry: (&str, &[u8], &str)| {
        let pkg = written(home, path, "tree", &tree_of(&[entry]));
        at(&folder, &[("40000", b"pkg", &pkg)]).map(|tree| tree.revision())
    };
    let outside = |path: &[u8]| {
        Err(TreeError::Outside {
            path: path.to_vec(),
        })
    };
    let unreadable = |refused: Result<_, TreeError>, said: &str| match refused {
        Err(TreeError::Unreadable { what, why }) => what.contains("`pkg`") && why.contains(said),
        _ => false,
    };

    assert_eq!(in_pkg((FILE, b"..", &blob)), outside(b"pkg/.."));
    assert_eq!(in_pkg((FILE, b"a/b", &blob)), outside(b"pkg/a/b"));
    assert_eq!(in_pkg((FILE, b"", &blob)), outside(b"pkg/"));
    assert!(unreadable(
        in_pkg(("40000", b".GIT", &empty)),
        "`pkg/.GIT`, a repository's own folder"
    ));
    assert!(unreadable(
        in_pkg(("120000", b"l", &long)),
        "`pkg/l` holds a target of more than 4095 bytes"
    ));
}
