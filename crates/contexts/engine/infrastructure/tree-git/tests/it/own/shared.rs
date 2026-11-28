// SPDX-License-Identifier: MIT OR Apache-2.0
//! The shared index of a split index: where it is looked for, that it is
//! judged as the index is, that one which names a shared index itself is
//! not read, and that a refusal about it names it.

use std::os::unix::fs::symlink;

use crate::git::{git, listed_by_git, states, stopped_as};
use crate::home::{listed, these};
use crate::own::made::{
    LEAVES, NO_INDEX, SHARED, SPLIT, UNREAD, led_out, linked, refusal_at, refused, split, tracking,
};
use crate::room::FOLLOWED;

/// Why a split index whose shared index is not there refuses.
const NOT_THERE: &str = "it is not there, and a split index is not read without it";

/// Returns a repository named `name`, as `tracking` makes one, whose index
/// git has split, and where its one shared index stands.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn split_at(name: &str) -> (ports_suite::tree::Folder, std::path::PathBuf) {
    let folder = tracking(name);
    states(folder.path(), SPLIT);
    let own = folder.path().join(".git");
    let shared = split(folder.home(), folder.path(), &own).expect("git wrote one shared index");
    (folder, shared)
}

/// The shared index of a split index is read where it stands beside the index, and refuses the working tree where a link leads out of the repository's own folder to it.
///
/// Scenario: a repository with a rule that names `*.log`, a tracked `kept.log` and an untracked `new.py` and `noise.log` has its index split by git, which writes a shared index beside it and names it in the index. Its working tree is listed, and git lists it, as a user whose own files ignore nothing. Then the shared index is moved outside the repository, with a link in its place that is written by its whole path, and the working tree is asked for again.
///
/// Expected behavior:
/// - the listing holds `.gitignore`, `a.py`, `kept.log` and `new.py`, as git's does;
/// - with the link in place, the working tree is refused as unreadable, by the shared index that the index names, whose way leaves the repository's own folder.
#[test]
fn the_shared_index_of_a_split_index_is_judged_as_the_index_is() {
    let (folder, shared) = split_at("own-index-split");
    let (home, top) = (folder.home(), folder.path());

    let (by_the_adapter, by_git) = (listed(top), listed_by_git(home, top));
    led_out(home, &shared, "shared").expect("the shared index is moved and linked");
    let led_outside = refusal_at(top);

    assert_eq!(
        by_the_adapter,
        Ok(these([".gitignore", "a.py", "kept.log", "new.py"]))
    );
    assert_eq!(by_the_adapter, Ok(by_git));
    assert_eq!(led_outside, Some(refused(SHARED, LEAVES)));
}

/// The shared index is looked for in the repository's own folder, where git looks for it, wherever a link inside that folder leads the index's own way.
///
/// Scenario: a repository as above, its index split, has the index moved to the folder `kept` of its own folder, with a link in its place that is written from that folder; the shared index stays where git wrote it. Its working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the listing holds `.gitignore`, `a.py`, `kept.log` and `new.py`, which the two files track together;
/// - git lists the same.
#[test]
fn the_shared_index_is_looked_for_where_git_looks_for_it() {
    let (folder, _) = split_at("own-shared-beside");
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

/// A shared index that is not there, or that the system will not place, refuses the working tree by the shared index's own name.
///
/// Scenario: the members are three repositories as above, each with its index split and left where it stands. The first's shared index is removed. The second's is replaced by a link to a file that is not there. The third's is replaced by a link that names itself, so that the way to it passes more links than the system follows on one path. Each working tree is asked for.
///
/// Expected behavior:
/// - the first and the second are refused as unreadable, by the shared index that the index names, as not there;
/// - the third is refused so, as a way that passes more links than the system follows.
#[test]
fn a_shared_index_that_is_not_there_or_cannot_be_placed_refuses_by_its_own_name() {
    let [gone, dangling, looped] =
        ["gone", "dangling", "looped"].map(|name| split_at(&format!("own-shared-{name}")));
    for (_, shared) in [&gone, &dangling, &looped] {
        std::fs::remove_file(shared).expect("the shared index is removed");
    }
    symlink("no-such-file", &dangling.1).expect("the link is made");
    let its_own_name = looped.1.file_name().expect("the shared index has a name");
    symlink(its_own_name, &looped.1).expect("the link is made");

    let refusals = [&gone, &dangling, &looped].map(|(folder, _)| refusal_at(folder.path()));

    let too_many = format!(
        "the way to it passes more than {FOLLOWED} links, and the system follows no more on one path"
    );
    assert_eq!(
        refusals,
        [
            Some(refused(SHARED, NOT_THERE)),
            Some(refused(SHARED, NOT_THERE)),
            Some(refused(SHARED, &too_many)),
        ]
    );
}

/// A shared index that itself names a shared index refuses the working tree by its own name, and what it names is not read.
///
/// Scenario: a repository as above has its index split, and its shared index is then replaced by a copy of the index itself: a file that holds an index in git's form and names a shared index, as the index does. The working tree is asked for.
///
/// Expected behavior:
/// - the working tree is refused as unreadable, by the shared index that the index names, as one that names a shared index itself.
#[test]
fn a_shared_index_that_names_a_shared_index_refuses_the_working_tree() {
    let (folder, shared) = split_at("own-shared-chained");
    std::fs::copy(folder.path().join(".git/index"), &shared).expect("the index is copied");

    let refusal = refusal_at(folder.path());

    let names_one = "it names a shared index itself, and one shared index alone is read";
    assert_eq!(refusal, Some(refused(SHARED, names_one)));
}

/// A shared index that holds no index, or that the library's reader fails on, refuses the working tree by its own name and in the adapter's words.
///
/// Scenario: the members are three repositories as above, each with its index split. The first's shared index is replaced by a letter. In the second's, one byte of the time that its first entry records is changed, so that the checksum which the file states is no longer that of its bytes. The third's is replaced by the whole index of another such repository, which git did not split: an index in git's form whose checksum is not the id that the split index states. Each working tree is asked for.
///
/// Expected behavior:
/// - the first is refused as unreadable, by the shared index that the index names, as holding no index in git's form;
/// - the second and the third are refused so, each with no more than that the library does not read it.
#[test]
fn a_shared_index_that_cannot_be_read_refuses_by_its_own_name() {
    let [letter, changed, another] =
        ["letter", "changed", "another"].map(|name| split_at(&format!("own-shared-{name}")));
    std::fs::write(&letter.1, "Dear friend,\nthis is no index.\n").expect("it is written");
    let mut bytes = std::fs::read(&changed.1).expect("the shared index is read");
    // The header holds twelve bytes, and an entry opens with its time.
    if let Some(of_a_time) = bytes.get_mut(12) {
        *of_a_time ^= 0x55;
    }
    std::fs::write(&changed.1, bytes).expect("the shared index is written");
    let whole = tracking("own-shared-whole");
    std::fs::copy(whole.path().join(".git/index"), &another.1).expect("the index is copied");

    let refusals = [&letter, &changed, &another].map(|(folder, _)| refusal_at(folder.path()));

    assert_eq!(
        refusals,
        [
            Some(refused(SHARED, NO_INDEX)),
            Some(refused(SHARED, UNREAD)),
            Some(refused(SHARED, UNREAD)),
        ]
    );
}

/// The shared index of a linked working tree's split index is looked for in that tree's own folder.
///
/// Scenario: a repository as above is given a linked working tree outside it, which checks out `.gitignore` and `a.py`. In the linked tree, `seen.log` is written and tracked, though the rule names it; the repository then states that git keeps a split index, and git splits that tree's index, which writes the shared index in the tree's own folder, under the repository's. The linked working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - git wrote one shared index in the linked tree's own folder;
/// - the linked tree lists `.gitignore`, `a.py` and `seen.log`;
/// - git lists the same.
#[test]
fn the_shared_index_of_a_linked_working_tree_is_looked_for_in_its_own_folder() {
    let folder = tracking("own-shared-linked");
    let (tree, own) = linked(&folder);
    std::fs::write(tree.join("seen.log"), "seen\n").expect("the file is written");
    let _ = git(folder.home(), &tree, &["add", "--force", "seen.log"]);
    states(folder.path(), SPLIT);
    let shared = split(folder.home(), &tree, &own);

    let by_the_adapter = listed(&tree);

    assert!(shared.is_some());
    assert_eq!(
        by_the_adapter,
        Ok(these([".gitignore", "a.py", "seen.log"]))
    );
    assert_eq!(by_the_adapter, Ok(listed_by_git(folder.home(), &tree)));
}

/// A shared index that states no checksum cannot be held to the id by which the index names it, and refuses the working tree by its name, as git stops there.
///
/// Scenario: a repository as above has its index split by git, and the checksum at the end of its shared index, twenty bytes, is then overwritten with zeros, which is how an index states that it has none. The working tree is asked for, and git is asked for the paths that its index holds, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the working tree is refused as unreadable, by the shared index that the index names, which states no checksum;
/// - git stops too.
#[test]
fn a_shared_index_that_states_no_checksum_refuses_the_working_tree_by_its_name() {
    let (folder, shared) = split_at("own-index-split-unsealed");
    let (home, top) = (folder.home(), folder.path());
    let mut bytes = std::fs::read(&shared).expect("the shared index is read");
    let sealed = bytes.len().saturating_sub(20);
    bytes.truncate(sealed);
    bytes.extend_from_slice(&[0; 20]);
    std::fs::remove_file(&shared).expect("the shared index is removed");
    std::fs::write(&shared, bytes).expect("the shared index is written");

    let by_the_adapter = refusal_at(top);
    let git_stops = stopped_as(&[("HOME", home.as_os_str())], top, &["ls-files"]).is_some();

    let no_checksum =
        "it states no checksum, and a shared index is held to the id by which the index names it";
    assert_eq!(by_the_adapter, Some(refused(SHARED, no_checksum)));
    assert!(git_stops);
}
