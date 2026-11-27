// SPDX-License-Identifier: MIT OR Apache-2.0
//! That nothing of whoever asks takes part in what a working tree lists:
//! no file of a user's, an exclude file or a configuration, by each of
//! the three ways in which git finds one, and no variable of git's own, a
//! ceiling of its search among them.
//! Each is held by a second run of the test's own program, as a process
//! that holds the variables in question and no other. That run is a test
//! of its own, which a plain run never starts, so that no variable of
//! the caller's decides how much a test of this file asserts.

use std::ffi::{OsStr, OsString};
use std::path::Path;
use std::process::Command;

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared, assert_holds};

use crate::git::{git, listed_by_git, listed_by_git_as, repository, stopped_as};
use crate::home::{at_home, listed, these};
use crate::room::{holding, room};

/// The variable that hands the repository's folder to the second run.
const HANDED: &str = "ORDY_TREE_GIT_SECOND_RUN";

/// The test that a second run runs, as the test's program names it.
const SECOND: &str = "user::a_process_that_is_handed_a_repository_lists_its_four_files";

/// The test that a second run runs where it is handed a folder beneath a
/// repository's top, as the test's program names it.
const SECOND_BENEATH: &str =
    "user::a_process_that_is_handed_a_folder_beneath_a_repository_s_top_is_told_the_top";

/// The rules that name two files of [`FILES`] as ignored: what a user's
/// exclude file holds, in a place where git looks for one unasked.
const RULES: &str = ".venv/\nscratch.py\n";

/// The files of the repository that each test makes, each with its text,
/// in the order of their paths: the two that every user names as ignored,
/// one in the folder of a virtual environment and one at the top;
/// `app.py`, which no user names; and `tools/ignore`, which holds the
/// rules too, and which no file of the repository states.
const FILES: [(&str, &str); 4] = [
    (".venv/lib.py", "lib = 'of the environment'\n"),
    ("app.py", "app = 1\n"),
    ("scratch.py", "scratch = 1\n"),
    ("tools/ignore", RULES),
];

/// The paths that git lists as a user who names two files of [`FILES`]
/// as ignored.
const LEFT: [&str; 2] = ["app.py", "tools/ignore"];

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

/// The variables that a process holds, each with its value.
type Variables<'held> = &'held [(&'static str, &'held OsStr)];

/// Returns the files of [`FILES`], as a tree is prepared with them.
fn the_four() -> Prepared {
    FILES.iter().fold(Prepared::new(), |files, (path, text)| {
        files.file(path, text)
    })
}

/// Returns a repository named `name`, with a home beside it, that holds
/// the files of [`FILES`], none recorded, and of whose own files none
/// ignores or states anything.
fn of_the_four(name: &str) -> Folder {
    holding(name, &the_four())
}

/// Starts the test's own program once more, to run `second` alone, as a
/// process that holds `variables`, the folder `handed`, and no other
/// variable; returns what that run wrote, where it failed or ran no test.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn read_again(second: &str, variables: Variables, handed: &Path) -> Result<(), String> {
    let program = std::env::current_exe().expect("the test's program has a path");
    let ran = Command::new(program)
        .args(["--ignored", "--exact", second])
        .env_clear()
        .envs(variables.iter().copied())
        .env(HANDED, handed)
        .output()
        .expect("the test's program starts");
    let told = String::from_utf8_lossy(&ran.stdout);
    if ran.status.success() && told.contains("1 passed") {
        Ok(())
    } else {
        Err(told.into_owned())
    }
}

/// Asserts that no file of `users` changes what a working tree lists, in
/// a repository named `name` that holds the files of [`FILES`], none
/// recorded, and of whose own files none ignores or states anything. It
/// checks that:
///
/// - as each user, git itself lists `app.py` and `tools/ignore` alone:
///   the user's file is one that git finds;
/// - a second run, as a process that holds that user's variables and no
///   other, passes, and ran one test: its tree holds the four files;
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
fn assert_no_file_changes_the_listing(name: &str, users: &[User]) {
    let folder = of_the_four(name);
    let (nobody, top) = (folder.home(), folder.path());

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
        let again = read_again(SECOND, &variables, top);

        assert_eq!(by_git, these(LEFT), "{user}");
        assert_eq!(again, Ok(()), "{user}");
    }
    let by_git = listed_by_git(nobody, top);
    assert_eq!(by_git, these(FILES.map(|(path, _)| path)));
    assert_eq!(listed(top), Ok(by_git));
}

/// A process that is handed a repository lists its four files, whatever else its variables hold.
///
/// Scenario: this is the second run of the other tests of this file, and a plain run never starts it: each of them starts the test's own program for this test alone, as a process whose variables it chose, and hands it, in `ORDY_TREE_GIT_SECOND_RUN`, the folder of a repository that holds the four files of `FILES`. The working tree at that folder is read.
///
/// Expected behavior:
/// - the tree holds the four files, each with its bytes.
#[test]
#[ignore = "the second run of the tests of this file, which start it by name as a process of their own making"]
fn a_process_that_is_handed_a_repository_lists_its_four_files() {
    let top = std::env::var_os(HANDED).expect("a first run hands the repository's folder over");

    let tree = Repository::open(Path::new(&top))
        .expect("the folder is a repository")
        .working_tree()
        .expect("the repository has a working tree");

    assert_holds(&tree, &the_four());
}

/// No file under a user's home, neither the exclude file in git's default place nor the configuration, changes what a working tree lists.
///
/// Scenario: a repository holds `app.py`, `scratch.py`, `.venv/lib.py` and `tools/ignore`, which names the two before it, none recorded, and no file of the repository's own ignores or states anything. The members are two users, each of whom names those two as ignored by one file under the home: the first in `.config/git/ignore`, where git looks for a user's exclude file unasked, and the second by the home's `.gitconfig`, which states `tools/ignore` as `core.excludesFile`, a path that the repository's own configuration could state. As each, git lists the working tree, and the test starts its own program once more, for the second run alone, as a process whose one variable is that user's `HOME` and which is handed the repository's folder: that run reads the working tree. Then git lists the working tree as a user whose own files ignore nothing, and the adapter lists it.
///
/// Expected behavior:
/// - as each user, git itself lists `app.py` and `tools/ignore` alone: the user's file is one that git finds;
/// - each second run passes, and ran one test: its tree holds the four files;
/// - as a user whose own files ignore nothing, git lists the four files;
/// - the tree's paths are the ones that git lists as that user.
#[test]
fn no_file_under_a_user_s_home_changes_what_a_working_tree_lists() {
    assert_no_file_changes_the_listing(
        "user-home",
        &[
            ("default", "home/.config/git/ignore", RULES, None),
            ("configuration", "home/.gitconfig", SETTING, None),
        ],
    );
}

/// No file under a user's configuration folder, neither the exclude file in git's default place nor the configuration, changes what a working tree lists.
///
/// Scenario: a repository holds `app.py`, `scratch.py`, `.venv/lib.py` and `tools/ignore`, which names the two before it, none recorded, and no file of the repository's own ignores or states anything. The members are two users, each with an empty home and a configuration folder, which `XDG_CONFIG_HOME` names, and each of whom names those two as ignored by one file under that folder: the first in `git/ignore`, where git looks for a user's exclude file unasked, and the second by the folder's `git/config`, which states `tools/ignore` as `core.excludesFile`, a path that the repository's own configuration could state. As each, git lists the working tree, and the test starts its own program once more, for the second run alone, as a process whose two variables are that user's `HOME` and `XDG_CONFIG_HOME` and which is handed the repository's folder: that run reads the working tree. Then git lists the working tree as a user whose own files ignore nothing, and the adapter lists it.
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
        "user-folder",
        &[
            ("default", "xdg/git/ignore", RULES, folder),
            ("configuration", "xdg/git/config", SETTING, folder),
        ],
    );
}

/// The one file of configuration that a process names as its user's changes nothing of what a working tree lists.
///
/// Scenario: a repository holds `app.py`, `scratch.py`, `.venv/lib.py` and `tools/ignore`, which names the two before it, none recorded, and no file of the repository's own ignores or states anything. A user with an empty home has one file of configuration, which `GIT_CONFIG_GLOBAL` names, and it states `tools/ignore` as `core.excludesFile`, a path that the repository's own configuration could state. As that user, git lists the working tree, and the test starts its own program once more, for the second run alone, as a process whose two variables are that user's `HOME` and `GIT_CONFIG_GLOBAL` and which is handed the repository's folder: that run reads the working tree. Then git lists the working tree as a user whose own files ignore nothing, and the adapter lists it.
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
        "user-one-file",
        &[("configuration", "global", SETTING, one_file)],
    );
}

/// An empty value of a variable that names a user changes nothing of what a working tree lists.
///
/// Scenario: a repository holds the four files of `FILES`, none recorded, and no file of its own ignores or states anything; a home's `.config/git/ignore` names `scratch.py` and `.venv/`. The members are three settings of a process's variables: `HOME` empty; that home with `XDG_CONFIG_HOME` empty; and that home with `GIT_CONFIG_GLOBAL` empty. Under each, git lists the working tree, and the test starts its own program once more, for the second run alone, as a process that holds those variables and no other and is handed the repository's folder.
///
/// Expected behavior:
/// - under an empty `HOME`, git itself lists the four files; under each of the other two, `app.py` and `tools/ignore` alone, the home's default place being read all the same;
/// - under each, the second run passes, and ran one test: its tree holds the four files.
#[test]
fn an_empty_value_of_a_variable_that_names_a_user_changes_nothing_that_a_working_tree_lists() {
    let folder = of_the_four("user-empty");
    let (nobody, top) = (folder.home(), folder.path());
    let home = nobody.join("home");
    at_home(&home, &[(".config/git/ignore", RULES)]).expect("the user's file is written");
    let (home, empty) = (home.as_os_str(), OsStr::new(""));
    let settings: [(Variables, Vec<Vec<u8>>); 3] = [
        (&[("HOME", empty)], these(FILES.map(|(path, _)| path))),
        (&[("HOME", home), ("XDG_CONFIG_HOME", empty)], these(LEFT)),
        (&[("HOME", home), ("GIT_CONFIG_GLOBAL", empty)], these(LEFT)),
    ];

    for (variables, left_by_git) in settings {
        let by_git = listed_by_git_as(variables, top);
        let again = read_again(SECOND, variables, top);

        assert_eq!(by_git, left_by_git, "{variables:?}");
        assert_eq!(again, Ok(()), "{variables:?}");
    }
}

/// No variable of git's own in a process changes what a working tree gives.
///
/// Scenario: a repository holds the four files of `FILES`; `app.py` is recorded in its index, and its own `info/exclude` names `app.py`, so that the file is listed only as long as that index is read. Beside it stand another repository, which holds nothing, and an empty folder. The members are five settings of a process's variables, each beside the home of a user whose own files ignore nothing: `GIT_DIR`, the other repository's own folder; `GIT_WORK_TREE`, the empty folder; `GIT_INDEX_FILE`, a path at which nothing stands; `GIT_CEILING_DIRECTORIES`, the folder above the repository; and `GIT_CONFIG_COUNT` with `GIT_CONFIG_KEY_0` and `GIT_CONFIG_VALUE_0`, which state `tools/ignore` as `core.excludesFile`. Under each, the test starts its own program once more, for the second run alone, as a process that holds those variables and no other and is handed the repository's folder; and the adapter lists the working tree in the test's own process.
///
/// Expected behavior:
/// - the tree's paths are the four files;
/// - under each setting, the second run passes, and ran one test: its tree holds the four files.
#[test]
fn no_variable_of_git_s_own_in_a_process_changes_what_a_working_tree_gives() {
    let folder = of_the_four("user-git-s-own");
    let (nobody, top) = (folder.home(), folder.path());
    let _ = git(nobody, top, &["add", "--force", "app.py"]);
    std::fs::write(top.join(".git/info/exclude"), "app.py\n").expect("the file is written");
    let other = Folder::fresh(room(), "user-git-s-other");
    repository(other.home(), other.path());
    let one = |name: &'static str, value: OsString| vec![(name, value)];
    let settings: [(&str, Vec<(&str, OsString)>); 5] = [
        ("GIT_DIR", one("GIT_DIR", other.path().join(".git").into())),
        ("GIT_WORK_TREE", one("GIT_WORK_TREE", other.home().into())),
        (
            "GIT_INDEX_FILE",
            one("GIT_INDEX_FILE", nobody.join("no-index").into()),
        ),
        (
            "GIT_CEILING_DIRECTORIES",
            one("GIT_CEILING_DIRECTORIES", room().into()),
        ),
        (
            "GIT_CONFIG_COUNT",
            vec![
                ("GIT_CONFIG_COUNT", "1".into()),
                ("GIT_CONFIG_KEY_0", "core.excludesFile".into()),
                ("GIT_CONFIG_VALUE_0", "tools/ignore".into()),
            ],
        ),
    ];

    let by_the_adapter = listed(top);
    let seen = settings.map(|(setting, held)| {
        let mut variables: Vec<(&str, &OsStr)> = vec![("HOME", nobody.as_os_str())];
        variables.extend(held.iter().map(|(name, value)| (*name, value.as_os_str())));
        (setting, read_again(SECOND, &variables, top))
    });

    assert_eq!(by_the_adapter, Ok(these(FILES.map(|(path, _)| path))));
    assert_eq!(
        seen,
        [
            "GIT_DIR",
            "GIT_WORK_TREE",
            "GIT_INDEX_FILE",
            "GIT_CEILING_DIRECTORIES",
            "GIT_CONFIG_COUNT",
        ]
        .map(|setting| (setting, Ok(())))
    );
}

/// A process that is handed a folder beneath a repository's top is told the top, whatever else its variables hold.
///
/// Scenario: this is a second run, which a plain run never starts: the test of a ceiling starts the test's own program for this test alone, as a process whose variables it chose, and hands it, in `ORDY_TREE_GIT_SECOND_RUN`, a folder that stands beneath the top of a repository. That folder is opened.
///
/// Expected behavior:
/// - the folder is refused as inside a repository, and the top that the refusal gives is the nearest folder above it that holds a `.git`, as the system gives that folder.
#[test]
#[ignore = "a second run, which the test of a ceiling starts by name as a process of its own making"]
fn a_process_that_is_handed_a_folder_beneath_a_repository_s_top_is_told_the_top() {
    let beneath = std::env::var_os(HANDED).expect("a first run hands the folder over");
    let beneath = Path::new(&beneath);
    let holds_a_repository = |above: &&Path| above.join(".git").exists();
    let top = beneath.ancestors().skip(1).find(holds_a_repository);
    let top = top.expect("the folder stands beneath a top");
    let top = std::fs::canonicalize(top).expect("the top resolves");

    let refused = Repository::open(beneath).map(|_| ());

    assert_eq!(
        refused,
        Err(TreeError::InsideRepository {
            folder: beneath.display().to_string(),
            top: top.display().to_string(),
            resolved: true,
        })
    );
}

/// A ceiling of git's own in a process does not hide the repository that a folder lies in.
///
/// Scenario: a repository holds the four files of `FILES`, none recorded, and a folder `tools/inner`, two folders beneath its top. A process holds the home of a user whose own files ignore nothing and `GIT_CEILING_DIRECTORIES`, set to the folder `tools` between the two, into which git then does not climb to look for a repository. In `tools/inner`, git is asked for the top; and the test starts its own program once more, for the second run of a folder beneath a top alone, as a process that holds those two variables and no other and is handed that folder.
///
/// Expected behavior:
/// - under that ceiling, git itself stops, and says that the folder is in no git repository;
/// - the second run passes, and ran one test: the folder is refused as inside the repository, with its top.
#[test]
fn a_ceiling_of_git_s_own_does_not_hide_the_repository_that_a_folder_lies_in() {
    let folder = of_the_four("user-ceiling");
    let (nobody, top) = (folder.home(), folder.path());
    let (ceiling, beneath) = (top.join("tools"), top.join("tools/inner"));
    std::fs::create_dir(&beneath).expect("the folder is made");
    let variables: [(&str, &OsStr); 2] = [
        ("HOME", nobody.as_os_str()),
        ("GIT_CEILING_DIRECTORIES", ceiling.as_os_str()),
    ];

    let by_git = stopped_as(&variables, &beneath, &["rev-parse", "--show-toplevel"]);
    let again = read_again(SECOND_BENEATH, &variables, &beneath);

    assert!(
        by_git
            .as_deref()
            .is_some_and(|said| said.contains("not a git repository")),
        "{by_git:?}"
    );
    assert_eq!(again, Ok(()));
}
