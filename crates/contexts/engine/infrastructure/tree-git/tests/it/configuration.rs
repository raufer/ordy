// SPDX-License-Identifier: MIT OR Apache-2.0
//! The repository's own configuration, judged by where it stands: a
//! `config`, or a `config.worktree`, that a link leads out of the
//! repository refuses the repository, by the file's name and with nothing
//! of where the file stands or of what it holds; one that a link leads
//! to inside the repository, under the working tree's top or under the
//! repository's own folder, is read as git reads it.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::Path;

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{commit, git, listed_by_git, states};
use crate::home::{at_home, listed, these};
use crate::room::{holding, room};

/// Returns a repository named `name`, with a home beside it, that holds
/// `main.py`, not recorded.
fn of_one_file(name: &str) -> Folder {
    holding(name, &Prepared::new().file("main.py", "main = 1\n"))
}

/// Returns the refusal of the repository at `top` whose file `name`
/// stands outside it.
fn outside(top: &Path, name: &str) -> Result<(), TreeError> {
    Err(TreeError::Unreadable {
        what: format!("The repository `{}`", top.display()),
        why: format!("its `{name}` stands outside the repository, and no file outside it is read"),
    })
}

/// Returns a linked working tree named `name` of the repository `of`, in
/// which what stands in it is recorded first, for the tree to check out.
fn linked(of: &Folder, name: &str) -> Folder {
    let tree = Folder::fresh(room(), name);
    let _ = commit(of.home(), of.path(), "what the linked tree checks out");
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let words = [&adding[..], &[tree.path().as_os_str()]].concat();
    let _ = git(of.home(), of.path(), &words);
    tree
}

/// Puts, in place of the file `file` of the folder `own`, a link to a
/// file of that name in the folder `apart` of `home`, outside the
/// repository: a file that holds `text`, or, where none is given, the
/// file itself, moved there.
fn leads_out(own: &Path, home: &Path, file: &str, text: Option<&str>) -> std::io::Result<()> {
    let apart = home.join("apart");
    std::fs::create_dir_all(&apart)?;
    match text {
        Some(text) => {
            let _ = std::fs::remove_file(own.join(file));
            std::fs::write(apart.join(file), text)?;
        }
        None => std::fs::rename(own.join(file), apart.join(file))?,
    }
    symlink(apart.join(file), own.join(file))
}

/// A repository whose own configuration a link leads out of it is refused by the file's name, and nothing of the file is told.
///
/// Scenario: the members are three repositories, each of which holds `main.py`, with one file of its own folder replaced by a link to a file outside the repository, and two linked working trees. The first's `config` leads to its own former configuration, moved outside. The second's `config` leads to a letter, which is no configuration. The third keeps its `config`, which states that a working tree has a configuration of its own, and its `config.worktree` leads to a file outside that states an exclude file. The first linked working tree is the first repository's, made before its `config` was moved, and shares that `config`. The second is one of a fourth repository, which states the same of its working trees and keeps its `config`: the `config.worktree` of the linked tree's own folder leads outside. Each of the five tops is opened; and git itself, as a user whose own files ignore nothing, lists the first.
///
/// Expected behavior:
/// - each of the four links is made;
/// - git itself lists the first's `main.py`: the link is one that git reads through;
/// - the first and the second are each refused as unreadable, by the folder that was given, because its `config` stands outside the repository, in exactly those words;
/// - the third is refused so, because its `config.worktree` stands outside the repository;
/// - the first linked working tree is refused for its `config`, which is the one that it shares, and the second for its `config.worktree`, which is its own.
#[test]
fn a_repository_whose_own_configuration_stands_outside_it_is_refused_by_the_file_s_name() {
    let moved = of_one_file("configuration-moved");
    let letter = of_one_file("configuration-letter");
    let second = of_one_file("configuration-second");
    let fourth = of_one_file("configuration-fourth");
    let of_its_own = "[extensions]\n\tworktreeConfig = true\n";
    states(second.path(), of_its_own);
    states(fourth.path(), of_its_own);
    let sharing = linked(&moved, "configuration-moved-linked");
    let owning = linked(&fourth, "configuration-fourth-linked");
    let stating = "[core]\n\texcludesFile = main.py\n";
    let own = |folder: &Folder| folder.path().join(".git");
    let no_configuration = Some("Dear friend,\nthis is no configuration.\n");
    let of_the_linked = own(&fourth).join("worktrees/configuration-fourth-linked");
    let led_out = [
        leads_out(&own(&moved), moved.home(), "config", None),
        leads_out(&own(&letter), letter.home(), "config", no_configuration),
        leads_out(
            &own(&second),
            second.home(),
            "config.worktree",
            Some(stating),
        ),
        leads_out(
            &of_the_linked,
            fourth.home(),
            "config.worktree",
            Some(stating),
        ),
    ];
    assert!(led_out.iter().all(Result::is_ok), "{led_out:?}");

    let by_git = listed_by_git(moved.home(), moved.path());
    let refused = [&moved, &letter, &second, &sharing, &owning]
        .map(|folder| Repository::open(folder.path()).map(|_| ()));

    assert_eq!(by_git, these(["main.py"]));
    assert_eq!(
        refused,
        [
            outside(moved.path(), "config"),
            outside(letter.path(), "config"),
            outside(second.path(), "config.worktree"),
            outside(sharing.path(), "config"),
            outside(owning.path(), "config.worktree"),
        ]
    );
}

/// A repository whose own configuration a link leads to inside it is read as git reads it.
///
/// Scenario: the members are two repositories, each of which holds `draft.bak` and `main.py`, none recorded, and states an exclude file that names `*.bak`, and each of whose `config` is then moved and replaced by a link to where it went. The first's goes to `policy/settings` of its working tree, beside the stated file, `policy/hidden`. The second's own folder stands apart from its working tree, and its `config` goes to `settings` of that folder, beside the stated file, `hidden`.
///
/// Expected behavior:
/// - the first's paths are `main.py`, `policy/hidden` and `policy/settings`, with no `draft.bak`: the configuration is read through the link, under the working tree's top;
/// - the second's one path is `main.py`: the configuration is read through the link, under the repository's own folder;
/// - each listing is the one that git itself gives as a user whose own files ignore nothing.
#[test]
fn a_repository_whose_own_configuration_a_link_leads_to_inside_it_is_read() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n");
    let within = holding(
        "configuration-within",
        &files.clone().file("policy/hidden", "*.bak\n"),
    );
    let stating = |home: &Path, top: &Path, stated: &OsStr| {
        let words = ["config", "--local", "core.excludesFile"].map(OsStr::new);
        let _ = git(home, top, &[&words[..], &[stated]].concat());
    };
    stating(within.home(), within.path(), OsStr::new("policy/hidden"));
    let own = within.path().join(".git");
    std::fs::rename(own.join("config"), within.path().join("policy/settings"))
        .expect("the file is moved");
    symlink("../policy/settings", own.join("config")).expect("the link is made");
    let apart = Folder::fresh(room(), "configuration-apart");
    let own = apart.home().join("own");
    let made = ["init", "--quiet", "--separate-git-dir"].map(OsStr::new);
    let _ = git(
        apart.home(),
        apart.path(),
        &[&made[..], &[own.as_os_str()]].concat(),
    );
    crate::git::add(apart.home(), &files, apart.path());
    at_home(&own, &[("hidden", "*.bak\n")]).expect("the file is written");
    stating(apart.home(), apart.path(), own.join("hidden").as_os_str());
    std::fs::rename(own.join("config"), own.join("settings")).expect("the file is moved");
    symlink("settings", own.join("config")).expect("the link is made");

    let (under_the_top, under_its_own) = (listed(within.path()), listed(apart.path()));

    assert_eq!(
        under_the_top,
        Ok(these(["main.py", "policy/hidden", "policy/settings"]))
    );
    assert_eq!(under_its_own, Ok(these(["main.py"])));
    assert_eq!(
        under_the_top,
        Ok(listed_by_git(within.home(), within.path()))
    );
    assert_eq!(under_its_own, Ok(listed_by_git(apart.home(), apart.path())));
}
