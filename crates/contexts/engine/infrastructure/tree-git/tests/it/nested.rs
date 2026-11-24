// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which folders of a working tree are nested repositories, decided as
//! git decides it, and what a repository's own folder is to its tree.

use std::ffi::OsStr;

use ordy_tree_git::{Repository, User};
use ports::{Stands, Tree, TreeError, TreePath};
use ports_suite::tree::{Folder, Prepared, assert_holds, assert_refuses};

use crate::git::{add, checkout, git, listed_by_git, nested, repository, states};
use crate::room::{room, working};

/// Returns the paths of the entries of `tree`, in their order.
fn paths(tree: &impl Tree) -> Result<Vec<Vec<u8>>, TreeError> {
    Ok(tree
        .entries()?
        .into_iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect())
}

/// Returns how `tree` refuses the bytes of `path`.
fn refused(tree: &impl Tree, path: &str) -> Result<Vec<u8>, TreeError> {
    tree.bytes(&TreePath::new(path)?)
}

/// Returns the refusal of `path` as no such file.
fn no_such_file(path: &str) -> Result<Vec<u8>, TreeError> {
    Err(TreeError::NoSuchFile {
        path: TreePath::new(path)?,
    })
}

/// A folder whose `.git` is no repository is a folder of the tree.
///
/// Scenario: on a clean checkout of the suite's head stand, unrecorded, `stray/a.py` beside an empty folder `stray/.git`, and `other/b.py` beside a file `other/.git` that names a folder which is not there: git takes neither `.git` for a repository.
///
/// Expected behavior:
/// - the tree holds the head's entries, `stray/a.py` and `other/b.py`, and their bytes and tokens;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn a_folder_whose_git_is_no_repository_is_a_folder_of_the_tree() {
    let folder = checkout(room(), "nested-stray", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let unrecorded = Prepared::new()
        .file("stray/a.py", "a = 1\n")
        .file("other/b.py", "b = 1\n")
        .file("other/.git", "gitdir: /no/such/folder\n");
    add(home, &unrecorded, top);
    std::fs::create_dir(top.join("stray/.git")).expect("the empty folder is made");

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head()
        .file("stray/a.py", "a = 1\n")
        .file("other/b.py", "b = 1\n");
    assert_holds(&tree, &held);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A repository made above tracked files does not hide them.
///
/// Scenario: on a clean checkout of the suite's head, the folder `pkg`, whose files the repository tracks, is made a repository of its own, and `pkg/late.py` is made, unrecorded.
///
/// Expected behavior:
/// - the tree holds the head's entries and `pkg/late.py`, and their bytes and tokens: `pkg` is a folder of the tree still;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn a_repository_made_above_tracked_files_does_not_hide_them() {
    let folder = checkout(room(), "nested-above-tracked", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    repository(home, &top.join("pkg"));
    add(
        home,
        &Prepared::new().file("pkg/late.py", "late = 1\n"),
        top,
    );

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &Prepared::head().file("pkg/late.py", "late = 1\n"));
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A nested repository whose `.git` is a file is a nested tree.
///
/// Scenario: on a clean checkout of the suite's head, a repository is made at `vendor/filed`, unrecorded, whose own folder stands elsewhere, so that its `.git` is a file that names it, as a submodule's is once it is checked out; it holds `inside.py`.
///
/// Expected behavior:
/// - the tree holds the head's entries and `vendor/filed` as a nested tree, never entered;
/// - what is no file of that tree is refused: `vendor/filed` as not a file, and `inside.py` beneath it, with every other path that the suite asks, as no such file;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn a_nested_repository_whose_git_is_a_file_is_a_nested_tree() {
    let folder = checkout(room(), "nested-filed", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let place = top.join("vendor/filed");
    std::fs::create_dir(&place).expect("the folder is made");
    let elsewhere = home.join("filed.git");
    let words = [
        OsStr::new("init"),
        OsStr::new("--quiet"),
        OsStr::new("--separate-git-dir"),
        elsewhere.as_os_str(),
    ];
    let _ = git(home, &place, &words);
    std::fs::write(place.join("inside.py"), "inside = 'the nested tree'\n")
        .expect("the file is written");

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head().nested("vendor/filed");
    assert_holds(&tree, &held);
    assert_refuses(&tree, &held);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A folder named as a repository's own in another case is none of a tree that ignores case.
///
/// Scenario: a repository states that it ignores case, as git sets one up on a disk that folds case, and records `a.py`; then `sub/b.py` and `sub/.GIT/c.py` are made, unrecorded: to a git that ignores case, `.GIT` names a repository's own folder, which it passes over.
///
/// Expected behavior:
/// - the tree holds `a.py` and `sub/b.py` and nothing else, and their bytes and tokens;
/// - the bytes of `sub/.GIT/c.py` are refused as no such file;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn a_folder_named_as_a_repository_s_own_in_another_case_is_none_of_a_tree_that_ignores_case() {
    let recorded = Prepared::new().file("a.py", "a = 1\n");
    let folder = checkout(room(), "nested-other-case", &recorded);
    let (home, top) = (folder.home(), folder.path());
    states(top, "[core]\n\tignorecase = true\n");
    let unrecorded = Prepared::new()
        .file("sub/b.py", "b = 1\n")
        .file("sub/.GIT/c.py", "c = 1\n");
    add(home, &unrecorded, top);

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &recorded.file("sub/b.py", "b = 1\n"));
    assert_eq!(
        refused(&tree, "sub/.GIT/c.py"),
        no_such_file("sub/.GIT/c.py")
    );
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A nested repository whose own folder is spelled in another case is a nested tree where the disk folds case.
///
/// Scenario: on a clean checkout of the suite's head, a repository of its own is made at `sub`, unrecorded, with `inside.py` recorded in it, and its own folder is then renamed to `.GIT`. A disk that folds case gives that folder under the name `.git` too, and git takes `sub` for a repository there; a disk that does not gives nothing under that name, and `sub` is a folder like another.
///
/// Expected behavior:
/// - the tree's paths are the ones that git itself lists in the working tree, on either disk;
/// - where the test's disk gives the folder under the name `.git`, the tree holds `sub` as a nested tree and refuses `sub/inside.py` as no such file; where it does not, the tree holds no nested tree at `sub` and gives the bytes of `sub/inside.py`.
#[test]
fn a_nested_repository_whose_own_folder_is_spelled_in_another_case_is_nested_where_the_disk_folds()
{
    let folder = checkout(room(), "nested-other-spelling", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    std::fs::create_dir(top.join("sub")).expect("the folder is made");
    nested(home, &top.join("sub"));
    std::fs::rename(top.join("sub/.git"), top.join("sub/.GIT")).expect("the folder is renamed");
    let folds = top.join("sub/.git").exists();

    let tree = working(&folder).expect("the repository has a working tree");

    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
    let sub = TreePath::new("sub").expect("the path is a path");
    let entries = tree.entries().expect("the tree lists its entries");
    let is_nested = entries
        .iter()
        .any(|entry| entry.path == sub && entry.stands == Stands::Nested);
    assert_eq!(is_nested, folds);
    let inside = if folds {
        no_such_file("sub/inside.py")
    } else {
        Ok(b"inside = 'the nested tree'\n".to_vec())
    };
    assert_eq!(refused(&tree, "sub/inside.py"), inside);
}

/// Nothing of a repository's own folder is a path of its working tree.
///
/// Scenario: the members are two working trees of one repository in which the suite's head is recorded: the first's `.git` is the repository's own folder, and the second, a working tree linked in another folder, has a file `.git` that names a folder inside the first's. Of each, the paths `.git`, `.git/config` and `.git/HEAD` are asked, the last two in the other case too, and `pkg/.git`, where nothing stands.
///
/// Expected behavior:
/// - each tree holds what the suite's head holds, and no path whose first part is `.git`;
/// - each of the paths asked is refused as no such file.
#[test]
fn nothing_of_a_repository_s_own_folder_is_a_path_of_its_working_tree() {
    let folder = checkout(room(), "nested-own", &Prepared::head());
    let linked = Folder::fresh(room(), "nested-own-linked");
    let home = folder.home();
    let words = [
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("--quiet"),
        OsStr::new("--detach"),
        linked.path().as_os_str(),
    ];
    let _ = git(home, folder.path(), &words);

    for top in [folder.path(), linked.path()] {
        let tree = Repository::open(top, &User::at(home))
            .expect("the folder is a repository")
            .working_tree()
            .expect("the repository has a working tree");

        assert_holds(&tree, &Prepared::head());
        for asked in [
            ".git",
            ".git/config",
            ".git/HEAD",
            ".GIT/config",
            ".GIT/HEAD",
            "pkg/.git",
        ] {
            assert_eq!(refused(&tree, asked), no_such_file(asked), "{asked}");
        }
    }
}
