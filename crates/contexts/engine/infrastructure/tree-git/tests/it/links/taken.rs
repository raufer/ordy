// SPDX-License-Identifier: MIT OR Apache-2.0
//! How much of a file that holds a link's text is read, what one that
//! cannot be read gives, and which entry of the index decides whether a
//! path that is not merged is a link's.

use ordy_tree_git::Repository;
use ports::{Tree as _, TreeError};
use ports_suite::tree::Prepared;

use crate::git::{checkout, git, git_fed, states};
use crate::home::at_home;
use crate::home::held;
use crate::links::made::{NO_LINKS, file, indexed, link, status, without_links};
use crate::room::{Locked, holding, room};

/// How many bytes a link's target holds at most: 4,095.
const TARGET: usize = 4095;

/// A file that holds a link's text is read up to 4,095 bytes, and one that holds a byte more fails the listing by its name.
///
/// Scenario: a repository records `real.py` and a link `long` to it; git clones it with `core.symlinks = false`. In the clone the file at `long` is given 4,095 letters and the clone is listed; then it is given 4,096 and the clone is listed again. Each time git says what differs from its index, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - with 4,095 letters, `long` is a link whose target is those letters;
/// - with 4,096, the listing fails as unreadable, by the file `long` of the working tree, which holds more than 4,095 bytes;
/// - git names `long` as changed and not as changed in type both times: it takes a file of any size for the link.
#[test]
fn a_link_s_text_is_read_up_to_its_bound_and_a_longer_file_fails_the_listing_by_its_name() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("long", "real.py");
    let with_links = checkout(room(), "links-taken-bound-with", &recorded);
    let without = without_links(&with_links, "links-taken-bound");
    let (home, top) = (without.home(), without.path());
    let letters = |count: usize| "t".repeat(count);

    std::fs::write(top.join("long"), letters(TARGET)).expect("the file is written");
    let (at_the_bound, said_at_the_bound) = (held(top), status(home, top));
    std::fs::write(top.join("long"), letters(TARGET + 1)).expect("the file is written");
    let (past_the_bound, said_past_it) = (held(top), status(home, top));

    assert_eq!(
        at_the_bound,
        Ok(vec![link("long", &letters(TARGET)), file("real.py")])
    );
    assert_eq!(
        past_the_bound,
        Err(TreeError::Unreadable {
            what: "The file `long` of the working tree".to_owned(),
            why: "it holds more than 4095 bytes, the most that is read of one file".to_owned(),
        })
    );
    assert_eq!(
        [said_at_the_bound, said_past_it],
        [" M long\n", " M long\n"]
    );
}

/// A file that holds a link's text and that the system does not let be read fails the listing by its name, where git names the path as changed.
///
/// Scenario: a repository records `real.py` and a link `shut` to it; git clones it with `core.symlinks = false`. In the clone the file at `shut` is set to the mode `000` while the system itself is asked for the file's bytes, the clone is listed, and git says what differs from its index, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the system refuses the test the bytes;
/// - the listing fails as unreadable, by the file `shut` of the working tree, with the words in which the system refused;
/// - git names `shut` as changed, and stops at nothing.
#[test]
fn a_link_s_text_that_cannot_be_read_fails_the_listing_by_its_name() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("shut", "real.py");
    let with_links = checkout(room(), "links-taken-shut-with", &recorded);
    let without = without_links(&with_links, "links-taken-shut");
    let (home, top) = (without.home(), without.path());
    let shut = top.join("shut");

    let (not_read, listed, said) = {
        let _closed = Locked::at(&shut, 0o000).expect("the file's mode is set");
        (
            std::fs::read(&shut).map(|_| ()),
            held(top),
            status(home, top),
        )
    };

    let no_permission = not_read.expect_err("the test's user cannot read the file");
    assert_eq!(
        listed,
        Err(TreeError::Unreadable {
            what: "The file `shut` of the working tree".to_owned(),
            why: no_permission.to_string(),
        })
    );
    assert_eq!(said, " M shut\n");
}

/// A file that holds a link's text gives no bytes and no token: it is refused as a link is.
///
/// Scenario: a repository records `real.py` and a link `alias.py` to it; git clones it with `core.symlinks = false`. The clone's working tree is asked for the bytes of `alias.py`, for its token, and for the bytes of `real.py`.
///
/// Expected behavior:
/// - the bytes and the token of `alias.py` are each refused as not a file's;
/// - the bytes of `real.py` are given.
#[test]
fn a_file_that_holds_a_link_s_text_gives_no_bytes_and_no_token() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("alias.py", "real.py");
    let with_links = checkout(room(), "links-taken-refused-with", &recorded);
    let without = without_links(&with_links, "links-taken-refused");
    let tree = Repository::open(without.path())
        .and_then(|repository| repository.working_tree())
        .expect("the working tree is given");
    let path = |text: &str| ports::TreePath::new(text.as_bytes().to_vec()).expect("a path");
    let alias = path("alias.py");

    let bytes = tree.bytes(&alias);
    let token = tree.tokens(std::slice::from_ref(&alias)).map(|_| ());
    let of_the_file = tree.bytes(&path("real.py"));

    let not_a_file = TreeError::NotAFile { path: alias };
    assert_eq!(bytes, Err(not_a_file.clone()));
    assert_eq!(token, Err(not_a_file));
    assert_eq!(of_the_file, Ok(b"real = 1\n".to_vec()));
}

/// A path that is not merged is a link's by the entry from which git takes a file's mode there: its second stage, and else the first that it has.
///
/// Scenario: a repository states `core.symlinks = false` and holds three plain files, each of the text `real.py`. Its index is given three paths that are not merged. `ours` has a file at its first and third stages and a link at its second. `theirs` has a link at its first stage and a file at its third, and no second. `neither` has a link at its first and third stages and a file at its second. The working tree is listed; then git adds the three files, as a user whose own files ignore nothing, and is asked what its index holds.
///
/// Expected behavior:
/// - `ours` and `theirs` are each a link to `real.py`, and `neither` is a file;
/// - git records `ours` and `theirs` as links and `neither` as a file.
#[test]
fn a_path_that_is_not_merged_is_a_link_s_by_the_stage_that_git_takes_its_mode_from() {
    let folder = holding("links-taken-stages", &Prepared::new());
    let (home, top) = (folder.home(), folder.path());
    states(top, NO_LINKS);
    let text = [
        ("ours", "real.py"),
        ("theirs", "real.py"),
        ("neither", "real.py"),
    ];
    at_home(top, &text).expect("the files are written");
    let id = git(home, top, &["hash-object", "-w", "ours"]);
    let id = String::from_utf8_lossy(&id).trim().to_owned();
    let (a_file, a_link) = ("100644", "120000");
    let staged = [
        (a_file, 1, "ours"),
        (a_link, 2, "ours"),
        (a_file, 3, "ours"),
        (a_link, 1, "theirs"),
        (a_file, 3, "theirs"),
        (a_link, 1, "neither"),
        (a_file, 2, "neither"),
        (a_link, 3, "neither"),
    ]
    .map(|(mode, stage, path)| format!("{mode} {id} {stage}\t{path}\n"))
    .concat();
    let _ = git_fed(home, top, &["update-index", "--index-info"], &staged);

    let by_the_adapter = held(top);
    let _ = git(home, top, &["add", "ours", "theirs", "neither"]);
    let by_git: Vec<(String, String)> = indexed(home, top)
        .into_iter()
        .map(|(mode, _, path)| (path, mode))
        .collect();

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            file("neither"),
            link("ours", "real.py"),
            link("theirs", "real.py"),
        ])
    );
    let mode = |path: &str, mode: &str| (path.to_owned(), mode.to_owned());
    assert_eq!(
        by_git,
        [
            mode("neither", a_file),
            mode("ours", a_link),
            mode("theirs", a_link),
        ]
    );
}
