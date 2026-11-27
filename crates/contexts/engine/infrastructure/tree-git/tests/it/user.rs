// SPDX-License-Identifier: MIT OR Apache-2.0
//! That no file of a user's takes part in what a working tree lists: an
//! exclude file and a configuration, by each of the three ways in which
//! git finds a user's, the home, the configuration folder and the one
//! file of configuration that a process names, each held by a second run
//! of the test's own program as a process whose variables name that user.

use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use ordy_tree_git::Repository;
use ports_suite::tree::{Folder, Prepared, assert_holds};

use crate::git::{add, listed_by_git, listed_by_git_as, repository};
use crate::home::{at_home, listed};
use crate::room::room;

/// The variable that hands the repository's folder to the second run of a
/// test that runs itself.
const SECOND_RUN: &str = "ORDY_TREE_GIT_SECOND_RUN";

/// The rules that name two files of [`FILES`] as ignored: what a user's
/// exclude file holds, in a place where git looks for one unasked.
const RULES: &str = ".venv/\nscratch.py\n";

/// The files of the repository that each test makes, none recorded, each
/// with its text, in the order of their paths: the two that every user
/// names as ignored, one in the folder of a virtual environment and one
/// at the top; `app.py`, which no user names; and `tools/ignore`, which
/// holds the rules too, and which no file of the repository states.
const FILES: [(&str, &str); 4] = [
    (".venv/lib.py", "lib = 'of the environment'\n"),
    ("app.py", "app = 1\n"),
    ("scratch.py", "scratch = 1\n"),
    ("tools/ignore", RULES),
];

/// What a configuration of a user's holds: the setting that states the
/// repository's file `tools/ignore` as the exclude file, by a path that
/// the repository's own configuration could state, and that would then
/// be read.
const SETTING: &str = "[core]\n\texcludesFile = tools/ignore\n";

/// A user whose one file names two files of [`FILES`] as ignored: the
/// user's name, the file under the user's place, its text, [`RULES`] or
/// [`SETTING`], and the variable that leads git to it, with the path
/// under the place that the variable holds, where `HOME` alone does not
/// lead there. `HOME` is the folder `home` of the place for every user.
type User = (
    &'static str,
    &'static str,
    &'static str,
    Option<(&'static str, &'static str)>,
);

/// Asserts that no file of `users` changes what a working tree lists, for
/// the test `itself`, as the test's program names it, which calls this and
/// asserts nothing else. In a folder named `name`, a repository is made
/// that holds the files of [`FILES`], none recorded, and whose own files
/// ignore nothing. It checks that:
///
/// - as each user, git itself lists `app.py` and `tools/ignore` alone:
///   the user's file is one that git finds;
/// - a second run of the test, started as a process that holds that
///   user's variables and is handed the repository's folder, passes, and
///   ran one test: its tree holds the four files;
/// - as a user whose own files ignore nothing, git lists the four files;
/// - the tree's paths are the ones that git lists as that user.
///
/// # Panics
///
/// Where one of these fails, and where what prepares them cannot be made.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn assert_no_file_changes_the_listing(itself: &str, name: &str, users: &[User]) {
    let files = FILES.iter().fold(Prepared::new(), |files, (path, text)| {
        files.file(path, text)
    });
    if let Some(top) = std::env::var_os(SECOND_RUN) {
        let tree = Repository::open(Path::new(&top))
            .expect("the folder is a repository")
            .working_tree()
            .expect("the repository has a working tree");
        assert_holds(&tree, &files);
        return;
    }
    let folder = Folder::fresh(room(), name);
    let (nobody, top) = (folder.home(), folder.path());
    repository(nobody, top);
    add(nobody, &files, top);
    let program = std::env::current_exe().expect("the test's program has a path");

    for (user, file, text, more) in users {
        let place = nobody.join(user);
        at_home(&place, &[(file, text)]).expect("the user's file is written");
        let home = place.join("home");
        std::fs::create_dir_all(&home).expect("the user's home is made");
        let led = more.map(|(variable, under)| (variable, place.join(under)));
        let mut variables: Vec<(&str, &OsStr)> = vec![("HOME", home.as_os_str())];
        variables.extend(
            led.iter()
                .map(|(variable, held)| (*variable, held.as_os_str())),
        );

        let by_git = listed_by_git_as(&variables, top);
        let again = Command::new(&program)
            .args(["--exact", itself])
            .env_remove("XDG_CONFIG_HOME")
            .env_remove("GIT_CONFIG_GLOBAL")
            .envs(variables.iter().copied())
            .env(SECOND_RUN, top)
            .output()
            .expect("the test's program starts");

        assert_eq!(
            by_git,
            [b"app.py".to_vec(), b"tools/ignore".to_vec()],
            "{user}"
        );
        let told = String::from_utf8_lossy(&again.stdout);
        assert!(
            again.status.success() && told.contains("1 passed"),
            "{user}: {told}"
        );
    }
    let by_git = listed_by_git(nobody, top);
    assert_eq!(by_git, FILES.map(|(path, _)| path.as_bytes().to_vec()));
    assert_eq!(listed(top), Ok(by_git));
}

/// No file under a user's home, neither the exclude file in git's default place nor the configuration, changes what a working tree lists.
///
/// Scenario: a repository holds `app.py`, `scratch.py`, `.venv/lib.py` and `tools/ignore`, which names the two before it, none recorded, and no file of the repository's own ignores or states anything. The members are two users, each of whom names those two as ignored by one file under the home: the first in `.config/git/ignore`, where git looks for a user's exclude file unasked, and the second by the home's `.gitconfig`, which states `tools/ignore` as `core.excludesFile`, a path that the repository's own configuration could state. As each, git lists the working tree, and the test starts its own program once more, to run this test alone, as a process whose `HOME` is that user's and which is handed the repository's folder: that second run reads the working tree. Then git lists the working tree as a user whose own files ignore nothing, and the adapter lists it.
///
/// Expected behavior:
/// - as each user, git itself lists `app.py` and `tools/ignore` alone: the user's file is one that git finds;
/// - each second run passes, and ran one test: its tree holds the four files;
/// - as a user whose own files ignore nothing, git lists the four files;
/// - the tree's paths are the ones that git lists as that user.
#[test]
fn no_file_under_a_user_s_home_changes_what_a_working_tree_lists() {
    assert_no_file_changes_the_listing(
        "user::no_file_under_a_user_s_home_changes_what_a_working_tree_lists",
        "user-home",
        &[
            ("default", "home/.config/git/ignore", RULES, None),
            ("configuration", "home/.gitconfig", SETTING, None),
        ],
    );
}

/// No file under a user's configuration folder, neither the exclude file in git's default place nor the configuration, changes what a working tree lists.
///
/// Scenario: a repository holds `app.py`, `scratch.py`, `.venv/lib.py` and `tools/ignore`, which names the two before it, none recorded, and no file of the repository's own ignores or states anything. The members are two users, each with an empty home and a configuration folder, which `XDG_CONFIG_HOME` names, and each of whom names those two as ignored by one file under that folder: the first in `git/ignore`, where git looks for a user's exclude file unasked, and the second by the folder's `git/config`, which states `tools/ignore` as `core.excludesFile`, a path that the repository's own configuration could state. As each, git lists the working tree, and the test starts its own program once more, to run this test alone, as a process that holds that user's `HOME` and `XDG_CONFIG_HOME` and is handed the repository's folder: that second run reads the working tree. Then git lists the working tree as a user whose own files ignore nothing, and the adapter lists it.
///
/// Expected behavior:
/// - as each user, git itself lists `app.py` and `tools/ignore` alone: the user's file is one that git finds;
/// - each second run passes, and ran one test: its tree holds the four files;
/// - as a user whose own files ignore nothing, git lists the four files;
/// - the tree's paths are the ones that git lists as that user.
#[test]
fn no_file_under_a_user_s_configuration_folder_changes_what_a_working_tree_lists() {
    let folder = Some(("XDG_CONFIG_HOME", "xdg"));
    assert_no_file_changes_the_listing(
        "user::no_file_under_a_user_s_configuration_folder_changes_what_a_working_tree_lists",
        "user-folder",
        &[
            ("default", "xdg/git/ignore", RULES, folder),
            ("configuration", "xdg/git/config", SETTING, folder),
        ],
    );
}

/// The one file of configuration that a process names as its user's changes nothing of what a working tree lists.
///
/// Scenario: a repository holds `app.py`, `scratch.py`, `.venv/lib.py` and `tools/ignore`, which names the two before it, none recorded, and no file of the repository's own ignores or states anything. A user with an empty home has one file of configuration, which `GIT_CONFIG_GLOBAL` names, and it states `tools/ignore` as `core.excludesFile`, a path that the repository's own configuration could state. As that user, git lists the working tree, and the test starts its own program once more, to run this test alone, as a process that holds that user's `HOME` and `GIT_CONFIG_GLOBAL` and is handed the repository's folder: that second run reads the working tree. Then git lists the working tree as a user whose own files ignore nothing, and the adapter lists it.
///
/// Expected behavior:
/// - as that user, git itself lists `app.py` and `tools/ignore` alone: the user's file is one that git finds;
/// - the second run passes, and ran one test: its tree holds the four files;
/// - as a user whose own files ignore nothing, git lists the four files;
/// - the tree's paths are the ones that git lists as that user.
#[test]
fn the_one_file_of_configuration_that_a_process_names_changes_nothing_that_a_working_tree_lists() {
    let one_file = Some(("GIT_CONFIG_GLOBAL", "global"));
    assert_no_file_changes_the_listing(
        "user::the_one_file_of_configuration_that_a_process_names_changes_nothing_that_a_working_tree_lists",
        "user-one-file",
        &[("configuration", "global", SETTING, one_file)],
    );
}
