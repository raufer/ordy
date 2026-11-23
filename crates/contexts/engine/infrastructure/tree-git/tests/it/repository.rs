// SPDX-License-Identifier: MIT OR Apache-2.0
//! What is opened as a repository, and what is refused.

use ordy_tree_git::{Repositories, User};
use ports::{Tree as _, TreeError};
use ports_suite::tree::{
    Folder, Prepared, add, assert_refuses_folders, assert_stands_at, checkout, git,
};

use crate::room::{opened, room};

/// The working tree at a folder is given, and what is no folder that can be read is refused, each in its own way.
///
/// Scenario: the suite's head is recorded in a repository; beside it stands a repository that git made to name its objects by SHA-256, which the adapter does not read. The working trees at the first repository's folder, at a place where nothing stands, at the first repository's file `README.md`, and at the second repository's folder are asked, as the user whose home the test made.
///
/// Expected behavior:
/// - the working tree at the repository's folder is given, says that it is the working tree, and holds what the suite's head holds;
/// - the place where nothing stands is refused as no such folder, with the folder asked;
/// - the file is refused as not a folder, with the folder asked;
/// - the repository of SHA-256 is refused as unreadable.
#[test]
fn the_working_tree_at_a_folder_is_given_and_what_is_no_readable_folder_is_refused() {
    let folder = checkout(room(), "folders-held", &Prepared::head());
    let other = Folder::fresh(room(), "folders-sha256");
    let _ = git(
        other.home(),
        other.path(),
        &["init", "--quiet", "--object-format=sha256"],
    );
    let trees = Repositories::of(User::at(folder.home()));

    assert_stands_at(&trees, folder.path(), &Prepared::head());
    assert_refuses_folders(
        &trees,
        &room().join("folders-absent"),
        &folder.path().join("README.md"),
        other.path(),
    );
}

/// A folder that is no repository is refused as none.
///
/// Scenario: a folder that holds one file and no repository of its own is opened.
///
/// Expected behavior:
/// - opening it is refused as no repository, with the folder that was given.
#[test]
fn a_folder_that_is_no_repository_is_refused_as_none() {
    let folder = Folder::fresh(room(), "repository-none");
    add(
        folder.home(),
        &Prepared::new().file("a.py", "a = 1\n"),
        folder.path(),
    );

    let refused = opened(&folder).map(|_| ());

    assert_eq!(
        refused,
        Err(TreeError::NoRepository {
            folder: folder.path().display().to_string()
        })
    );
}

/// A repository of another object format is refused by the name of its format.
///
/// Scenario: a repository that git made to name its objects by SHA-256 is opened.
///
/// Expected behavior:
/// - opening it is refused as unreadable, and the refusal names the repository and says `sha256`, and that `sha1` alone is read.
#[test]
fn a_repository_of_another_object_format_is_refused_by_the_name_of_its_format() {
    let folder = Folder::fresh(room(), "repository-sha256");
    let _ = git(
        folder.home(),
        folder.path(),
        &["init", "--quiet", "--object-format=sha256"],
    );

    let refused = opened(&folder).map(|_| ());

    assert_eq!(
        refused,
        Err(TreeError::Unreadable {
            what: format!("The repository `{}`", folder.path().display()),
            why: "its objects are named by `sha256`, and a repository of `sha1` alone is read"
                .to_owned(),
        })
    );
}

/// A bare repository has no working tree.
///
/// Scenario: a repository in which the suite's head is recorded is cloned bare, and the clone's working tree is asked.
///
/// Expected behavior:
/// - the request is refused as unreadable, saying that the repository is bare.
#[test]
fn a_bare_repository_has_no_working_tree() {
    let folder = checkout(room(), "repository-bare-origin", &Prepared::head());
    let clone = Folder::fresh(room(), "repository-bare-clone");
    let origin = format!("file://{}", folder.path().display());
    let _ = git(
        folder.home(),
        room(),
        &[
            "clone",
            "--quiet",
            "--bare",
            &origin,
            "repository-bare-clone",
        ],
    );

    let refused = opened(&clone)
        .expect("the clone is a repository")
        .working_tree()
        .map(|tree| tree.revision());

    assert_eq!(
        refused,
        Err(TreeError::Unreadable {
            what: "The working tree".to_owned(),
            why: "the repository is bare".to_owned()
        })
    );
}
