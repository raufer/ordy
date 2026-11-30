// SPDX-License-Identifier: MIT OR Apache-2.0
//! One repository, one listing: a checkout in which git wrote each link
//! as a plain file is listed as the checkout that holds the links; and a
//! plain file is a link's text only where the repository's own
//! configuration states that the system has no links and the index
//! holds the path as a link.

use std::os::unix::fs::symlink;

use ordy_tree_git::Repository;
use ports_suite::tree::{Prepared, assert_holds, assert_refuses};

use crate::git::{checkout, commit, listed_by_git, states};
use crate::home::{at_home, held, these};
use crate::links::made::{NO_LINKS, file, indexed, link, status, without_links};
use crate::room::room;

/// One repository gives one listing, entry for entry, where its checkout holds links and where it holds each link as a plain file because the repository's own configuration states that the system has none.
///
/// Scenario: the head that every adapter is given, with its four links, to a file, to a folder and out of the tree, is recorded in a repository whose working tree holds the links. Git clones it into a second folder with `core.symlinks = false` stated for the clone. Git is asked what the second's index holds and what differs from it, as a user whose own files ignore nothing, and both working trees are listed.
///
/// Expected behavior:
/// - in the second checkout a plain file stands at each of the four links' paths;
/// - git's index holds each of the four there as a link, and git names no path of the second checkout as changed: it takes each file for its link;
/// - the second working tree holds what was prepared, each link with its target byte for byte, and refuses a link's bytes and token as a link's;
/// - the two working trees give the same entries.
#[test]
fn one_repository_gives_one_listing_with_links_and_with_each_link_as_a_plain_file() {
    let prepared = Prepared::head();
    let with_links = checkout(room(), "links-text-with", &prepared);
    let without = without_links(&with_links, "links-text-without");
    let (home, top) = (without.home(), without.path());
    let links = [
        "links/escape",
        "links/folder",
        "links/moving",
        "links/was_file.py",
    ];

    let plain = links
        .map(|path| std::fs::symlink_metadata(top.join(path)).is_ok_and(|stands| stands.is_file()));
    let as_links: Vec<String> = indexed(home, top)
        .into_iter()
        .filter(|(mode, _, _)| mode == "120000")
        .map(|(_, _, path)| path)
        .collect();
    let changed = status(home, top);
    let tree = Repository::open(top).and_then(|repository| repository.working_tree());
    let (first, second) = (held(with_links.path()), held(top));

    assert_eq!(plain, [true; 4]);
    assert_eq!(as_links, links.map(str::to_owned).to_vec());
    assert_eq!(changed, "");
    let tree = tree.expect("the second working tree is given");
    assert_holds(&tree, &prepared);
    assert_refuses(&tree, &prepared);
    assert!(first.is_ok());
    assert_eq!(second, first);
}

/// A plain file at a path that the index holds as a link is the link's text only where the repository's own configuration states that the system has no links.
///
/// Scenario: the members are four repositories, each of which records `real.py` and a link `alias.py` to it, and in each of which the link is then replaced by a plain file that holds `real.py`, the link's text. The first states nothing of links. The second states `core.symlinks = true`. The third states nothing, and the configuration of the user who asks git states `core.symlinks = false`. The fourth states `core.symlinks = false` itself. Each is listed, and git says what differs from its index, as the user of that repository's home.
///
/// Expected behavior:
/// - the first three list `alias.py` as a file, and the fourth as a link to `real.py`;
/// - git names `alias.py` as changed in type in the first two, and names nothing in the third, which it reads by the user's setting, nor in the fourth.
#[test]
fn a_plain_file_is_a_link_s_text_only_where_the_repository_itself_states_no_links() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("alias.py", "real.py");
    let [silent, stating_links, by_the_user, stating_none] = ["silent", "true", "user", "false"]
        .map(|name| checkout(room(), &format!("links-text-only-{name}"), &recorded));
    states(stating_links.path(), "[core]\n\tsymlinks = true\n");
    at_home(by_the_user.home(), &[(".gitconfig", NO_LINKS)]).expect("the file is written");
    states(stating_none.path(), NO_LINKS);
    let members = [&silent, &stating_links, &by_the_user, &stating_none];
    for member in members {
        let alias = member.path().join("alias.py");
        std::fs::remove_file(&alias).expect("the link is removed");
        std::fs::write(alias, "real.py").expect("the file is written");
    }

    let listed = members.map(|member| held(member.path()));
    let changed = members.map(|member| status(member.home(), member.path()));

    let as_a_file = Ok(vec![file("alias.py"), file("real.py")]);
    let as_a_link = Ok(vec![link("alias.py", "real.py"), file("real.py")]);
    assert_eq!(
        listed,
        [as_a_file.clone(), as_a_file.clone(), as_a_file, as_a_link]
    );
    assert_eq!(changed, [" T alias.py\n", " T alias.py\n", "", ""]);
}

/// Where links are text, an untracked file is a file, a link that stands is read as a link, and a folder at a link's path is a folder.
///
/// Scenario: a repository records `real.py`, `plain.py` and three links, `first`, `second` and `third`, each to `real.py`; git clones it with `core.symlinks = false`, so that each link is a plain file. In the clone an untracked file `loose` is written that holds `real.py`, as a link's text would; the file at `second` is replaced by a link to `other.py`; and the file at `third` is replaced by a folder that holds `inside.py`. The clone is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `first` is a link to `real.py`, by the file's text;
/// - `loose` is a file, since the index does not hold it, and so are `plain.py` and `real.py`, which the index holds as files;
/// - `second` is a link to `other.py`, as the link that stands there states;
/// - `third/inside.py` is a file, and `third` is no entry;
/// - git lists the same paths, and `third` beside them, which its index still holds.
#[test]
fn where_links_are_text_an_untracked_file_is_a_file_and_a_link_that_stands_is_a_link() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .file("plain.py", "real.py")
        .link("first", "real.py")
        .link("second", "real.py")
        .link("third", "real.py");
    let with_links = checkout(room(), "links-text-mixed-with", &recorded);
    let without = without_links(&with_links, "links-text-mixed");
    let (home, top) = (without.home(), without.path());
    std::fs::write(top.join("loose"), "real.py").expect("the file is written");
    std::fs::remove_file(top.join("second")).expect("the file is removed");
    symlink("other.py", top.join("second")).expect("the link is made");
    std::fs::remove_file(top.join("third")).expect("the file is removed");
    at_home(top, &[("third/inside.py", "inside = 1\n")]).expect("the file is written");

    let by_the_adapter = held(top);
    let by_git = listed_by_git(home, top);

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            link("first", "real.py"),
            file("loose"),
            file("plain.py"),
            file("real.py"),
            link("second", "other.py"),
            file("third/inside.py"),
        ])
    );
    assert_eq!(
        by_git,
        these([
            "first",
            "loose",
            "plain.py",
            "real.py",
            "second",
            "third",
            "third/inside.py",
        ])
    );
}

/// A link that a checkout holds as a plain file is listed with a target that no link on a disk holds: one with a NUL byte in it, and an empty one.
///
/// Scenario: a repository records `real.py` and two links to it, `cut` and `emptied`; git clones it with `core.symlinks = false`. In the clone the file at `cut` is given the bytes `real.py`, a NUL byte and `tail`, and the file at `emptied` is made empty. The clone is listed.
///
/// Expected behavior:
/// - `cut` is a link whose target is exactly those bytes, the NUL byte and what follows it among them;
/// - `emptied` is a link with an empty target, and `real.py` a file.
#[test]
fn a_plain_file_s_link_keeps_a_nul_byte_and_an_empty_target() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("cut", "real.py")
        .link("emptied", "real.py");
    let with_links = checkout(room(), "links-text-nul-with", &recorded);
    let without = without_links(&with_links, "links-text-nul");
    let top = without.path();
    std::fs::write(top.join("cut"), b"real.py\0tail").expect("the file is written");
    std::fs::write(top.join("emptied"), "").expect("the file is written");

    let by_the_adapter = held(top);

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            link("cut", "real.py\0tail"),
            link("emptied", ""),
            file("real.py"),
        ])
    );
}

/// A link's text is the file's bytes as they stand, whatever was written there since the checkout.
///
/// Scenario: a repository records `real.py` and two links to it, `emptied` and `edited`; git clones it with `core.symlinks = false`. In the clone the file at `emptied` is made empty, and the file at `edited` is given the bytes `../else where\n`, a line end among them. The change is recorded by git, as a user whose own files ignore nothing, after the clone is listed, and git is asked what its index then holds.
///
/// Expected behavior:
/// - `emptied` is a link with an empty target, and `edited` a link whose target is the file's bytes to the last, the line end too;
/// - git records both paths as links still.
#[test]
fn a_link_s_text_is_the_file_s_bytes_as_they_stand() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("edited", "real.py")
        .link("emptied", "real.py");
    let with_links = checkout(room(), "links-text-bytes-with", &recorded);
    let without = without_links(&with_links, "links-text-bytes");
    let (home, top) = (without.home(), without.path());
    std::fs::write(top.join("emptied"), "").expect("the file is written");
    std::fs::write(top.join("edited"), "../else where\n").expect("the file is written");

    let by_the_adapter = held(top);
    let _ = commit(home, top, "the two texts changed");
    let recorded_as: Vec<(String, String)> = indexed(home, top)
        .into_iter()
        .map(|(mode, _, path)| (path, mode))
        .collect();

    assert_eq!(
        by_the_adapter,
        Ok(vec![
            link("edited", "../else where\n"),
            link("emptied", ""),
            file("real.py"),
        ])
    );
    let mode = |path: &str, mode: &str| (path.to_owned(), mode.to_owned());
    assert_eq!(
        recorded_as,
        [
            mode("edited", "120000"),
            mode("emptied", "120000"),
            mode("real.py", "100644"),
        ]
    );
}

/// A file is a link's text by the name that the repository folds: where it ignores case, a file whose name differs from the index's path by case alone is the link.
///
/// Scenario: a repository records `real.py` and a link `alias.py` to it; git clones it with `core.symlinks = false`, and the clone is made to state `core.ignoreCase = true`. In the clone the plain file at `alias.py` is renamed `ALIAS.py`. The clone is listed.
///
/// Expected behavior:
/// - `ALIAS.py` is listed under the name on disk, a link to `real.py`;
/// - `real.py` is a file.
#[test]
fn a_link_s_text_is_told_under_a_name_that_the_repository_folds_to_the_index_s() {
    let recorded = Prepared::new()
        .file("real.py", "real = 1\n")
        .link("alias.py", "real.py");
    let with_links = checkout(room(), "links-text-folded-with", &recorded);
    let without = without_links(&with_links, "links-text-folded");
    let top = without.path();
    states(top, "[core]\n\tignoreCase = true\n");
    std::fs::rename(top.join("alias.py"), top.join("ALIAS.py")).expect("the file is renamed");

    let by_the_adapter = held(top);

    assert_eq!(
        by_the_adapter,
        Ok(vec![link("ALIAS.py", "real.py"), file("real.py")])
    );
}
