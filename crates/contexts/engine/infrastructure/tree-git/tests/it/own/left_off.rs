// SPDX-License-Identifier: MIT OR Apache-2.0
//! The rules that the index holds for a folder which a sparse checkout
//! left off the disk: how they are refused where their object is gone,
//! and how many bytes they hold at most.

use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{add, checkout, git};
use crate::home::{paths, these};
use crate::room::{MOST, room, working};

/// What opens the refusal of such rules.
const LEFT_OFF: &str = "The rules of a folder that a sparse checkout left off the disk";

/// Returns a repository named `name` that records `a.py`, `in/kept.py`
/// and `out/.gitignore`, which holds `rules`, and whose sparse checkout
/// keeps `in` alone; `out/x.bak` and `out/y.py` are then written,
/// untracked.
fn sparse(name: &str, rules: &[u8]) -> Folder {
    let recorded = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("in/kept.py", "kept = 1\n")
        .file("out/.gitignore", rules);
    let folder = checkout(room(), name, &recorded);
    let (home, top) = (folder.home(), folder.path());
    let _ = git(home, top, &["sparse-checkout", "init", "--cone"]);
    let _ = git(home, top, &["sparse-checkout", "set", "in"]);
    let unrecorded = Prepared::new()
        .file("out/x.bak", "noise\n")
        .file("out/y.py", "y = 1\n");
    add(home, &unrecorded, top);
    folder
}

/// Returns rules of `size` bytes, the last of which name `*.bak`.
fn rules_of(size: usize) -> Vec<u8> {
    let mut rules = vec![b'#'; size - 7];
    rules.extend_from_slice(b"\n*.bak\n");
    rules
}

/// Returns the listing of the working tree of `folder`, or how it is
/// refused.
fn listing(folder: &Folder) -> Result<Vec<Vec<u8>>, TreeError> {
    paths(&working(folder)?)
}

/// The rules that the index holds for a folder are refused in the adapter's own words where the library does not give their object.
///
/// Scenario: a repository records a folder's `.gitignore`, and a sparse checkout leaves the folder off the disk; two untracked files are then written to it. The object that holds the rules is removed from the repository's own folder, and the working tree is listed.
///
/// Expected behavior:
/// - the listing is refused as unreadable, by the rules of a folder that a sparse checkout left off the disk, with no more than that the library does not give them.
#[test]
fn the_rules_that_the_index_holds_for_a_folder_are_refused_in_the_adapter_s_words() {
    let folder = sparse("own-left-off-gone", b"*.bak\n");
    let (home, top) = (folder.home(), folder.path());
    let id = git(home, top, &["rev-parse", "HEAD:out/.gitignore"]);
    let id = String::from_utf8_lossy(&id).trim().to_owned();
    let (opens, rest) = id.split_at(2);
    let object = top.join(".git/objects").join(opens).join(rest);
    std::fs::remove_file(object).expect("the object is removed");

    let listed = listing(&folder);

    assert_eq!(
        listed,
        Err(TreeError::Unreadable {
            what: LEFT_OFF.to_owned(),
            why: "the git library does not give them".to_owned(),
        })
    );
}

/// The rules that the index holds for a folder are read where they hold four mebibytes, and refused where they hold one byte more.
///
/// Scenario: the members are two repositories, each of which records a folder's `.gitignore` whose last line names `*.bak`, in the first of 4,194,304 bytes and in the second of one more; a sparse checkout leaves the folder off the disk, and an untracked `x.bak` and `y.py` are written to it. Each working tree is listed.
///
/// Expected behavior:
/// - the first lists `a.py`, `in/kept.py` and `out/y.py`, and no `out/x.bak`, which the last rule names;
/// - the second is refused as unreadable, by the rules of a folder that a sparse checkout left off the disk, as holding more than 4,194,304 bytes.
#[test]
fn the_rules_that_the_index_holds_for_a_folder_hold_four_mebibytes_at_most() {
    let at_the_bound = sparse("own-left-off-most", &rules_of(MOST));
    let past_it = sparse("own-left-off-more", &rules_of(MOST + 1));

    let (read, refused) = (listing(&at_the_bound), listing(&past_it));

    assert_eq!(read, Ok(these(["a.py", "in/kept.py", "out/y.py"])));
    assert_eq!(
        refused,
        Err(TreeError::Unreadable {
            what: LEFT_OFF.to_owned(),
            why: "they hold more than 4194304 bytes, the most that is read of one file".to_owned(),
        })
    );
}
