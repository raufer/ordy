// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that the program's own list refuses beyond what git refuses
//! on every machine: those that git refuses only where a protection is on,
//! for NTFS, for HFS+ or for Windows. The trees are written by hand, as no
//! checkout makes them.

use ordy_tree_git::Repository;
use ports::{Revisions, Tree, TreeError};
use ports_suite::tree::Folder;

use super::{recorded, tree_of, written};
use crate::git::repository;
use crate::room::room;

/// The mode that git records for a file.
const FILE: &str = "100644";

/// The mode that git records for a link.
const LINK: &str = "120000";

/// Why a name that some file system reads as `.git` is refused.
const DOT_GIT: &str =
    "a part is named `.git`, a repository's own folder, as some file system reads the name";

/// Returns the revision that records `pkg/<name>`, of mode `mode` and
/// object `object`, in the repository at `folder`, and what the tree at it
/// gives: its revision, or its refusal.
fn in_pkg(
    folder: &Folder,
    (mode, name, object): (&str, &[u8], &str),
) -> (String, Result<String, TreeError>) {
    let (home, path) = (folder.home(), folder.path());
    let pkg = written(home, path, "tree", &tree_of(&[(mode, name, object)]));
    let tree = written(home, path, "tree", &tree_of(&[("40000", b"pkg", &pkg)]));
    let revision = recorded(home, path, &tree);
    let given = Repository::open(path)
        .and_then(|repository| repository.tree(&revision))
        .map(|tree| tree.revision().to_string());
    (revision, given)
}

/// Each spelling that some checkout of git reads as `.git`, and a link that one reads as `.gitmodules`, refuses the revision, on every machine.
///
/// Scenario: in a folder `pkg`, a revision written by hand records, apart, each of a folder named `.git ` (a space after it), one named `.git.`, one named `GIT~1`, NTFS's short name, one named `.g`, a zero-width non-joiner and `it`, which HFS+ reads as `.git`, and a link named `.gitmodules`; the tree at each is asked.
///
/// Expected behavior:
/// - the four folders are refused as a part named `.git` as some file system reads it, naming the revision by its id and the path;
/// - the link is refused as a link named `.gitmodules`.
#[test]
fn each_spelling_that_some_checkout_reads_as_dot_git_refuses_the_revision() {
    let folder = Folder::fresh(room(), "revision-guarded-git");
    repository(folder.home(), folder.path());
    let (home, path) = (folder.home(), folder.path());
    let inner = written(
        home,
        path,
        "tree",
        &tree_of(&[(FILE, b"a.py", &written(home, path, "blob", b""))]),
    );
    let target = written(home, path, "blob", b"elsewhere");
    let refused = |entry: (&str, &[u8], &str), at: &str, why: &str| {
        let (revision, given) = in_pkg(&folder, entry);
        let expected = Err(TreeError::InvalidPath {
            revision,
            path: at.to_owned(),
            why: why.to_owned(),
        });
        assert_eq!(given, expected, "{at}");
    };

    refused(("40000", b".git ", &inner), "pkg/.git ", DOT_GIT);
    refused(("40000", b".git.", &inner), "pkg/.git.", DOT_GIT);
    refused(("40000", b"GIT~1", &inner), "pkg/GIT~1", DOT_GIT);
    refused(
        ("40000", ".g\u{200c}it".as_bytes(), &inner),
        "pkg/.g\u{200c}it",
        DOT_GIT,
    );
    refused(
        (LINK, b".gitmodules", &target),
        "pkg/.gitmodules",
        "a link is named `.gitmodules`, as some file system reads the name",
    );
}

/// A name that Windows keeps for a device, or that holds `\` or `:`, refuses the revision, on every machine, while a plain name beside them reads.
///
/// Scenario: in a folder `pkg`, a revision written by hand records, apart, each of a file named `aux.py`, one named `a\b.py`, one named `ab:c.py`, one named `c:x.py`, and one named `auxiliary.py`; the tree at each is asked.
///
/// Expected behavior:
/// - `aux.py` is refused as a name that Windows keeps for a device;
/// - `a\b.py` as a name that holds `/` or `\`, its path written as the tree writes a path, the `\` doubled;
/// - `ab:c.py` as a part that holds a byte that Windows refuses;
/// - `c:x.py` as a name whose second character is `:`;
/// - `auxiliary.py` reads, its revision given.
#[test]
fn a_name_that_windows_keeps_or_refuses_refuses_the_revision() {
    let folder = Folder::fresh(room(), "revision-guarded-windows");
    repository(folder.home(), folder.path());
    let blob = written(folder.home(), folder.path(), "blob", b"x = 1\n");
    let refused = |name: &str, at: &str, why: &str| {
        let (revision, given) = in_pkg(&folder, (FILE, name.as_bytes(), &blob));
        let expected = Err(TreeError::InvalidPath {
            revision,
            path: at.to_owned(),
            why: why.to_owned(),
        });
        assert_eq!(given, expected, "{name}");
    };

    refused(
        "aux.py",
        "pkg/aux.py",
        "a part is a name that Windows keeps for a device",
    );
    refused("a\\b.py", "pkg/a\\\\b.py", "a name holds `/` or `\\`");
    refused(
        "ab:c.py",
        "pkg/ab:c.py",
        "a part holds a byte that Windows refuses in a name, or ends in a space or a `.`",
    );
    refused(
        "c:x.py",
        "pkg/c:x.py",
        "a name's second character is `:`, as a drive's is",
    );
    let (revision, given) = in_pkg(&folder, (FILE, b"auxiliary.py", &blob));
    assert_eq!(given, Ok(revision));
}
