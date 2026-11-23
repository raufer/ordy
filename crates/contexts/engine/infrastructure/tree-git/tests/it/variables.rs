// SPDX-License-Identifier: MIT OR Apache-2.0
//! The user that the variables of a process name, held to what git itself
//! lists under the same variables, each set, empty or unset.

use std::ffi::OsStr;
use std::path::Path;

use ordy_tree_git::{Repository, User};
use ports::{Tree as _, TreeError};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, checkout, git, listed_by_git_as};
use crate::room::room;

/// The files that each test makes unrecorded: `kept.py`, which nothing
/// names, and one for each place of a user's that names it as ignored.
const MADE: [&str; 5] = [
    "kept.py",
    "by-gitconfig.py",
    "by-default.py",
    "by-xdg.py",
    "by-global.py",
];

/// Returns the user that `variables` name, as a process that holds them
/// and no other variable gives them.
fn user_of(variables: &[(&str, &OsStr)]) -> User {
    User::found_by(|name| {
        variables
            .iter()
            .find(|(named, _)| *named == name)
            .map(|(_, value)| value.to_os_string())
    })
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

/// Returns a clean checkout of the suite's head, named `name`, with each
/// file of [`MADE`] made in its working tree, recorded in no revision.
fn with_the_files_made(name: &str) -> Folder {
    let folder = checkout(room(), name, &Prepared::head());
    let made = MADE
        .iter()
        .fold(Prepared::new(), |made, file| made.file(file, "x = 1\n"));
    add(folder.home(), &made, folder.path());
    folder
}

/// Writes `text` to the file `name` under `folder`, with the folders above it.
///
/// # Panics
///
/// Where a folder or the file cannot be written.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn placed(folder: &Path, name: &str, text: &str) {
    let file = folder.join(name);
    if let Some(above) = file.parent() {
        std::fs::create_dir_all(above).expect("the folders are made");
    }
    std::fs::write(file, text).expect("the file is written");
}

/// The working tree lists, under each setting of git's variables, what git itself lists under the same variables, an empty value of each read as git reads it.
///
/// Scenario: a clean checkout of the suite's head holds the five files of `MADE`, made unrecorded. In a home, `.gitconfig` states an exclude file that names `by-gitconfig.py`, and the default place, `.config/git/ignore`, names `by-default.py`; beside it, a configuration folder's `git/ignore` names `by-xdg.py`, and a file of configuration states an exclude file that names `by-global.py`. A second such checkout states in its own configuration the exclude file `~/listed`. The members are eight settings: the home alone; the home with `GIT_CONFIG_GLOBAL` empty; the home with `GIT_CONFIG_GLOBAL` naming the file of configuration; the home with `XDG_CONFIG_HOME` and `GIT_CONFIG_GLOBAL` both empty; the home with the configuration folder and `GIT_CONFIG_GLOBAL` empty; `HOME` empty; `USERPROFILE` naming the home, with no `HOME`; and, for the second checkout, `HOME` empty. Each working tree is listed as the user that its variables name, and git lists it under the same variables and no other.
///
/// Expected behavior:
/// - under each, the tree's paths are the ones that git itself lists;
/// - the files of `MADE` that each leaves out are, in order: `by-gitconfig.py`; `by-default.py`, since no file of configuration is read; `by-global.py`; `by-default.py`, under the home's `.config`; `by-xdg.py`; none, the root being the home; none, on Unix, where git reads no `USERPROFILE`; and none, `~/listed` naming a file at the root, which is not there.
#[test]
fn the_working_tree_lists_what_git_lists_under_each_setting_of_its_variables() {
    let folder = with_the_files_made("variables-user");
    let stating = with_the_files_made("variables-stating");
    let _ = git(
        stating.home(),
        stating.path(),
        &["config", "--local", "core.excludesFile", "~/listed"],
    );
    let home = folder.home().join("home");
    let excluding = |list: &Path| format!("[core]\n\texcludesFile = {}\n", list.display());
    placed(&home, ".gitconfig", &excluding(&home.join("listed")));
    placed(&home, "listed", "by-gitconfig.py\n");
    placed(&home, ".config/git/ignore", "by-default.py\n");
    let (xdg, global) = (home.join("xdg"), home.join("global"));
    placed(&xdg, "git/ignore", "by-xdg.py\n");
    placed(&home, "global", &excluding(&home.join("global-list")));
    placed(&home, "global-list", "by-global.py\n");
    let (home, xdg, global) = (home.as_os_str(), xdg.as_os_str(), global.as_os_str());
    let empty = OsStr::new("");
    let settings: [(&Path, &[(&str, &OsStr)]); 8] = [
        (folder.path(), &[("HOME", home)]),
        (
            folder.path(),
            &[("HOME", home), ("GIT_CONFIG_GLOBAL", empty)],
        ),
        (
            folder.path(),
            &[("HOME", home), ("GIT_CONFIG_GLOBAL", global)],
        ),
        (
            folder.path(),
            &[
                ("HOME", home),
                ("XDG_CONFIG_HOME", empty),
                ("GIT_CONFIG_GLOBAL", empty),
            ],
        ),
        (
            folder.path(),
            &[
                ("HOME", home),
                ("XDG_CONFIG_HOME", xdg),
                ("GIT_CONFIG_GLOBAL", empty),
            ],
        ),
        (folder.path(), &[("HOME", empty)]),
        (folder.path(), &[("USERPROFILE", home)]),
        (stating.path(), &[("HOME", empty)]),
    ];

    let mut left_out = Vec::new();
    for (top, variables) in settings {
        let listed = listed_as(top, &user_of(variables));

        assert_eq!(
            listed,
            Ok(listed_by_git_as(variables, top)),
            "{variables:?}"
        );
        let listed = listed.unwrap_or_default();
        let held = |file: &&str| listed.iter().any(|path| path == file.as_bytes());
        let missing: Vec<&str> = MADE.into_iter().filter(|file| !held(file)).collect();
        left_out.push(missing);
    }
    let one = |file: &'static str| vec![file];
    assert_eq!(
        left_out,
        [
            one("by-gitconfig.py"),
            one("by-default.py"),
            one("by-global.py"),
            one("by-default.py"),
            one("by-xdg.py"),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ]
    );
}
