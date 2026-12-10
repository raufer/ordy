// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names of a revision's tree that git records and that no checkout
//! of every system can hold, which are listed by their bytes; and those
//! that would leave the tree or name a repository's own folder, which
//! are refused; and git's empty tree and empty file, known by their ids.
//! The trees are written by hand, as no checkout makes them.

use ordy_tree_git::{FixedTree, Repository};
use ports::{Entry, Revisions, Stands, Tree, TreeError, TreePath};
use ports_suite::tree::Folder;

use super::{recorded, tree_of, written};
use crate::git::repository;
use crate::room::room;

/// The mode that git records for a file.
const FILE: &str = "100644";

/// The id of git's empty tree, which git knows with no object written.
const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

/// The id of the empty file, which git knows with no object written.
const EMPTY_FILE: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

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

/// A path that git refuses to check out refuses the revision, naming the path and why no checkout holds it.
///
/// Scenario: in a folder `pkg`, a revision written by hand records, apart, each of a file named `..`, one named `a/b`, one with an empty name, a folder named `.GIT`, and a link `l` whose target holds 4096 bytes; the tree at each is asked.
///
/// Expected behavior:
/// - each is refused as a path that no checkout can hold, naming the revision by its id and the path that it makes;
/// - `..` and the empty name as a part that is empty, `.` or `..`, `a/b` as a name that holds `/` or `\`, `.GIT` as a repository's own folder as some file system reads the name, and the link as a target of more than 4095 bytes.
#[test]
fn a_path_that_git_refuses_to_check_out_refuses_the_revision() {
    let folder = made("revision-odd-refused");
    let (home, path) = (folder.home(), folder.path());
    let blob = written(home, path, "blob", b"x = 1\n");
    let empty = written(home, path, "tree", &[]);
    let long = written(home, path, "blob", &[b'a'; 4096]);
    let in_pkg = |entry: (&str, &[u8], &str)| {
        let pkg = written(home, path, "tree", &tree_of(&[entry]));
        let tree = written(home, path, "tree", &tree_of(&[("40000", b"pkg", &pkg)]));
        let revision = recorded(home, path, &tree);
        let refused = Repository::open(path)?
            .tree(&revision)
            .map(|tree| tree.revision());
        Ok::<_, TreeError>((revision, refused))
    };
    let invalid = |entry: (&str, &[u8], &str), at: &str, why: &str| {
        let (revision, refused) = in_pkg(entry).unwrap();
        let expected = Err(TreeError::InvalidPath {
            revision,
            path: at.to_owned(),
            why: why.to_owned(),
        });
        assert_eq!(refused, expected, "{at}");
    };
    let parts = "a part is empty, `.` or `..`";

    invalid((FILE, b"..", &blob), "pkg/..", parts);
    invalid((FILE, b"", &blob), "pkg/", parts);
    invalid((FILE, b"a/b", &blob), "pkg/a/b", "a name holds `/` or `\\`");
    invalid(
        ("40000", b".GIT", &empty),
        "pkg/.GIT",
        "a part is named `.git`, a repository's own folder, as some file system reads the name",
    );
    invalid(
        ("120000", b"l", &long),
        "pkg/l",
        "its target holds more than 4095 bytes",
    );
}

/// A revision of git's empty tree, and a file of the empty file's id, are read though no object of either was written, as git knows both by their ids.
///
/// Scenario: in a repository with nothing written, a revision is recorded whose tree is git's empty tree; and, apart, one whose tree records `e.py` under the empty file's id, that object never written; the tree at each is asked.
///
/// Expected behavior:
/// - the first lists no entry;
/// - the second lists `e.py` as a file, which gives no bytes.
#[test]
fn the_empty_tree_and_the_empty_file_are_known_by_their_ids() {
    let folder = made("revision-odd-empty");
    let (home, path) = (folder.home(), folder.path());
    let nothing = recorded(home, path, EMPTY_TREE);
    let objects = path.join(".git").join("objects");
    let (fanned, file) = EMPTY_TREE.split_at_checked(2).unwrap();
    assert!(
        !objects.join(fanned).join(file).exists(),
        "no empty tree is written"
    );

    let empty = Repository::open(path)
        .unwrap()
        .tree(&nothing)
        .map(|tree| tree.entries());
    let one = at(&folder, &[(FILE, b"e.py", EMPTY_FILE)]);

    assert_eq!(empty, Ok(Ok(Vec::new())));
    let one = one.expect("the empty file is known");
    let e = TreePath::new("e.py").unwrap();
    assert_eq!(
        one.entries(),
        Ok(vec![Entry {
            path: e.clone(),
            stands: Stands::File
        }])
    );
    assert_eq!(one.bytes(&e), Ok(Vec::new()));
}
