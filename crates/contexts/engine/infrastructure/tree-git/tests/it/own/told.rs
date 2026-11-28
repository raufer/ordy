// SPDX-License-Identifier: MIT OR Apache-2.0
//! How a folder that holds a repository of its own is told, from what
//! git reads to tell one and from nothing outside the tree; and a
//! repository with no working tree, whose configuration is judged as any
//! other.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;

use ordy_tree_git::Repository;
use ports::{Stands, Tree, TreeError};
use ports_suite::tree::{Folder, Prepared};

use crate::git::{commit, git, listed_by_git};
use crate::home::at_home;
use crate::own::made::led_out;
use crate::room::{holding, room, working};

/// Returns what the working tree of `folder` holds: each path as text,
/// and whether a nested tree stands there.
fn held(folder: &Folder) -> Result<Vec<(String, bool)>, TreeError> {
    let entries = working(folder)?.entries()?;
    Ok(entries
        .into_iter()
        .map(|entry| {
            let path = String::from_utf8_lossy(entry.path.as_bytes()).into_owned();
            (path, entry.stands == Stands::Nested)
        })
        .collect())
}

/// A folder whose `.git` leads out of the tree is named as a nested tree and not entered, whatever stands where it leads; one whose `.git` names a folder of the tree is told by what stands there.
///
/// Scenario: a repository records `main.py` and holds four folders, each with a file `inside.py`. `tree` is a working tree that git linked to the repository, so that its `.git` file names a folder of the repository's own by its whole path, which is written with the top's own path before it. `gone` holds a `.git` file that names, by its whole path, a folder outside the repository in which nothing stands. `led` holds a `.git` that is a link, written by its whole path, to an empty folder outside the repository. `headed` holds a `.git` folder with an `objects` and a `refs` whose `HEAD` is a link, written by its whole path, to a file outside the repository. The working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the four folders are each one entry, a nested tree, and no file inside one is listed;
/// - `main.py` is listed, a file;
/// - git, which reads where the two lead, lists the files inside `gone` and `led`, and names `tree` as the adapter does.
#[test]
fn a_folder_whose_git_leads_out_of_the_tree_is_named_and_not_entered() {
    let folder = holding(
        "own-told-out",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let (home, top) = (folder.home(), folder.path());
    let _ = commit(home, top, "what the linked tree checks out");
    let adding = ["worktree", "add", "--quiet", "--detach", "tree"];
    let _ = git(home, top, &adding);
    let apart = home.join("apart");
    std::fs::create_dir_all(apart.join("empty")).expect("the folders are made");
    std::fs::write(apart.join("head"), "ref: refs/heads/main\n").expect("the file is written");
    let names_nothing = format!("gitdir: {}\n", apart.join("nothing").display());
    let files = [
        ("tree/inside.py", "inside = 1\n"),
        ("gone/inside.py", "inside = 1\n"),
        ("gone/.git", names_nothing.as_str()),
        ("led/inside.py", "inside = 1\n"),
        ("headed/inside.py", "inside = 1\n"),
    ];
    at_home(top, &files).expect("the files are written");
    symlink(apart.join("empty"), top.join("led/.git")).expect("the link is made");
    for made in ["headed/.git/objects", "headed/.git/refs"] {
        std::fs::create_dir_all(top.join(made)).expect("the folder is made");
    }
    symlink(apart.join("head"), top.join("headed/.git/HEAD")).expect("the link is made");

    let by_the_adapter = held(&folder);
    let by_git = listed_by_git(home, top);

    let nested = |name: &str| (name.to_owned(), true);
    assert_eq!(
        by_the_adapter,
        Ok(vec![
            nested("gone"),
            nested("headed"),
            nested("led"),
            ("main.py".to_owned(), false),
            nested("tree"),
        ])
    );
    let listed = |path: &str| by_git.contains(&path.as_bytes().to_vec());
    assert!(listed("gone/inside.py") && listed("led/inside.py") && listed("tree"));
}

/// A folder whose `.git` file names a folder of the tree whose `commondir` leads out of the tree is named as a nested tree and not entered.
///
/// Scenario: a repository holds `main.py` and two folders, each with a file `inside.py` and a `.git` file that names the folder `own` beside it, which holds a `HEAD` on a branch. In `linked/own` the `commondir` is a link, written by its whole path, to a file outside the repository. In `shared/own` the `commondir` is a file that names, by its whole path, a folder outside the repository in which nothing stands. The working tree is listed.
///
/// Expected behavior:
/// - the link is made;
/// - each of the two folders is one entry, a nested tree, and no file inside one is listed;
/// - `main.py` is listed, a file.
#[test]
fn a_folder_whose_commondir_leads_out_of_the_tree_is_named_and_not_entered() {
    let folder = holding(
        "own-told-common",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let (apart, top) = (folder.home().join("apart"), folder.path());
    let names_nothing = format!("{}\n", apart.join("nothing").display());
    let files = [
        ("linked/inside.py", "inside = 1\n"),
        ("linked/.git", "gitdir: own\n"),
        ("linked/own/HEAD", "ref: refs/heads/main\n"),
        ("shared/inside.py", "inside = 1\n"),
        ("shared/.git", "gitdir: own\n"),
        ("shared/own/HEAD", "ref: refs/heads/main\n"),
        ("shared/own/commondir", names_nothing.as_str()),
    ];
    at_home(top, &files).expect("the files are written");
    let made = symlink(apart.join("common"), top.join("linked/own/commondir"));

    let by_the_adapter = held(&folder);

    assert!(made.is_ok());
    assert_eq!(
        by_the_adapter,
        Ok(vec![
            ("linked".to_owned(), true),
            ("main.py".to_owned(), false),
            ("shared".to_owned(), true),
        ])
    );
}

/// A folder whose `.git` is a folder that holds a `commondir` is named as a nested tree without the file beside it that git does not read.
///
/// Scenario: a repository holds `main.py` and a folder `half` with a file `inside.py` and a `.git` folder that holds a `HEAD` on a branch and a `commondir` that names a folder in which nothing stands: no `objects`, no `refs`, and no `gitdir`, the file that the library reads beside a `commondir` and git does not. The working tree is listed.
///
/// Expected behavior:
/// - `half` is one entry, a nested tree, and the file inside it is not listed;
/// - `main.py` is listed, a file.
#[test]
fn a_folder_whose_git_holds_a_commondir_is_named_as_a_nested_tree() {
    let folder = holding(
        "own-told-half",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let files = [
        ("half/inside.py", "inside = 1\n"),
        ("half/.git/HEAD", "ref: refs/heads/main\n"),
        ("half/.git/commondir", "elsewhere\n"),
    ];
    at_home(folder.path(), &files).expect("the files are written");

    let by_the_adapter = held(&folder);

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            ("half".to_owned(), true),
            ("main.py".to_owned(), false)
        ])
    );
}

/// A folder whose `.git` holds a `HEAD` and neither an `objects` nor a `refs` is a folder of the tree, as the library tells it and as git does.
///
/// Scenario: a repository holds `main.py` and two folders, each with a file `inside.py`. `headed/.git` is a folder that holds a `HEAD` on a branch and nothing else. `named/.git` is a file that names the folder `own` beside it, which holds a `HEAD` on a branch and nothing else. The working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the tree lists `headed/inside.py`, `main.py`, `named/inside.py` and the `HEAD` of `named/own`, each a file, and no nested tree;
/// - git lists the same paths.
#[test]
fn a_folder_whose_git_holds_a_head_and_no_objects_is_a_folder_of_the_tree() {
    let folder = holding(
        "own-told-head",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let files = [
        ("headed/inside.py", "inside = 1\n"),
        ("headed/.git/HEAD", "ref: refs/heads/main\n"),
        ("named/inside.py", "inside = 1\n"),
        ("named/.git", "gitdir: own\n"),
        ("named/own/HEAD", "ref: refs/heads/main\n"),
    ];
    at_home(folder.path(), &files).expect("the files are written");

    let by_the_adapter = held(&folder);
    let by_git = listed_by_git(folder.home(), folder.path());

    let listed = [
        "headed/inside.py",
        "main.py",
        "named/inside.py",
        "named/own/HEAD",
    ];
    assert_eq!(
        by_the_adapter,
        Ok(listed.map(|path| (path.to_owned(), false)).to_vec())
    );
    assert_eq!(by_git, listed.map(|path| path.as_bytes().to_vec()).to_vec());
}

/// A repository with no working tree has its configuration judged before the library reads it, as any other.
///
/// Scenario: the members are two repositories that git made bare, each asked by its own folder. The first is left as made. The second's `config` is moved outside the repository, with a link in its place that is written by its whole path.
///
/// Expected behavior:
/// - the first is opened, and gives no working tree, which it says by its folder;
/// - the second is refused as unreadable, by the repository's own `config`, whose way leaves the folder that holds it.
#[test]
fn a_repository_with_no_working_tree_has_its_configuration_judged_as_any_other() {
    let [plain, led] = ["plain", "led"].map(|name| {
        let folder = Folder::fresh(room(), &format!("own-told-bare-{name}"));
        let made = ["init", "--quiet", "--bare"].map(OsStr::new);
        let _ = git(folder.home(), folder.path(), &made);
        folder
    });
    led_out(led.home(), &led.path().join("config"), "config").expect("the file is moved");

    let no_tree = Repository::open(plain.path()).and_then(|bare| bare.working_tree().map(|_| ()));
    let unread = Repository::open(led.path()).map(|_| ());

    assert_eq!(
        no_tree,
        Err(TreeError::NoWorkingTree {
            folder: plain.path().display().to_string()
        })
    );
    assert_eq!(
        unread,
        Err(TreeError::Unreadable {
            what: "The repository's own `config`".to_owned(),
            why: "the way to it leaves the folder that holds it, and no file reached so is read"
                .to_owned(),
        })
    );
}
