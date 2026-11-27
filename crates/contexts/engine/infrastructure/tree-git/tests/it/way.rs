// SPDX-License-Identifier: MIT OR Apache-2.0
//! The way to a file of exclude rules: one that passes a link standing
//! outside the repository is outside, whatever that link leads to, so
//! that nothing outside an untouched repository changes what it lists;
//! the links that the judgment follows inside the repository are as many
//! as the system follows on one path, and one more is the system not
//! saying; and no path that the judgment asks is longer than the path
//! as it is written.

use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ports::TreeError;
use ports_suite::tree::Prepared;

use crate::git::listed_by_git;
use crate::home::{at_home, listed, paths, these};
use crate::place::{STATED, in_place_of_the_kept, refusal_at, state};
use crate::room::{holding, opened};

/// Puts at `link` a link to `target`, in place of whatever stands there.
fn leads(link: &Path, target: &Path) -> std::io::Result<()> {
    let _ = std::fs::remove_file(link);
    symlink(target, link)
}

/// A way to a file of rules that passes a link standing outside the repository is outside, whatever the link leads to: swapping it changes nothing that the repository lists.
///
/// Scenario: a repository holds `draft.bak`, `main.py`, `policy/hidden`, which names `*.bak`, and `spare/hidden`, which names `main.py`, none recorded. Outside it stand two links: `hop`, to one of the two files of rules, and `into`, to the folder of one of them. The members are three ways of naming a file of rules: `core.excludesFile` stating the whole path of `hop`; `core.excludesFile` stating `hidden` beneath `into`; and, with nothing stated, the repository's own `info/exclude` as a link to `hop`. Under each, one opened repository gives its working tree twice: with the two outside links leading to `policy`, and, once they are swapped, to `spare`. Under the first member git itself lists the working tree before the swap.
///
/// Expected behavior:
/// - under the first member, before the swap, git itself lists no `draft.bak`: the way is one that git follows;
/// - under each member, both listings are all four files, `draft.bak` and `main.py` among them: no file is read by such a way, and the swap changes nothing.
#[test]
fn a_way_that_passes_a_link_outside_the_repository_is_outside_whatever_the_link_leads_to() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n")
        .file("policy/hidden", "*.bak\n")
        .file("spare/hidden", "main.py\n");
    let folder = holding("way-outside-link", &files);
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("apart/kept", "")]).expect("the folder is made");
    let (hop, into) = (home.join("apart/hop"), home.join("apart/into"));
    let towards = |rules: &str| {
        leads(&hop, &top.join(rules).join("hidden")).expect("the link is made");
        leads(&into, &top.join(rules)).expect("the link is made");
    };
    let all = these(["draft.bak", "main.py", "policy/hidden", "spare/hidden"]);
    let whole = |path: &Path| path.to_str().expect("the room's path is text").to_owned();
    let named: [(&str, Option<String>); 3] = [
        ("the stated link", Some(whole(&hop))),
        ("beneath the stated link", Some(whole(&into.join("hidden")))),
        ("info/exclude", None),
    ];

    for (member, stated) in named {
        towards("policy");
        state(home, top, stated.as_deref().unwrap_or_default());
        if stated.is_none() {
            let _ = in_place_of_the_kept(top, &|kept| {
                symlink(&hop, kept).expect("the link is made");
            });
        }
        let repository = opened(&folder).expect("the folder is a repository");
        let read = || repository.working_tree().and_then(|tree| paths(&tree));

        let by_git = listed_by_git(home, top);
        let before = read();
        towards("spare");
        let after = read();

        if member == "the stated link" {
            assert_eq!(by_git, these(["main.py", "policy/hidden", "spare/hidden"]));
        }
        assert_eq!(before, Ok(all.clone()), "{member}");
        assert_eq!(after, Ok(all.clone()), "{member}");
    }
}

/// A file of rules at the end of as many links as the system follows on one path is read, and one link more is the system not saying.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded. In its own folder stands a chain of links, `chain/l1` to `chain/l2` and so on, as many as the system follows on one path, 32 on a Mac and 40 elsewhere, the last of them to `policy/hidden`. The working tree is asked by the path that the system resolves its top to, so that no link stands on the way to the top. The members are two paths, each stated in turn as `core.excludesFile`: `chain/l1`, at the head of the chain; and `chain/l0`, a link made before it, which leads to `l1`.
///
/// Expected behavior:
/// - from the head of the chain, the tree's paths are `main.py` and `policy/hidden`, with no `draft.bak`, and they are the ones that git itself lists;
/// - from one link before it, the working tree is refused as unreadable: the refusal opens with the stated exclude file, and says in the judgment's own words that the way passes more links than the system follows.
#[test]
fn a_file_of_rules_at_the_end_of_as_many_links_as_the_system_follows_is_read_and_one_more_refuses()
{
    let follows = if cfg!(target_os = "macos") { 32 } else { 40 };
    let folder = crate::place::drafted("way-links");
    let home = folder.home();
    let top = std::fs::canonicalize(folder.path()).expect("the top resolves");
    let chain = top.join(".git/chain");
    std::fs::create_dir(&chain).expect("the folder is made");
    for link in 1..follows {
        let next = format!("l{}", link + 1);
        symlink(next, chain.join(format!("l{link}"))).expect("the link is made");
    }
    symlink("../../policy/hidden", chain.join(format!("l{follows}"))).expect("the link is made");
    symlink("l1", chain.join("l0")).expect("the link is made");

    state(home, &top, ".git/chain/l1");
    let (at_the_bound, by_git) = (listed(&top), listed_by_git(home, &top));
    state(home, &top, ".git/chain/l0");
    let one_more = refusal_at(&top);

    assert_eq!(at_the_bound, Ok(these(["main.py", "policy/hidden"])));
    assert_eq!(at_the_bound, Ok(by_git));
    let why = format!(
        "the way to it passes more than {follows} links, and the system follows no more on one path"
    );
    assert_eq!(one_more, Some((STATED.to_owned(), why)));
}

/// A stated file many folders deep, on a path that the system reads, is read: the judgment asks no path longer than the path as written.
///
/// Scenario: a repository holds `draft.bak` and `main.py`, none recorded, and a file `hidden` that names `*.bak` at the end of a chain of folders, each named `d` and standing in the one before: as many as a fifth of what the system's limit of a path's length leaves after the top's own path, and sixteen more, so that the file's whole path stays under the limit, and would pass it with three bytes more for each folder. The repository's own configuration states that file as `core.excludesFile`, by its path from the top.
///
/// Expected behavior:
/// - the file's whole path is shorter than the system's limit, by 32 bytes or more;
/// - the tree's paths are that file and `main.py`, with no `draft.bak`: the file is read, and nothing is refused;
/// - they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_file_many_folders_deep_on_a_path_that_the_system_reads_is_read() {
    let limit = if cfg!(target_os = "macos") {
        1024
    } else {
        4096
    };
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n");
    let folder = holding("way-deep", &files);
    let (home, top) = (folder.home(), folder.path());
    let deep = (limit - top.as_os_str().len()) / 5 + 16;
    let stated = format!("{}hidden", "d/".repeat(deep));
    at_home(top, &[(stated.as_str(), "*.bak\n")]).expect("the file is written");
    state(home, top, &stated);
    let whole: PathBuf = top.join(&stated);

    let by_the_adapter: Result<Vec<Vec<u8>>, TreeError> = listed(top);

    assert!(whole.as_os_str().len() + 32 <= limit, "{}", whole.display());
    assert_eq!(by_the_adapter, Ok(these([stated.as_str(), "main.py"])));
    assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)));
}
