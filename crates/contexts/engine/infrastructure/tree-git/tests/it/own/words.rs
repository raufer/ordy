// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a refusal says: of a working tree that a file states elsewhere,
//! the file by its place and never the path stated; and of a repository
//! that the system does not let the library open, the system's own words.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;

use ordy_tree_git::Repository;
use ports::TreeError;
use ports_suite::tree::Prepared;

use crate::git::{commit, git, states};
use crate::room::{Locked, holding};

/// How the refusal of a working tree that a file states ends.
const ELSEWHERE: &str = "states a working tree elsewhere, and a repository is read at the top of its working tree alone";

/// A working tree that a file states elsewhere is refused by the place of that file, and the path that it states is never said.
///
/// Scenario: the members are two folders, each asked as a repository. The first is a repository that states that a working tree has a configuration of its own, and whose `config.worktree` states as its working tree a folder that stands outside it. The second is a folder made beneath the own folder of a working tree that git linked to another repository, a folder whose `gitdir` names the linked tree.
///
/// Expected behavior:
/// - the first is refused as unreadable, by the repository at the folder asked, whose own `config.worktree` states a working tree elsewhere;
/// - the second is refused so, by the repository at or above the folder asked, the `gitdir` of whose own folder states a working tree elsewhere;
/// - neither refusal holds the path of the folder that was stated.
#[test]
fn a_working_tree_that_a_file_states_elsewhere_is_refused_by_the_place_of_that_file() {
    let files = Prepared::new().file("main.py", "main = 1\n");
    let own_file = holding("own-words-worktree", &files);
    let stated = own_file.home().join("stated-apart");
    std::fs::create_dir(&stated).expect("the folder is made");
    states(own_file.path(), "[extensions]\n\tworktreeConfig = true\n");
    let of_the_tree = format!("[core]\n\tworktree = {}\n", stated.display());
    std::fs::write(own_file.path().join(".git/config.worktree"), of_the_tree)
        .expect("the file is written");
    let main = holding("own-words-linked", &files);
    let _ = commit(main.home(), main.path(), "what the linked tree checks out");
    let tree = main.home().join("linked-apart");
    let adding = ["worktree", "add", "--quiet", "--detach"].map(OsStr::new);
    let _ = git(
        main.home(),
        main.path(),
        &[&adding[..], &[tree.as_os_str()]].concat(),
    );
    let beneath = main.path().join(".git/worktrees/linked-apart/made");
    std::fs::create_dir(&beneath).expect("the folder is made");

    let answers = [own_file.path(), &beneath].map(|folder| Repository::open(folder).map(|_| ()));

    let refusals = [
        TreeError::Unreadable {
            what: format!("The repository `{}`", own_file.path().display()),
            why: format!("its own `config.worktree` {ELSEWHERE}"),
        },
        TreeError::Unreadable {
            what: format!("The repository at or above `{}`", beneath.display()),
            why: format!("the `gitdir` of its own folder {ELSEWHERE}"),
        },
    ];
    assert_eq!(answers, refusals.clone().map(Err));
    let said = refusals.map(|refusal| refusal.to_string()).concat();
    assert!(!said.contains("stated-apart") && !said.contains("linked-apart/.git"));
}

/// A folder asked through a link that leads beneath a repository's top is refused with that top, which the folders give.
///
/// Scenario: a repository holds `pkg/mod.py`, and a link that stands outside the repository leads to its folder `pkg`. The link is asked as a repository.
///
/// Expected behavior:
/// - the link is refused as a folder inside a repository, whose top is the repository's, as the system resolves it.
#[test]
fn a_folder_asked_through_a_link_that_leads_beneath_a_top_is_refused_with_that_top() {
    let folder = holding(
        "own-words-through",
        &Prepared::new().file("pkg/mod.py", "mod = 1\n"),
    );
    let through = folder.home().join("to-the-package");
    symlink(folder.path().join("pkg"), &through).expect("the link is made");

    let asked = Repository::open(&through).map(|_| ());

    let top = std::fs::canonicalize(folder.path()).expect("the folder resolves");
    assert_eq!(
        asked,
        Err(TreeError::InsideRepository {
            folder: through.display().to_string(),
            top: top.display().to_string(),
            resolved: true,
        })
    );
}

/// A repository that the system does not let the library open is refused in the system's own words.
///
/// Scenario: a repository holds `main.py`, and a file `commondir` in its own folder, which the library reads as it opens a repository, may be read by nobody while the repository is asked. The system itself is asked for the file's bytes.
///
/// Expected behavior:
/// - the system refuses the test the bytes;
/// - the repository is refused as unreadable, by the folder that was given, with the words in which the system refused.
#[test]
fn a_repository_that_the_system_does_not_let_the_library_open_is_refused_in_the_system_s_words() {
    let folder = holding(
        "own-words-closed",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let names = folder.path().join(".git/commondir");
    std::fs::write(&names, ".\n").expect("the file is written");

    let (not_read, opened) = {
        let _closed = Locked::at(&names, 0o000).expect("the file's mode is set");
        (
            std::fs::read(&names).map(|_| ()),
            Repository::open(folder.path()).map(|_| ()),
        )
    };

    let no_permission = not_read.expect_err("the test's user cannot read the file");
    assert_eq!(
        opened,
        Err(TreeError::Unreadable {
            what: format!("The repository `{}`", folder.path().display()),
            why: no_permission.to_string(),
        })
    );
}
