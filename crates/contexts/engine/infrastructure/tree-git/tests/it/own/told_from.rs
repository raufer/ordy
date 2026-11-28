// SPDX-License-Identifier: MIT OR Apache-2.0
//! From which folder a `.git` file's path is taken, and what makes a
//! nested tree where a file that tells one is not as git wants it: a
//! `.git` file that cannot be read or that holds more than is read of
//! one, a `commondir` that states nothing, cannot be read or cannot be
//! placed, and an `objects` or a `refs` that climbs out of its folder.

use std::os::unix::fs::symlink;
use std::path::Path;

use ports_suite::tree::{Folder, Prepared};

use crate::git::{listed_by_git, stopped_at_its_rules};
use crate::home::{at_home, these};
use crate::own::told::held;
use crate::room::{Locked, holding};

/// What the `HEAD` of a repository on the branch `main` holds.
const HEAD: &str = "ref: refs/heads/main\n";

/// Returns a repository named `name` that holds `main.py` and nothing
/// recorded.
fn of_one_file(name: &str) -> Folder {
    holding(name, &Prepared::new().file("main.py", "main = 1\n"))
}

/// Makes the folder `place` what git takes for a repository's own: a
/// `HEAD` on a branch, an `objects` and a `refs`.
fn own_folder_at(place: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(place.join("objects"))?;
    std::fs::create_dir_all(place.join("refs"))?;
    std::fs::write(place.join("HEAD"), HEAD)
}

/// A `.git` that is a link to a `.git` file elsewhere in the tree is told from the folder that holds the `.git`, as git tells it.
///
/// Scenario: a repository holds `main.py` and two folders, `one` and `two`, each with a file `inside.py` and a `.git` that is a link to a file kept in another folder of the tree. The file behind `one` is `shelf/a/named`, which states `../vault`: from `one` that is the folder `vault` of the top, which holds what git takes for a repository's own, and from the file's own folder it is nothing. The file behind `two` is `shelf/b/named`, which states `../crypt`: from `two` that is nothing, and from the file's own folder it is `shelf/crypt`, which holds what git takes for a repository's own. The working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `one` is one entry, a nested tree, and nothing inside it is listed;
/// - `two/inside.py` is listed, a file, and `two` is no nested tree;
/// - the other entries are the files `main.py`, `shelf/a/named`, `shelf/b/named`, `shelf/crypt/HEAD` and `vault/HEAD`;
/// - git lists the same paths.
#[test]
fn a_git_that_is_a_link_to_a_git_file_is_told_from_the_folder_that_holds_the_git() {
    let folder = of_one_file("own-from-holder");
    let top = folder.path();
    let files = [
        ("one/inside.py", "inside = 1\n"),
        ("two/inside.py", "inside = 1\n"),
        ("shelf/a/named", "gitdir: ../vault\n"),
        ("shelf/b/named", "gitdir: ../crypt\n"),
    ];
    at_home(top, &files).expect("the files are written");
    own_folder_at(&top.join("vault")).expect("the folder is made");
    own_folder_at(&top.join("shelf/crypt")).expect("the folder is made");
    symlink("../shelf/a/named", top.join("one/.git")).expect("the link is made");
    symlink("../shelf/b/named", top.join("two/.git")).expect("the link is made");

    let by_the_adapter = held(top);
    let by_git = listed_by_git(folder.home(), top);

    let a_file = |path: &str| (path.to_owned(), false);
    assert_eq!(
        by_the_adapter,
        Ok(vec![
            a_file("main.py"),
            ("one".to_owned(), true),
            a_file("shelf/a/named"),
            a_file("shelf/b/named"),
            a_file("shelf/crypt/HEAD"),
            a_file("two/inside.py"),
            a_file("vault/HEAD"),
        ])
    );
    assert_eq!(
        by_git,
        these([
            "main.py",
            "one",
            "shelf/a/named",
            "shelf/b/named",
            "shelf/crypt/HEAD",
            "two/inside.py",
            "vault/HEAD",
        ])
    );
}

/// A folder whose `.git` is a file that the system does not let be read is named as a nested tree, as git names it.
///
/// Scenario: a repository holds `main.py` and a folder `closed` with a file `inside.py` and a `.git` file at the mode `000`, which nobody may read while the working tree is listed. Git lists it too, as a user whose own files ignore nothing, and the system itself is asked for the file's bytes.
///
/// Expected behavior:
/// - the system refuses the test the bytes;
/// - `closed` is one entry, a nested tree, beside the file `main.py`;
/// - git names `closed` so too, and lists nothing inside it.
#[test]
fn a_folder_whose_git_file_cannot_be_read_is_named_as_a_nested_tree() {
    let folder = of_one_file("own-from-closed");
    let top = folder.path();
    let files = [
        ("closed/inside.py", "inside = 1\n"),
        ("closed/.git", "gitdir: own\n"),
    ];
    at_home(top, &files).expect("the files are written");
    let names = top.join("closed/.git");
    let locked = Locked::at(&names, 0o000).expect("the mode is set");

    let read = std::fs::read(&names);
    let by_the_adapter = held(top);
    let by_git = listed_by_git(folder.home(), top);
    drop(locked);

    assert!(read.is_err());
    assert_eq!(
        by_the_adapter,
        Ok(vec![
            ("closed".to_owned(), true),
            ("main.py".to_owned(), false)
        ])
    );
    assert_eq!(by_git, these(["closed", "main.py"]));
}

/// A `commondir` that holds no path, or that cannot be read, makes no nested tree, where git stops.
///
/// Scenario: the members are two repositories, each of which holds `main.py` and a folder `sub` with a file `inside.py` and a `.git` file that names the folder `own` beside it, which holds a `HEAD` on a branch, an `objects`, a `refs` and a `commondir`. The first's `commondir` is empty. The second's states `.` and is at the mode `000` while the working tree is listed. Git is asked for the untracked paths of each, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each working tree lists `main.py`, `sub/inside.py`, `sub/own/HEAD` and `sub/own/commondir`, each a file, and no nested tree;
/// - git stops at each.
#[test]
fn a_commondir_that_holds_no_path_or_cannot_be_read_makes_no_nested_tree() {
    let [blank, shut] = ["blank", "shut"].map(|name| {
        let folder = of_one_file(&format!("own-from-common-{name}"));
        let files = [
            ("sub/inside.py", "inside = 1\n"),
            ("sub/.git", "gitdir: own\n"),
        ];
        at_home(folder.path(), &files).expect("the files are written");
        own_folder_at(&folder.path().join("sub/own")).expect("the folder is made");
        folder
    });
    let common = |of: &Folder| of.path().join("sub/own/commondir");
    std::fs::write(common(&blank), "").expect("the file is written");
    std::fs::write(common(&shut), ".\n").expect("the file is written");
    let closed = common(&shut);
    let locked = Locked::at(&closed, 0o000).expect("the mode is set");

    let by_the_adapter = [&blank, &shut].map(|member| held(member.path()));
    let git_stops =
        [&blank, &shut].map(|member| stopped_at_its_rules(member.home(), member.path()).is_some());
    drop(locked);

    let listed = [
        "main.py",
        "sub/inside.py",
        "sub/own/HEAD",
        "sub/own/commondir",
    ];
    let files = Ok(listed.map(|path| (path.to_owned(), false)).to_vec());
    assert_eq!(by_the_adapter, [files.clone(), files]);
    assert_eq!(git_stops, [true, true]);
}

/// A `commondir` that the system will not place makes no nested tree, where git stops.
///
/// Scenario: a repository holds `main.py` and a folder `sub` with a file `inside.py` and a `.git` file that names the folder `own` beside it, which holds a `HEAD` on a branch, an `objects`, a `refs`, and a `commondir` that is a link to itself, so that the way to it passes more links than the system follows. The working tree is listed, and git is asked for its untracked paths, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the working tree lists `main.py`, `sub/inside.py`, `sub/own/HEAD` and the link `sub/own/commondir`, and no nested tree;
/// - git stops.
#[test]
fn a_commondir_that_the_system_will_not_place_makes_no_nested_tree() {
    let folder = of_one_file("own-from-common-looped");
    let top = folder.path();
    let files = [
        ("sub/inside.py", "inside = 1\n"),
        ("sub/.git", "gitdir: own\n"),
    ];
    at_home(top, &files).expect("the files are written");
    own_folder_at(&top.join("sub/own")).expect("the folder is made");
    symlink("commondir", top.join("sub/own/commondir")).expect("the link is made");

    let by_the_adapter = held(top);
    let git_stops = stopped_at_its_rules(folder.home(), top).is_some();

    let listed = [
        "main.py",
        "sub/inside.py",
        "sub/own/HEAD",
        "sub/own/commondir",
    ];
    assert_eq!(
        by_the_adapter,
        Ok(listed.map(|path| (path.to_owned(), false)).to_vec())
    );
    assert!(git_stops);
}

/// An `objects` or a `refs` is judged from the folder that holds it: a link that climbs out of that folder makes a nested tree, whatever stands where it leads in the tree.
///
/// Scenario: a repository holds `main.py`, a folder `store` with an `objects` and a `refs`, and two folders, each with a file `inside.py` and a `.git` folder that holds a `HEAD` on a branch. In `kept/.git` the `objects` and the `refs` are links written `../../store/objects` and `../../store/refs`, which climb out of the `.git` to the two folders of `store`. In `gone/.git` a `refs` folder stands, and `objects` is a link written `../../none/objects`, which climbs out of the `.git` to where nothing stands. The working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `gone` and `kept` are each one entry, a nested tree, beside the file `main.py`, and nothing inside either is listed;
/// - git names `kept` so too, and lists the file inside `gone`, where it finds no `objects`.
#[test]
fn an_objects_or_a_refs_that_climbs_out_of_the_folder_that_holds_it_makes_a_nested_tree() {
    let folder = of_one_file("own-from-climbs");
    let top = folder.path();
    let files = [
        ("kept/inside.py", "inside = 1\n"),
        ("kept/.git/HEAD", HEAD),
        ("gone/inside.py", "inside = 1\n"),
        ("gone/.git/HEAD", HEAD),
    ];
    at_home(top, &files).expect("the files are written");
    for made in ["store/objects", "store/refs", "gone/.git/refs"] {
        std::fs::create_dir_all(top.join(made)).expect("the folder is made");
    }
    symlink("../../store/objects", top.join("kept/.git/objects")).expect("the link is made");
    symlink("../../store/refs", top.join("kept/.git/refs")).expect("the link is made");
    symlink("../../none/objects", top.join("gone/.git/objects")).expect("the link is made");

    let by_the_adapter = held(top);
    let by_git = listed_by_git(folder.home(), top);

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            ("gone".to_owned(), true),
            ("kept".to_owned(), true),
            ("main.py".to_owned(), false),
        ])
    );
    assert_eq!(by_git, these(["gone/inside.py", "kept", "main.py"]));
}

/// A `.git` file is read up to 65,536 bytes: one of that size names its folder, and one that holds a byte more names nothing, where git reads it.
///
/// Scenario: a repository holds `main.py` and two folders, `brim` and `over`, each with a file `inside.py`, a folder `own` that holds what git takes for a repository's own, and a `.git` file that states `own` and is then filled with line ends: to 65,536 bytes in `brim`, and to 65,537 in `over`. The working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `brim` is one entry, a nested tree;
/// - `over` is none: `over/inside.py` and `over/own/HEAD` are listed, each a file, beside `main.py`;
/// - git, which reads more of such a file, names both folders as nested.
#[test]
fn a_git_file_is_read_up_to_its_bound_and_a_longer_one_names_nothing() {
    let folder = of_one_file("own-from-bound");
    let top = folder.path();
    let filled = |bytes: usize| format!("gitdir: own{}", "\n".repeat(bytes - 11));
    let (at_the_bound, past_it) = (filled(65_536), filled(65_537));
    let files = [
        ("brim/inside.py", "inside = 1\n"),
        ("brim/.git", at_the_bound.as_str()),
        ("over/inside.py", "inside = 1\n"),
        ("over/.git", past_it.as_str()),
    ];
    at_home(top, &files).expect("the files are written");
    own_folder_at(&top.join("brim/own")).expect("the folder is made");
    own_folder_at(&top.join("over/own")).expect("the folder is made");

    let by_the_adapter = held(top);
    let by_git = listed_by_git(folder.home(), top);

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            ("brim".to_owned(), true),
            ("main.py".to_owned(), false),
            ("over/inside.py".to_owned(), false),
            ("over/own/HEAD".to_owned(), false),
        ])
    );
    assert_eq!(by_git, these(["brim", "main.py", "over"]));
}
