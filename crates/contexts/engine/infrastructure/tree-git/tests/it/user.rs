// SPDX-License-Identifier: MIT OR Apache-2.0
//! The user whose own exclude file a working tree honours, held to what
//! git itself lists as the same user, and to git's rule of where a user's
//! configuration stands.

use std::path::{Path, PathBuf};
use std::process::Command;

use ordy_tree_git::{Repositories, Repository, User};
use ports::{Tree as _, TreeError, WorkingTrees as _};
use ports_suite::tree::{Folder, Prepared, assert_holds};

use crate::git::{add, checkout, git, listed_by_git};
use crate::room::{Locked, room};

/// The variable that hands the repository's folder to the second run of
/// the test that runs itself.
const SECOND_RUN: &str = "ORDY_TREE_GIT_SECOND_RUN";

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
/// Scenario: on a clean checkout of the suite's head, whose own files ignore nothing, `.venv/lib.py` and `notes.txt` are made, unrecorded. The members are five homes, in each of which the user's exclude file names `.venv/`. In the first, `.gitconfig` states `core.excludesFile` as `~/my-ignore`, and the default place, `git/ignore` under `.config`, names `notes.txt`. In the second, nothing states one, and the default place names `.venv/`. In the third, `git/config` under `.config` states a file that names `notes.txt`, and `.gitconfig`, which git reads after it, states one that names `.venv/`. In the fourth, `.gitconfig` includes `~/more`, which states `~/my-ignore`. In the fifth, `.gitconfig` includes `~/missing`, which is not there, and states `~/my-ignore`, and the default place names `notes.txt`. The working tree at the folder is asked as each user, and the repository is opened once as no user.
///
/// Expected behavior:
/// - as each user, the tree holds the head's entries and `notes.txt`, and nothing under `.venv`;
/// - as each user, its paths are the ones that git itself lists as the same user;
/// - as no user, the tree holds `.venv/lib.py` too.
#[test]
fn the_working_tree_ignores_what_the_user_s_own_exclude_file_names() {
    let stated = "[core]\n\texcludesFile = ~/my-ignore\n";
    let homes: [(&str, &[(&str, &str)]); 5] = [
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
        (
            "a-missing-include",
            &[
                (
                    ".gitconfig",
                    "[include]\n\tpath = ~/missing\n[core]\n\texcludesFile = ~/my-ignore\n",
                ),
                ("my-ignore", ".venv/\n"),
                (".config/git/ignore", "notes.txt\n"),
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

/// A user's configuration is read as far as it can be read.
///
/// Scenario: on a clean checkout of the suite's head, `.venv/lib.py` and `notes.txt` are made, unrecorded. The members are three homes, in each of which the configuration states an exclude file that names `.venv/`, and the default place, which is read only where no configuration states a file, names `notes.txt`. In the first, `.gitconfig` first includes a file under the home of a user by name, which this adapter expands for nobody. In the second, `.gitconfig` first includes itself. In the third, `git/config` under `.config` states the file, and `.gitconfig`, which is read after it, is at the mode `000`.
///
/// Expected behavior:
/// - the third's `.gitconfig` is a file that the test's user cannot read;
/// - as each user, the tree holds the head's entries and `notes.txt`, and nothing under `.venv`: what could be read of the configuration is honoured.
#[test]
fn a_user_s_configuration_is_read_as_far_as_it_can_be_read() {
    let stated = "[core]\n\texcludesFile = ~/my-ignore\n";
    let unexpanded = format!("[include]\n\tpath = ~nobody-of-that-name/more\n{stated}");
    let of_itself = format!("[include]\n\tpath = ~/.gitconfig\n{stated}");
    let rest = [
        ("my-ignore", ".venv/\n"),
        (".config/git/ignore", "notes.txt\n"),
    ];
    let homes = [
        ("unexpanded", ".gitconfig", unexpanded.as_str(), None),
        ("of-itself", ".gitconfig", of_itself.as_str(), None),
        ("unread", ".config/git/config", stated, Some(".gitconfig")),
    ];
    let folder = with_unrecorded_work("user-as-far");
    let listed = Prepared::head().file("notes.txt", "notes\n");

    for (name, file, text, closed) in homes {
        let home = folder.home().join(name);
        at_home(&home, &[(file, text)]).expect("the home's files are written");
        at_home(&home, &rest).expect("the home's files are written");
        let closed = closed.map(|closed| home.join(closed));
        let _locked = closed.as_ref().map(|closed| {
            std::fs::write(closed, stated).expect("the file is written");
            Locked::at(closed, 0o000).expect("the file's mode is set")
        });

        let as_the_user = Repositories::of(User::at(&home))
            .working_tree(folder.path())
            .expect("the folder holds a working tree");

        if let Some(closed) = &closed {
            assert!(std::fs::read(closed).is_err(), "{name}");
        }
        assert_holds(&as_the_user, &listed);
    }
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
    let found = |variables: [(&str, PathBuf); 2]| {
        User::found_by(|name| {
            variables
                .iter()
                .find(|(named, _)| *named == name)
                .map(|(_, value)| value.clone().into_os_string())
        })
    };
    let users = [
        (
            "a configuration folder",
            found([
                ("HOME", first.clone()),
                ("XDG_CONFIG_HOME", first.join("xdg")),
            ]),
        ),
        (
            "one configuration file",
            found([
                ("HOME", second.clone()),
                ("GIT_CONFIG_GLOBAL", second.join("one-config")),
            ]),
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

/// The repository's own exclude file is read as git reads it, from the user's home or from the top.
///
/// Scenario: the members are two clean checkouts of the suite's head with `.venv/lib.py` and `notes.txt` made, unrecorded. The first's own configuration states `core.excludesFile` as `~/of-the-repository`, a file of the user's home that names `notes.txt`. The second's states it as `tools/ignore`, a path that is not absolute, and that file of the working tree names `notes.txt`. Each working tree is listed as the user, and each repository is opened as no user too.
///
/// Expected behavior:
/// - as the user, each tree's paths hold `.venv/lib.py` and no `notes.txt`, and are the ones that git itself lists as the same user;
/// - as no user, the first is refused as unreadable, and the refusal names the exclude file that the repository states;
/// - as no user, the second holds `.venv/lib.py` and no `notes.txt` all the same.
#[test]
fn the_repository_s_own_exclude_file_is_read_from_the_user_s_home_or_from_the_top() {
    let from_home = with_unrecorded_work("user-own-home");
    let from_top = with_unrecorded_work("user-own-top");
    at_home(from_home.home(), &[("of-the-repository", "notes.txt\n")])
        .expect("the home's files are written");
    let rules = Prepared::new().file("tools/ignore", "notes.txt\n");
    add(from_top.home(), &rules, from_top.path());
    let stated = [
        (&from_home, "~/of-the-repository"),
        (&from_top, "tools/ignore"),
    ];
    let held = |listed: &[Vec<u8>], path: &[u8]| listed.iter().any(|listed| listed == path);

    for (folder, file) in stated {
        let (home, top) = (folder.home(), folder.path());
        let _ = git(home, top, &["config", "--local", "core.excludesFile", file]);

        let listed = listed_as(top, &User::at(home)).expect("the working tree is listed");

        assert_eq!(
            (held(&listed, b".venv/lib.py"), held(&listed, b"notes.txt")),
            (true, false),
            "{file}"
        );
        assert_eq!(listed, listed_by_git(home, top), "{file}");
    }
    let as_no_user = Repository::open(from_home.path(), &User::none()).map(|_| ());
    let named = format!(
        "The exclude file that the repository `{}` states",
        from_home.path().display()
    );
    assert!(
        matches!(&as_no_user, Err(TreeError::Unreadable { what, .. }) if *what == named),
        "{as_no_user:?}"
    );
    let listed = listed_as(from_top.path(), &User::none()).expect("the working tree is listed");
    assert_eq!(
        (held(&listed, b".venv/lib.py"), held(&listed, b"notes.txt")),
        (true, false)
    );
}

/// An exclude file that is stated as empty is none, at either level, and the default place is not read then.
///
/// Scenario: the members are two clean checkouts of the suite's head with `.venv/lib.py` and `notes.txt` made, unrecorded, each read as a user whose default place, `git/ignore` under `.config`, names `.venv/`. The first repository's own configuration states `core.excludesFile` as empty. The second user's `.gitconfig` states it as empty.
///
/// Expected behavior:
/// - each tree's paths hold `.venv/lib.py` and `notes.txt`: no exclude file is read, the default one neither;
/// - each tree's paths are the ones that git itself lists as the same user.
#[test]
fn an_exclude_file_that_is_stated_as_empty_is_none_at_either_level() {
    let of_the_repository = with_unrecorded_work("user-empty-own");
    let of_the_user = with_unrecorded_work("user-empty-user");
    for folder in [&of_the_repository, &of_the_user] {
        at_home(folder.home(), &[(".config/git/ignore", ".venv/\n")])
            .expect("the home's files are written");
    }
    let _ = git(
        of_the_repository.home(),
        of_the_repository.path(),
        &["config", "--local", "core.excludesFile", ""],
    );
    at_home(
        of_the_user.home(),
        &[(".gitconfig", "[core]\n\texcludesFile =\n")],
    )
    .expect("the home's files are written");

    for folder in [&of_the_repository, &of_the_user] {
        let (home, top) = (folder.home(), folder.path());

        let listed = listed_as(top, &User::at(home)).expect("the working tree is listed");

        let held = |path: &[u8]| listed.iter().any(|listed| listed == path);
        assert_eq!((held(b".venv/lib.py"), held(b"notes.txt")), (true, true));
        assert_eq!(listed, listed_by_git(home, top));
    }
}

/// No variable of the process that reads a tree, and no configuration of the user that runs it, takes part.
///
/// Scenario: on a clean checkout of the suite's head, `.venv/lib.py` and `notes.txt` are made, unrecorded, and a home is made whose `.gitconfig` states an exclude file that names `notes.txt`. The test then starts its own program once more, to run this test alone, as a process whose `HOME` is that home and which is handed the repository's folder: that second run reads the working tree as no user.
///
/// Expected behavior:
/// - the second run passes, and ran one test: its tree holds the head's entries, `.venv/lib.py` and `notes.txt`, which the home of its process names as ignored.
#[test]
fn no_variable_of_the_process_and_no_configuration_of_its_user_takes_part() {
    if let Some(top) = std::env::var_os(SECOND_RUN) {
        let tree = Repository::open(Path::new(&top), &User::none())
            .expect("the folder is a repository")
            .working_tree()
            .expect("the repository has a working tree");
        let held = Prepared::head()
            .file("notes.txt", "notes\n")
            .file(".venv/lib.py", OF_THE_ENVIRONMENT);
        assert_holds(&tree, &held);
        return;
    }
    let folder = with_unrecorded_work("user-of-the-process");
    at_home(
        folder.home(),
        &[
            (".gitconfig", "[core]\n\texcludesFile = ~/of-the-process\n"),
            ("of-the-process", "notes.txt\n"),
        ],
    )
    .expect("the home's files are written");
    let itself = std::env::current_exe().expect("the test's program has a path");

    let ran = Command::new(itself)
        .args([
            "--exact",
            "user::no_variable_of_the_process_and_no_configuration_of_its_user_takes_part",
        ])
        .env("HOME", folder.home())
        .env_remove("XDG_CONFIG_HOME")
        .env_remove("GIT_CONFIG_GLOBAL")
        .env(SECOND_RUN, folder.path())
        .output()
        .expect("the test's program starts");

    let told = String::from_utf8_lossy(&ran.stdout);
    assert!(ran.status.success() && told.contains("1 passed"), "{told}");
}
