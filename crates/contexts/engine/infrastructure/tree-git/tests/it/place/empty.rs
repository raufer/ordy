// SPDX-License-Identifier: MIT OR Apache-2.0
//! A link whose target is empty, on each way that is judged. A Mac lets
//! one be made, and answers a path through one as nothing there; Linux
//! refuses to make one, so that this file is compiled on a Mac alone.

use std::os::unix::fs::symlink;

use crate::git::{listed_by_git, states};
use crate::home::{listed, these};
use crate::own::made::tracking;
use crate::place::made::{drafted, state};

/// A link whose target is empty is nothing there, on the way to each file that is judged by place.
///
/// Scenario: the members are six repositories, each with one such link. Four hold `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`: the first states `policy/void/hidden` as its exclude file, where `policy/void` is the link; in the second the link stands in place of its own `info/exclude`, which named `*.bak`; in the third in place of the folder `info`; in the fourth in place of a `config.worktree` that its `config` says is read. The fifth's `config` is the link. The sixth, whose index alone keeps a `kept.log` listed, has the link in place of its index. Each working tree is listed, and git lists each of the first four, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each of the six links is made;
/// - each of the first five lists `draft.bak`, `main.py` and `policy/hidden`, as no rule is read and no configuration refuses, and the first lists its link, `policy/void`, with them;
/// - git lists each of the first four so too;
/// - the sixth lists `.gitignore`, `a.py` and `new.py`, as an index that is not there tracks nothing.
#[test]
fn a_link_whose_target_is_empty_is_nothing_there_on_each_way() {
    let [stated, kept, above, of_a_tree, whole] = ["stated", "kept", "above", "tree", "config"]
        .map(|name| drafted(&format!("place-empty-{name}")));
    let index = tracking("place-empty-index");
    let own = |of: &ports_suite::tree::Folder| of.path().join(".git");
    state(stated.home(), stated.path(), "policy/void/hidden");
    std::fs::write(own(&kept).join("info/exclude"), "*.bak\n").expect("the rules are written");
    states(of_a_tree.path(), "[extensions]\n\tworktreeConfig = true\n");
    for gone in [
        own(&kept).join("info/exclude"),
        own(&whole).join("config"),
        own(&index).join("index"),
    ] {
        std::fs::remove_file(gone).expect("the file is removed");
    }
    std::fs::remove_dir_all(own(&above).join("info")).expect("the folder is removed");
    let links = [
        stated.path().join("policy/void"),
        own(&kept).join("info/exclude"),
        own(&above).join("info"),
        own(&of_a_tree).join("config.worktree"),
        own(&whole).join("config"),
        own(&index).join("index"),
    ];

    let made = links.map(|link| symlink("", link).is_ok());
    let unruled = [&stated, &kept, &above, &of_a_tree, &whole].map(|of| listed(of.path()));
    let by_git = [&stated, &kept, &above, &of_a_tree].map(|of| listed_by_git(of.home(), of.path()));
    let untracked = listed(index.path());

    assert_eq!(made, [true; 6]);
    let all = these(["draft.bak", "main.py", "policy/hidden"]);
    let with_the_link = these(["draft.bak", "main.py", "policy/hidden", "policy/void"]);
    let [of_the_stated, others @ ..] = unruled;
    assert_eq!(of_the_stated, Ok(with_the_link.clone()));
    assert_eq!(others, [(); 4].map(|()| Ok(all.clone())));
    let [git_of_the_stated, git_of_the_others @ ..] = by_git;
    assert_eq!(git_of_the_stated, with_the_link);
    assert_eq!(git_of_the_others, [(); 3].map(|()| all.clone()));
    assert_eq!(untracked, Ok(these([".gitignore", "a.py", "new.py"])));
}
