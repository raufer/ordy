// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder whose `.git` leads to the own folder of the repository that
//! is read: a folder of the tree, as git lists it, where the way stays
//! in the tree and ends at that folder; and a nested tree otherwise.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;

use ports_suite::tree::{Folder, Prepared};

use crate::git::{git, listed_by_git, nested};
use crate::home::{at_home, these};
use crate::own::made::tracking;
use crate::own::told::held;
use crate::room::{holding, room};

/// A folder whose `.git` is a link that ends, by names under the top, at the repository's own folder is a folder of the tree, as git lists it.
///
/// Scenario: a repository holds `main.py` and three folders, each with a file `inside.py`. The `.git` of `again` is a link written `../.git`. The `.git` of `deep/er` is a link written `../../.git`. The `.git` of `chained` is a link to `hop` beside it, which is a link written `../.git`. The working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - no entry is a nested tree, and the file inside each of the three folders is listed, with `main.py` and the link `chained/hop`;
/// - git lists the same paths.
#[test]
fn a_folder_whose_git_is_a_link_to_the_repository_s_own_folder_is_a_folder_of_the_tree() {
    let folder = holding(
        "own-its-own",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let top = folder.path();
    let files = [
        ("again/inside.py", "inside = 1\n"),
        ("deep/er/inside.py", "inside = 1\n"),
        ("chained/inside.py", "inside = 1\n"),
    ];
    at_home(top, &files).expect("the files are written");
    symlink("../.git", top.join("again/.git")).expect("the link is made");
    symlink("../../.git", top.join("deep/er/.git")).expect("the link is made");
    symlink("hop", top.join("chained/.git")).expect("the link is made");
    symlink("../.git", top.join("chained/hop")).expect("the link is made");

    let by_the_adapter = held(top);
    let by_git = listed_by_git(folder.home(), top);

    let listed = [
        "again/inside.py",
        "chained/hop",
        "chained/inside.py",
        "deep/er/inside.py",
        "main.py",
    ];
    assert_eq!(
        by_the_adapter,
        Ok(listed.map(|path| (path.to_owned(), false)).to_vec())
    );
    assert_eq!(by_git, these(listed));
}

/// A folder whose `.git` is a link that leaves the tree, that ends at another repository's folder, or that ends at the top's own `.git` where that is a file, stays a nested tree.
///
/// Scenario: the members are two repositories. The first holds `main.py`, a repository of its own in `other`, and two folders, each with a file `inside.py`: the `.git` of `whole` is a link to the first's own folder written by its whole path, and the `.git` of `alias` is a link written `../other/.git`. The second keeps its own folder apart, so that its top's `.git` is a file that names it, and holds `main.py` and a folder `again` with a file `inside.py` and a `.git` that is a link written `../.git`. Each working tree is listed, and git lists each, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - in the first, `alias`, `other` and `whole` are each one entry, a nested tree, beside the file `main.py`;
/// - git names `alias` and `other` so too, and lists the file inside `whole`, since it asks the system where the link leads;
/// - in the second, `again` is a nested tree beside the file `main.py`, and git names it so too.
#[test]
fn a_folder_whose_git_is_a_link_elsewhere_than_to_the_own_folder_by_names_is_a_nested_tree() {
    let first = holding(
        "own-its-own-not",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let top = first.path();
    std::fs::create_dir(top.join("other")).expect("the folder is made");
    nested(first.home(), &top.join("other"));
    let files = [
        ("whole/inside.py", "inside = 1\n"),
        ("alias/inside.py", "inside = 1\n"),
    ];
    at_home(top, &files).expect("the files are written");
    symlink(top.join(".git"), top.join("whole/.git")).expect("the link is made");
    symlink("../other/.git", top.join("alias/.git")).expect("the link is made");
    let second = Folder::fresh(room(), "own-its-own-apart");
    let apart = second.home().join("kept");
    let making = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let places = [apart.as_os_str(), second.path().as_os_str()];
    let _ = git(second.home(), room(), &[&making[..], &places[..]].concat());
    let files = [
        ("main.py", "main = 1\n"),
        ("again/inside.py", "inside = 1\n"),
    ];
    at_home(second.path(), &files).expect("the files are written");
    symlink("../.git", second.path().join("again/.git")).expect("the link is made");

    let (of_the_first, of_the_second) = (held(top), held(second.path()));
    let by_git = listed_by_git(first.home(), top);
    let by_git_in_the_second = listed_by_git(second.home(), second.path());

    let a_tree = |name: &str| (name.to_owned(), true);
    assert_eq!(
        of_the_first,
        Ok(vec![
            a_tree("alias"),
            ("main.py".to_owned(), false),
            a_tree("other"),
            a_tree("whole"),
        ])
    );
    assert_eq!(
        by_git,
        these(["alias", "main.py", "other", "whole/inside.py"])
    );
    assert_eq!(
        of_the_second,
        Ok(vec![a_tree("again"), ("main.py".to_owned(), false)])
    );
    assert_eq!(by_git_in_the_second, these(["again", "main.py"]));
}

/// A working tree whose top is itself named `.git` has no own folder by its names: a folder there whose `.git` leads to a `.git` of that top is told as any other.
///
/// Scenario: a repository states its own folder, the `.git` of its top, as its working tree, and is asked by that folder. In it git makes a repository of its own in the folder `inner`, and a folder `sub` holds a file `inside.py` and a `.git` that is a link written `../inner/.git`; beside them a link `.git`, written `inner/.git`, stands in the folder asked. The working tree is listed.
///
/// Expected behavior:
/// - `inner` and `sub` are each one entry, a nested tree, and `sub/inside.py` is not listed.
#[test]
fn a_top_that_is_named_as_a_repository_s_own_folder_has_no_own_folder_by_its_names() {
    let folder = tracking("own-its-own-named");
    let own = folder.path().join(".git");
    let stating = ["config", "--local", "core.worktree"].map(OsStr::new);
    let _ = git(
        folder.home(),
        folder.path(),
        &[&stating[..], &[own.as_os_str()]].concat(),
    );
    std::fs::create_dir(own.join("inner")).expect("the folder is made");
    nested(folder.home(), &own.join("inner"));
    at_home(&own, &[("sub/inside.py", "inside = 1\n")]).expect("the file is written");
    symlink("../inner/.git", own.join("sub/.git")).expect("the link is made");
    symlink("inner/.git", own.join(".git")).expect("the link is made");

    let nested_trees: Result<Vec<String>, _> = held(&own).map(|entries| {
        let trees = entries.into_iter().filter(|(_, a_tree)| *a_tree);
        trees.map(|(path, _)| path).collect()
    });
    let lists_inside =
        held(&own).is_ok_and(|entries| entries.iter().any(|(path, _)| path == "sub/inside.py"));

    assert_eq!(nested_trees, Ok(vec!["inner".to_owned(), "sub".to_owned()]));
    assert!(!lists_inside);
}
