// SPDX-License-Identifier: MIT OR Apache-2.0
//! The trees at fixed revisions that a history cannot give: a revision
//! before a history's cut, and one whose objects the repository does not
//! hold, as a clone made with a filter or a folder of objects that lost
//! one does not.

use std::ffi::OsStr;

use ordy_tree_git::Repository;
use ports::{Revisions, Tree, TreeError, TreePath};
use ports_suite::tree::{Folder, Prepared, assert_is_cut};

use crate::git::{checkout, commit, git};
use crate::room::room;

/// Returns a clone of `folder`, named `name` in its home, made through
/// the protocol of files with `options` and no checkout.
fn cloned(folder: &Folder, name: &str, options: &[&str]) -> std::path::PathBuf {
    let into = folder.home().join(name);
    let from = format!("file://{}", folder.path().display());
    let mut words: Vec<&OsStr> = ["clone", "--quiet", "--no-checkout"]
        .map(OsStr::new)
        .to_vec();
    words.extend(options.iter().map(OsStr::new));
    words.extend([OsStr::new(&from), into.as_os_str()]);
    let _ = git(folder.home(), folder.home(), &words);
    into
}

/// Returns the revision that `HEAD` names in `folder`, by its id.
fn head(folder: &Folder) -> String {
    let id = git(folder.home(), folder.path(), &["rev-parse", "HEAD"]);
    String::from_utf8_lossy(&id).trim().to_owned()
}

/// A history cut by a shallow clone gives what it holds, and refuses a revision before the cut as cut.
///
/// Scenario: the suite's base is recorded twice, the second time with a file added, and cloned at a depth of one; the clone is asked for the trees at `HEAD` and at `HEAD~1`.
///
/// Expected behavior:
/// - the tree at `HEAD` is given;
/// - the tree at `HEAD~1` is refused as a cut history refuses, with the name asked.
#[test]
fn a_history_cut_by_a_shallow_clone_refuses_a_revision_before_the_cut_as_cut() {
    let folder = checkout(room(), "revision-cut", &Prepared::base());
    std::fs::write(folder.path().join("added.py"), "added = 1\n").unwrap();
    let _ = commit(folder.home(), folder.path(), "a file added");
    let cut = cloned(&folder, "cut", &["--depth", "1"]);

    let repository = Repository::open(&cut).expect("the clone is a repository");

    assert_is_cut(&repository, "HEAD", "HEAD~1");
}

/// A clone made with no file's bytes lists its revision's files, and refuses a file's bytes, or a link, as objects it does not hold.
///
/// Scenario: a repository that lets a clone filter its objects records `main.py` and `pkg/a.py`, and, apart, one that records `main.py` and the link `l` to it; each is cloned with no file's bytes and no checkout, and the clone is asked for the tree at `HEAD`, the first for its entries and the bytes of `pkg/a.py`.
///
/// Expected behavior:
/// - the first tree is given, and lists its two files;
/// - the bytes of `pkg/a.py` are refused as missing objects, naming the revision by its id and the path;
/// - the second tree is refused as missing objects, naming the revision by its id and the link's path, whose target it cannot read.
#[test]
fn a_clone_with_no_file_s_bytes_refuses_them_as_objects_it_does_not_hold() {
    let plain = Prepared::new()
        .file("main.py", "main = 1\n")
        .file("pkg/a.py", "a = 1\n");
    let linked = Prepared::new()
        .file("main.py", "main = 1\n")
        .link("l", "main.py");
    let (files, links) = (
        checkout(room(), "revision-thin-files", &plain),
        checkout(room(), "revision-thin-links", &linked),
    );
    for folder in [&files, &links] {
        let _ = git(
            folder.home(),
            folder.path(),
            &["config", "uploadpack.allowFilter", "true"],
        );
    }
    let thin = |folder: &Folder| {
        let clone = cloned(folder, "thin", &["--filter=blob:none"]);
        Repository::open(clone).expect("the clone is a repository")
    };
    let at = |path: &str| Some(TreePath::new(path).unwrap());

    let tree = thin(&files).tree("HEAD");
    let refused = thin(&links).tree("HEAD").map(|tree| tree.revision());

    let tree = tree.expect("the tree's own objects are held");
    let listed: Vec<TreePath> = tree
        .entries()
        .unwrap()
        .into_iter()
        .map(|entry| entry.path)
        .collect();
    assert_eq!(listed, [at("main.py"), at("pkg/a.py")].map(Option::unwrap));
    assert_eq!(
        tree.bytes(&TreePath::new("pkg/a.py").unwrap()),
        Err(TreeError::MissingObjects {
            revision: head(&files),
            path: at("pkg/a.py")
        })
    );
    assert_eq!(
        refused,
        Err(TreeError::MissingObjects {
            revision: head(&links),
            path: at("l")
        })
    );
}

/// A repository that lost its revision's top tree refuses the revision as missing objects, naming no path.
///
/// Scenario: the suite's base is recorded, and the file that holds the revision's top tree is removed from the repository's objects; the tree at `HEAD` is asked.
///
/// Expected behavior:
/// - it is refused as missing objects, naming the revision by its id and no path.
#[test]
fn a_repository_that_lost_its_top_tree_refuses_the_revision_naming_no_path() {
    let folder = checkout(room(), "revision-lost", &Prepared::base());
    let top = git(folder.home(), folder.path(), &["rev-parse", "HEAD^{tree}"]);
    let top = String::from_utf8_lossy(&top).trim().to_owned();
    let objects = folder.path().join(".git").join("objects");
    let (fanned, file) = top.split_at_checked(2).unwrap();
    std::fs::remove_file(objects.join(fanned).join(file)).unwrap();

    let refused = Repository::open(folder.path())
        .expect("the folder is a repository")
        .tree("HEAD")
        .map(|tree| tree.revision());

    assert_eq!(
        refused,
        Err(TreeError::MissingObjects {
            revision: head(&folder),
            path: None
        })
    );
}
