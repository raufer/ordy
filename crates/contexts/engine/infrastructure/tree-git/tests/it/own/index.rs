// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a working tree's index stands, judged before the library opens
//! it, and what an index that is not there or cannot be read gives.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use crate::git::{git, listed_by_git, states};
use crate::home::{listed, these};
use crate::own::made::{INDEX, LEAVES, led_out, refusal_at, refused, tracking};
use crate::room::Locked;

/// What opens the refusal of the shared index of a split index.
const SHARED: &str = "The shared index that the repository's index names";

/// An index that is not there tracks nothing: every file of the working tree is then untracked, as for git.
///
/// Scenario: the members are two repositories, each with a rule that names `*.log`, a tracked `kept.log` that the rule names, and an untracked `new.py` and `noise.log`. The first's index is removed; the second's is replaced by a link that leads to no file. Each working tree is listed, and git itself lists the first, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each lists `.gitignore`, `a.py` and `new.py`, and no `kept.log`, which only the index kept listed;
/// - git lists the first so too.
#[test]
fn an_index_that_is_not_there_tracks_nothing() {
    let removed = tracking("own-index-removed");
    let dangling = tracking("own-index-dangling");
    std::fs::remove_file(removed.path().join(".git/index")).expect("the index is removed");
    std::fs::remove_file(dangling.path().join(".git/index")).expect("the index is removed");
    symlink("no-such-file", dangling.path().join(".git/index")).expect("the link is made");

    let (of_the_first, of_the_second) = (listed(removed.path()), listed(dangling.path()));

    let untracked = these([".gitignore", "a.py", "new.py"]);
    assert_eq!(of_the_first, Ok(untracked.clone()));
    assert_eq!(of_the_second, Ok(untracked));
    assert_eq!(
        of_the_first,
        Ok(listed_by_git(removed.home(), removed.path()))
    );
}

/// An index whose way leaves the repository's own folder refuses the working tree by the file's name, wherever the way leads.
///
/// Scenario: the members are two repositories as above, each with its index moved and a link in its place. The first's index stands outside the repository, and the link is written by its whole path. The second's stands at the working tree's top, and the link climbs to it from the repository's own folder. Each working tree is asked for.
///
/// Expected behavior:
/// - each is refused as unreadable, by the repository's index, whose way leaves the repository's own folder.
#[test]
fn an_index_whose_way_leaves_the_repository_s_own_folder_refuses_the_working_tree() {
    let outside = tracking("own-index-outside");
    let climbing = tracking("own-index-climbing");
    led_out(outside.home(), &outside.path().join(".git/index"), "index")
        .expect("the index is moved and linked");
    let at_the_top = climbing.path().join("kept-index");
    std::fs::rename(climbing.path().join(".git/index"), at_the_top).expect("the index is moved");
    symlink("../kept-index", climbing.path().join(".git/index")).expect("the link is made");

    let refusals = [refusal_at(outside.path()), refusal_at(climbing.path())];

    assert_eq!(
        refusals,
        [Some(refused(INDEX, LEAVES)), Some(refused(INDEX, LEAVES))]
    );
}

/// An index that a link leads to under the repository's own folder is read.
///
/// Scenario: a repository as above has its index moved to the folder `kept` of its own folder, with a link in its place that is written from that folder. Its working tree is listed, and git itself lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the listing holds `kept.log`, which the index alone keeps listed, with `.gitignore`, `a.py` and `new.py`;
/// - git lists the same.
#[test]
fn an_index_that_a_link_leads_to_under_the_repository_s_own_folder_is_read() {
    let folder = tracking("own-index-inside");
    let own = folder.path().join(".git");
    std::fs::create_dir(own.join("kept")).expect("the folder is made");
    std::fs::rename(own.join("index"), own.join("kept/index")).expect("the index is moved");
    symlink("kept/index", own.join("index")).expect("the link is made");

    let by_the_adapter = listed(folder.path());

    assert_eq!(
        by_the_adapter,
        Ok(these([".gitignore", "a.py", "kept.log", "new.py"]))
    );
    assert_eq!(
        by_the_adapter,
        Ok(listed_by_git(folder.home(), folder.path()))
    );
}

/// The index that a repository's own configuration names is read only where the way to it stays under the repository's own folder.
///
/// Scenario: a repository as above keeps, in the folder `kept` of its own folder and at its working tree's top, a copy of its index made before `kept.log` was tracked. Its configuration names an index by the library's key, in turn: the copy in its own folder, by a path from that folder; the same file by its whole path; and the copy at the top, by a climb from its own folder. After each the working tree is listed, or its refusal taken. Git, which has no such key, lists the tree under the first.
///
/// Expected behavior:
/// - under the path from its own folder, the tree lists `.gitignore`, `a.py` and `new.py`, as the named index tracks no `kept.log`;
/// - git lists `kept.log` too there, by the index that it always reads;
/// - under the whole path, and under the climb, the working tree is refused as unreadable, by the repository's index, whose way leaves the repository's own folder.
#[test]
fn an_index_that_the_configuration_names_is_read_only_where_its_way_stays_under_the_own_folder() {
    let folder = tracking("own-index-stated");
    let (home, top) = (folder.home(), folder.path());
    let own = top.join(".git");
    let _ = git(home, top, &["rm", "--quiet", "--cached", "kept.log"]);
    std::fs::create_dir(own.join("kept")).expect("the folder is made");
    std::fs::copy(own.join("index"), own.join("kept/other")).expect("the index is copied");
    std::fs::copy(own.join("index"), top.join("other")).expect("the index is copied");
    let _ = git(home, top, &["add", "--force", "kept.log"]);
    let whole: PathBuf = own.join("kept/other");
    let name = |path: &OsStr| {
        let naming = ["config", "--local", "gitoxide.core.indexFile"].map(OsStr::new);
        let _ = git(home, top, &[&naming[..], &[path]].concat());
    };

    name(OsStr::new("kept/other"));
    let (from_its_folder, by_git) = (listed(top), listed_by_git(home, top));
    name(whole.as_os_str());
    let by_its_whole_path = refusal_at(top);
    name(OsStr::new("../other"));
    let by_a_climb = refusal_at(top);

    assert_eq!(
        from_its_folder,
        Ok(these([".gitignore", "a.py", "new.py", "other"]))
    );
    assert_eq!(
        by_git,
        these([".gitignore", "a.py", "kept.log", "new.py", "other"])
    );
    assert_eq!(by_its_whole_path, Some(refused(INDEX, LEAVES)));
    assert_eq!(by_a_climb, Some(refused(INDEX, LEAVES)));
}

/// An index that cannot be read refuses the working tree in the system's words or in the adapter's, and never in words that hold a piece of it.
///
/// Scenario: the members are four repositories as above. The first's index is replaced by a letter, which is no index. The second's is replaced by a folder. The third's may be read by nobody while it is asked. The fourth's last byte, the end of the checksum that it states, is changed. Each working tree is asked for, and the system itself is asked for the bytes of the second's and of the third's.
///
/// Expected behavior:
/// - the first is refused as unreadable, by the repository's index, as holding no index in git's form, and nothing of the letter is said;
/// - the second and the third are refused so, each with the words in which the system refuses the test the bytes;
/// - the fourth is refused so, with no more than that the library does not read it.
#[test]
fn an_index_that_cannot_be_read_refuses_the_working_tree_in_words_that_hold_nothing_of_it() {
    let [letter, a_folder, closed, changed] = ["letter", "folder", "closed", "changed"]
        .map(|name| tracking(&format!("own-index-{name}")));
    let index = |of: &ports_suite::tree::Folder| of.path().join(".git/index");
    std::fs::write(index(&letter), "Dear friend,\nthis is no index.\n").expect("it is written");
    std::fs::remove_file(index(&a_folder)).expect("the index is removed");
    std::fs::create_dir(index(&a_folder)).expect("the folder is made");
    let mut bytes = std::fs::read(index(&changed)).expect("the index is read");
    if let Some(last) = bytes.last_mut() {
        *last ^= 0x55;
    }
    std::fs::write(index(&changed), bytes).expect("the index is written");

    let its_index = index(&closed);
    let (not_read, without_reading) = {
        let _closed = Locked::at(&its_index, 0o000).expect("the file's mode is set");
        (
            std::fs::read(&its_index).map(|_| ()),
            refusal_at(closed.path()),
        )
    };
    let no_bytes_of_a_folder = std::fs::read(index(&a_folder)).map(|_| ());
    let refusals = [letter.path(), a_folder.path(), changed.path()].map(refusal_at);

    let no_permission = not_read.expect_err("the test's user cannot read the file");
    let of_a_folder = no_bytes_of_a_folder.expect_err("a folder has no bytes to give");
    assert_eq!(
        refusals,
        [
            Some(refused(INDEX, "what it holds is no index in git's form")),
            Some(refused(INDEX, &of_a_folder.to_string())),
            Some(refused(INDEX, "the git library does not read it")),
        ]
    );
    assert_eq!(
        without_reading,
        Some(refused(INDEX, &no_permission.to_string()))
    );
}

/// The shared index of a split index is read where it stands beside the index, and refuses the working tree where a link leads out of the repository's own folder to it.
///
/// Scenario: a repository as above has its index split by git, which writes a shared index beside it and names it in the index. Its working tree is listed, and git lists it, as a user whose own files ignore nothing. Then the shared index is moved outside the repository, with a link in its place that is written by its whole path, and the working tree is asked for again.
///
/// Expected behavior:
/// - git wrote one shared index;
/// - the listing holds `.gitignore`, `a.py`, `kept.log` and `new.py`, as git's does;
/// - with the link in place, the working tree is refused as unreadable, by the shared index that the index names, whose way leaves the repository's own folder.
#[test]
fn the_shared_index_of_a_split_index_is_judged_as_the_index_is() {
    let folder = tracking("own-index-split");
    let (home, top) = (folder.home(), folder.path());
    states(top, "[core]\n\tsplitIndex = true\n");
    let _ = git(home, top, &["update-index", "--split-index"]);
    let shared: Vec<PathBuf> = std::fs::read_dir(top.join(".git"))
        .expect("the folder is listed")
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with("sharedindex.")
        })
        .map(|entry| entry.path())
        .collect();

    let (by_the_adapter, by_git) = (listed(top), listed_by_git(home, top));
    for file in &shared {
        led_out(home, file, "shared").expect("the shared index is moved and linked");
    }
    let led_outside = refusal_at(top);

    assert_eq!(shared.len(), 1);
    assert_eq!(
        by_the_adapter,
        Ok(these([".gitignore", "a.py", "kept.log", "new.py"]))
    );
    assert_eq!(by_the_adapter, Ok(by_git));
    assert_eq!(led_outside, Some(refused(SHARED, LEAVES)));
}
