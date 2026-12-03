// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a working tree stands, and the stamp that it gives each file:
//! what a cache of an earlier run is found and trusted by.

use std::ffi::OsStr;
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use ordy_tree_git::Repository;
use ports::{Place, Stamp, Stands, Tree, TreePath};
use ports_suite::tree::Prepared;

use crate::git::{checkout, git};
use crate::room::{room, working};

/// Returns `folder` as the system writes it, with no link in it.
fn written(folder: &Path) -> std::path::PathBuf {
    let written = fs::canonicalize(folder);
    assert!(written.is_ok(), "{} stands: {written:?}", folder.display());
    written.unwrap_or_default()
}

/// The working tree stands at its repository's common folder and its top, and a second worktree of the repository at the same common folder.
///
/// Scenario: on a clean checkout of the suite's head, a second worktree is added beside it in its home, and the working tree of each is asked where it stands.
///
/// Expected behavior:
/// - the checkout's tree stands at its `.git` and at its top, each as the system writes it;
/// - the second worktree's tree stands at the same `.git`, and at its own top.
#[test]
fn the_working_tree_stands_at_its_repository_s_common_folder_and_its_top() {
    let folder = checkout(room(), "stamp-place", &Prepared::head());
    let second = folder.home().join("second");
    let words = [
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("--quiet"),
        second.as_os_str(),
    ];
    let _ = git(folder.home(), folder.path(), &words);

    let first = working(&folder)
        .expect("the checkout has a working tree")
        .place();
    let other = Repository::open(&second)
        .and_then(|repository| repository.working_tree())
        .expect("the second worktree has a working tree")
        .place();

    let common = written(&folder.path().join(".git"));
    assert_eq!(
        first,
        Some(Place {
            repository: common.clone(),
            tree: written(folder.path()),
        }),
        "the checkout's tree stands at its `.git` and at its top"
    );
    assert_eq!(
        other,
        Some(Place {
            repository: common,
            tree: written(&second),
        }),
        "the second worktree's tree stands at the same `.git`, and at its own top"
    );
}

/// Returns the stamp that the system gives the file at `place`, where it gives one.
fn system_s(place: &Path) -> Option<Stamp> {
    let metadata = fs::symlink_metadata(place).ok()?;
    let at = |seconds: i64, nanoseconds: i64| {
        i128::from(seconds) * 1_000_000_000 + i128::from(nanoseconds)
    };
    Some(Stamp {
        size: metadata.size(),
        modified: at(metadata.mtime(), metadata.mtime_nsec()),
        changed: at(metadata.ctime(), metadata.ctime_nsec()),
        device: metadata.dev(),
        record: metadata.ino(),
        mode: metadata.mode(),
    })
}

/// The working tree stamps each file that it lists as the system says, and nothing else, and a file rewritten anew.
///
/// Scenario: on a clean checkout of the suite's head, the tree is listed and each entry's stamp asked, with that of a path where nothing stands; then `pkg/edited.py` is rewritten longer, its stamp is asked of the first tree again, and a second tree is listed.
///
/// Expected behavior:
/// - each file's stamp is what the system says of it, its size, times, device, record and mode;
/// - a link and a nested tree have no stamp, and nor has a path where nothing stands;
/// - in the second tree, the rewritten file's stamp is what the system says of it now, and differs from the first;
/// - the first tree, asked after the rewrite, still gives the stamp that its listing saw;
/// - every other file's stamp is the one that the first tree gave.
#[test]
fn the_working_tree_stamps_each_file_as_the_system_says_and_a_rewritten_file_anew() {
    let folder = checkout(room(), "stamp-files", &Prepared::head());
    let tree = working(&folder).expect("the checkout has a working tree");
    let entries = tree.entries().expect("the tree is listed");
    let edited = TreePath::new("pkg/edited.py").expect("a path");
    let place = |path: &TreePath| folder.path().join(path.text().expect("a path of text"));

    for entry in &entries {
        let expected = (entry.stands == Stands::File)
            .then(|| system_s(&place(&entry.path)))
            .flatten();
        assert_eq!(
            tree.stamp(&entry.path),
            expected,
            "the stamp of {:?}",
            entry.path
        );
    }
    let nowhere = TreePath::new("no/such/file.py").expect("a path");
    assert_eq!(
        tree.stamp(&nowhere),
        None,
        "a path where nothing stands has no stamp"
    );
    let first = tree.stamp(&edited);
    fs::write(place(&edited), "edited = 'at last, and longer'\n").expect("the file is rewritten");
    let still = tree.stamp(&edited);
    let second = working(&folder).expect("the checkout has a working tree");
    let _ = second.entries().expect("the tree is listed");

    assert_eq!(
        second.stamp(&edited),
        system_s(&place(&edited)),
        "the rewritten file's stamp is what the system says of it now"
    );
    assert_ne!(
        second.stamp(&edited),
        first,
        "the rewritten file's stamp differs from the first"
    );
    assert_eq!(
        still, first,
        "the first tree still gives the stamp that its listing saw"
    );
    for entry in entries
        .iter()
        .filter(|entry| entry.stands == Stands::File && entry.path != edited)
    {
        assert_eq!(
            second.stamp(&entry.path),
            tree.stamp(&entry.path),
            "the stamp of {:?} is the one that the first tree gave",
            entry.path
        );
    }
}
