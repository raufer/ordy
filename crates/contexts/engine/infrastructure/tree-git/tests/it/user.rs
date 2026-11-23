// SPDX-License-Identifier: MIT OR Apache-2.0
//! The user whose own exclude file a working tree honours, held to what
//! git itself lists as the same user, and to git's rule of where a user's
//! configuration stands.

use std::path::Path;

use ordy_tree_git::{Repositories, Repository, User};
use ports::{Tree as _, TreeError, WorkingTrees as _};
use ports_suite::tree::{Folder, Prepared, add, assert_holds, checkout, git, listed_by_git};

use crate::room::room;

/// The file of a virtual environment that each test makes, unrecorded.
const OF_THE_ENVIRONMENT: &str = "lib = 'of the environment'\n";

/// Writes each of `files`, a path under the home `home` and its text.
fn at_home(home: &Path, files: &[(&str, &str)]) -> std::io::Result<()> {
    std::fs::create_dir_all(home)?;
    for (file, text) in files {
        let place = home.join(file);
        if let Some(above) = place.parent() {
            std::fs::create_dir_all(above)?;
        }
        std::fs::write(place, text)?;
    }
    Ok(())
}

/// Returns a clean checkout of the suite's head, named `name`, with
/// `.venv/lib.py` and `notes.txt` made in its working tree, recorded in no
/// revision and ignored by no file of the repository.
fn with_unrecorded_work(name: &str) -> Folder {
    let folder = checkout(room(), name, &Prepared::head());
    let files = Prepared::new()
        .file(".venv/lib.py", OF_THE_ENVIRONMENT)
        .file("notes.txt", "notes\n");
    add(folder.home(), &files, folder.path());
    folder
}

/// Returns the paths of the working tree of the repository at `folder`,
/// read as `user`.
fn listed_as(folder: &Path, user: &User) -> Result<Vec<Vec<u8>>, TreeError> {
    let entries = Repository::open(folder, user)?.working_tree()?.entries()?;
    Ok(entries
        .into_iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect())
}

/// The working tree ignores what the user's own exclude file names, as git does.
///
/// Scenario: on a clean checkout of the suite's head, whose own files ignore nothing, `.venv/lib.py` and `notes.txt` are made, unrecorded. The members are four homes, in each of which the user's exclude file names `.venv/`. In the first, `.gitconfig` states `core.excludesFile` as `~/my-ignore`, and the default place, `git/ignore` under `.config`, names `notes.txt`. In the second, nothing states one, and the default place names `.venv/`. In the third, `git/config` under `.config` states a file that names `notes.txt`, and `.gitconfig`, which git reads after it, states one that names `.venv/`. In the fourth, `.gitconfig` includes `~/more`, which states `~/my-ignore`. The working tree at the folder is asked as each user, and the repository is opened once as no user.
///
/// Expected behavior:
/// - as each user, the tree holds the head's entries and `notes.txt`, and nothing under `.venv`;
/// - as each user, its paths are the ones that git itself lists as the same user;
/// - as no user, the tree holds `.venv/lib.py` too.
#[test]
fn the_working_tree_ignores_what_the_user_s_own_exclude_file_names() {
    let stated = "[core]\n\texcludesFile = ~/my-ignore\n";
    let homes: [(&str, &[(&str, &str)]); 4] = [
        (
            "stated",
            &[
                (".gitconfig", stated),
                ("my-ignore", ".venv/\n"),
                (".config/git/ignore", "notes.txt\n"),
            ],
        ),
        ("default", &[(".config/git/ignore", ".venv/\n")]),
        (
            "later-word",
            &[
                (".config/git/config", "[core]\n\texcludesFile = ~/first\n"),
                ("first", "notes.txt\n"),
                (".gitconfig", "[core]\n\texcludesFile = ~/second\n"),
                ("second", ".venv/\n"),
            ],
        ),
        (
            "included",
            &[
                (".gitconfig", "[include]\n\tpath = ~/more\n"),
                ("more", stated),
                ("my-ignore", ".venv/\n"),
            ],
        ),
    ];
    let folder = with_unrecorded_work("user-excludes");
    let listed = Prepared::head().file("notes.txt", "notes\n");

    for (name, files) in homes {
        let home = folder.home().join(name);
        at_home(&home, files).expect("the home's files are written");

        let as_the_user = Repositories::of(User::at(&home))
            .working_tree(folder.path())
            .expect("the folder holds a working tree");

        assert_holds(&as_the_user, &listed);
        assert_eq!(
            listed_as(folder.path(), &User::at(&home)),
            Ok(listed_by_git(&home, folder.path())),
            "{name}"
        );
    }
    let as_no_user = Repository::open(folder.path(), &User::none())
        .expect("the folder is a repository")
        .working_tree()
        .expect("the repository has a working tree");
    assert_holds(
        &as_no_user,
        &listed.file(".venv/lib.py", OF_THE_ENVIRONMENT),
    );
}

/// A user is found by the values of git's three variables.
///
/// Scenario: on a clean checkout of the suite's head, `.venv/lib.py` and `notes.txt` are made, unrecorded. The members are two users. The first is given a configuration folder, as `XDG_CONFIG_HOME` gives one: its `git/ignore` names `.venv/`, and the `git/ignore` under the home's `.config`, which git then does not read, names `notes.txt`. The second is given one configuration file, as `GIT_CONFIG_GLOBAL` gives one: it states an exclude file that names `.venv/`, and the home's `.gitconfig`, which git then does not read, states one that names `notes.txt`.
///
/// Expected behavior:
/// - for each, the paths of the working tree hold `notes.txt` and no `.venv/lib.py`, as git's rule of where a user's configuration stands gives them.
#[test]
fn a_user_is_found_by_the_values_of_git_s_three_variables() {
    let folder = with_unrecorded_work("user-variables");
    let first = folder.home().join("first");
    let second = folder.home().join("second");
    at_home(
        &first,
        &[
            ("xdg/git/ignore", ".venv/\n"),
            (".config/git/ignore", "notes.txt\n"),
        ],
    )
    .expect("the home's files are written");
    at_home(
        &second,
        &[
            ("one-config", "[core]\n\texcludesFile = ~/right\n"),
            ("right", ".venv/\n"),
            (".gitconfig", "[core]\n\texcludesFile = ~/wrong\n"),
            ("wrong", "notes.txt\n"),
        ],
    )
    .expect("the home's files are written");
    let users = [
        (
            "a configuration folder",
            User::found_by(Some(first.clone()), Some(first.join("xdg")), None),
        ),
        (
            "one configuration file",
            User::found_by(Some(second.clone()), None, Some(second.join("one-config"))),
        ),
    ];

    for (name, user) in users {
        let listed = listed_as(folder.path(), &user).expect("the working tree is listed");

        let held = |path: &[u8]| listed.iter().any(|listed| listed == path);
        assert_eq!(
            (held(b"notes.txt"), held(b".venv/lib.py")),
            (true, false),
            "{name}"
        );
    }
}

/// The repository's own exclude file comes before the user's, as git reads the two.
///
/// Scenario: on a clean checkout of the suite's head, the repository's own configuration states `core.excludesFile` as a file that names `*.tmp`, and the user's `git/ignore` names `.venv/`; `.venv/lib.py`, `notes.txt` and `scratch.tmp` are made, unrecorded, and the working tree is read as the user.
///
/// Expected behavior:
/// - the tree holds the head's entries, `notes.txt` and `.venv/lib.py`, and no `scratch.tmp`;
/// - its paths are the ones that git itself lists as the same user.
#[test]
fn the_repository_s_own_exclude_file_comes_before_the_user_s() {
    let folder = with_unrecorded_work("user-after-own");
    let (home, top) = (folder.home(), folder.path());
    at_home(
        home,
        &[
            (".config/git/ignore", ".venv/\n"),
            ("of-the-repository", "*.tmp\n"),
        ],
    )
    .expect("the home's files are written");
    let own = home.join("of-the-repository");
    let own = own.to_str().expect("the folder's name is text");
    let _ = git(home, top, &["config", "--local", "core.excludesFile", own]);
    add(home, &Prepared::new().file("scratch.tmp", "scratch\n"), top);

    let working = Repository::open(top, &User::at(home))
        .expect("the folder is a repository")
        .working_tree()
        .expect("the repository has a working tree");

    let listed = Prepared::head()
        .file("notes.txt", "notes\n")
        .file(".venv/lib.py", OF_THE_ENVIRONMENT);
    assert_holds(&working, &listed);
    assert_eq!(
        listed_as(top, &User::at(home)),
        Ok(listed_by_git(home, top))
    );
}
