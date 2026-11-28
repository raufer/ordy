// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which top a refusal gives: a folder above the one asked that holds
//! the `.git` of the repository found, and never a path that a file
//! states; and a folder whose working tree only a `gitdir` states, which
//! is refused by the place of that file, whatever it states.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::Path;

use ordy_tree_git::Repository;
use ports::TreeError;

use crate::git::{git, listed_by_git, stopped_as};
use crate::home::at_home;
use crate::own::made::{linked, tracking};

/// How the refusal of a working tree that a file states ends.
const ELSEWHERE: &str = "states a working tree elsewhere, and a repository is read at the top of its working tree alone";

/// Returns how the folder `folder` is answered where it is asked as a
/// repository: nothing of the repository, or the refusal.
fn asked(folder: &Path) -> Result<(), TreeError> {
    Repository::open(folder).map(|_| ())
}

/// Returns the refusal of `what`, whose working tree the file `file`
/// states.
fn stated_by(what: String, file: &str) -> Result<(), TreeError> {
    Err(TreeError::Unreadable {
        what,
        why: format!("{file} {ELSEWHERE}"),
    })
}

/// Returns what git says as it stops, where it is asked in `folder` for
/// the top of the working tree there, as the user whose home is `home`;
/// and nothing where it gives one.
fn git_gives_no_top(home: &Path, folder: &Path) -> Option<String> {
    let asking = ["rev-parse", "--show-toplevel"];
    stopped_as(&[("HOME", home.as_os_str())], folder, &asking)
}

/// A folder in the own folder of a linked working tree is refused by the `gitdir` there, with one refusal whatever that file states and whatever a link outside the repository leads to.
///
/// Scenario: a repository has a working tree that git linked to it, and a folder `made` is made in that tree's own folder, under the repository's. `made` is asked as a repository three times. First the `gitdir` beside it states the `.git` of the repository's top, a folder above the one asked. Then it states the `.git` of a link that stands outside the repository and leads to that top. Then the same link is made to lead to an empty folder. Git is asked in `made` for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each time `made` is refused as unreadable, by the repository at or above it, the `gitdir` of whose own folder states a working tree elsewhere;
/// - no refusal gives a top, and none holds the path of the repository's top or of the link;
/// - git gives no top there either.
#[test]
fn a_folder_in_a_linked_tree_s_own_folder_is_refused_by_its_gitdir_whatever_that_states() {
    let main = tracking("own-tops-made");
    let (_tree, own) = linked(&main);
    let made = own.join("made");
    std::fs::create_dir(&made).expect("the folder is made");
    let through = main.home().join("through");
    let empty = main.home().join("empty");
    std::fs::create_dir(&empty).expect("the folder is made");
    let states = |top: &Path| {
        std::fs::write(own.join("gitdir"), format!("{}/.git\n", top.display()))
            .expect("the file is written");
    };

    states(main.path());
    let by_the_top = asked(&made);
    let by_git = git_gives_no_top(main.home(), &made);
    symlink(main.path(), &through).expect("the link is made");
    states(&through);
    let through_a_link = asked(&made);
    std::fs::remove_file(&through).expect("the link is removed");
    symlink(&empty, &through).expect("the link is made");
    let through_it_elsewhere = asked(&made);

    let refused = stated_by(
        format!("The repository at or above `{}`", made.display()),
        "the `gitdir` of its own folder",
    );
    assert_eq!(
        [by_the_top, through_a_link, through_it_elsewhere],
        [refused.clone(), refused.clone(), refused.clone()]
    );
    let said = refused.err().map(|refusal| refusal.to_string());
    let says = |text: &str| said.as_ref().is_some_and(|said| said.contains(text));
    assert!(!says(&format!("{}`", main.path().display())) && !says("through"));
    assert!(by_git.is_some());
}

/// A folder whose working tree a `gitdir` states is refused by that file, itself too where the file names it, and git gives no working tree there.
///
/// Scenario: the members are two folders, each asked as a repository. The first is the own folder of a working tree that git linked to a repository, whose `gitdir` is made to state the `.git` of that very folder. The second is a folder `half` that holds `inside.py` and a `.git` folder with a `HEAD` on a branch, a `commondir` that states another repository's own folder, and a `gitdir` that states the `.git` of `half` itself. Git is asked in the first for the top of its working tree, and lists the second, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each is refused as unreadable, by the repository at the folder asked, the `gitdir` of whose own folder states a working tree elsewhere;
/// - git gives no top in the first;
/// - git, which reads no `gitdir` beside a `commondir` in a `.git` folder, lists `inside.py` in the second.
#[test]
fn a_folder_whose_working_tree_a_gitdir_states_is_refused_whatever_the_file_states() {
    let main = tracking("own-tops-itself");
    let (_tree, own) = linked(&main);
    std::fs::write(own.join("gitdir"), format!("{}/.git\n", own.display()))
        .expect("the file is written");
    let shared = tracking("own-tops-half");
    let half = shared.home().join("half");
    let common = format!("{}\n", shared.path().join(".git").display());
    let names_itself = format!("{}/.git\n", half.display());
    let files = [
        ("inside.py", "inside = 1\n"),
        (".git/HEAD", "ref: refs/heads/main\n"),
        (".git/commondir", common.as_str()),
        (".git/gitdir", names_itself.as_str()),
    ];
    at_home(&half, &files).expect("the files are written");

    let answered = [asked(&own), asked(&half)];
    let by_git = git_gives_no_top(main.home(), &own);
    let listed_by_git = listed_by_git(shared.home(), &half);

    let by_its_gitdir = |folder: &Path| {
        stated_by(
            format!("The repository `{}`", folder.display()),
            "the `gitdir` of its own folder",
        )
    };
    assert_eq!(answered, [by_its_gitdir(&own), by_its_gitdir(&half)]);
    assert!(by_git.is_some());
    assert!(listed_by_git.contains(&b"inside.py".to_vec()));
}

/// A folder beneath the top of a linked working tree is refused with that top, the folder that holds the `.git` file.
///
/// Scenario: a repository has a working tree that git linked to it, outside its own working tree, and a folder `pkg` is made in the linked tree. `pkg` is asked as a repository, and git is asked there for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `pkg` is refused as a folder inside a repository, whose top is the linked tree's, as the system resolves it;
/// - git gives that top.
#[test]
fn a_folder_beneath_a_linked_working_tree_s_top_is_refused_with_that_top() {
    let main = tracking("own-tops-linked");
    let (tree, _own) = linked(&main);
    let pkg = tree.join("pkg");
    std::fs::create_dir(&pkg).expect("the folder is made");

    let answered = asked(&pkg);
    let by_git = git(main.home(), &pkg, &["rev-parse", "--show-toplevel"]);

    let top = std::fs::canonicalize(&tree).expect("the folder resolves");
    assert_eq!(
        answered,
        Err(TreeError::InsideRepository {
            folder: pkg.display().to_string(),
            top: top.display().to_string(),
            resolved: true,
        })
    );
    assert_eq!(
        String::from_utf8_lossy(&by_git).trim(),
        top.display().to_string()
    );
}

/// A repository's own folder, asked, is given the folder above it as its top only where that folder is the repository's working tree: a working tree that the configuration states elsewhere refuses by the file, and gives no top.
///
/// Scenario: the members are two repositories, each asked by its own folder, the `.git` of its top. The first's own configuration states as its working tree a folder that stands outside it. The second's states its own top, by the whole path of a link that stands outside the repository and leads to that top.
///
/// Expected behavior:
/// - the first is refused as unreadable, by the repository at the folder asked, whose own `config` states a working tree elsewhere, and is given no top;
/// - the second is refused as a folder inside a repository, whose top is the folder above the one asked, as the system resolves it.
#[test]
fn a_repository_s_own_folder_is_given_its_top_only_where_that_is_its_working_tree() {
    let [apart, linked_to] =
        ["apart", "linked-to"].map(|name| tracking(&format!("own-tops-{name}")));
    let elsewhere = apart.home().join("elsewhere");
    std::fs::create_dir(&elsewhere).expect("the folder is made");
    let through = linked_to.home().join("to-the-top");
    symlink(linked_to.path(), &through).expect("the link is made");
    let stating = ["config", "--local", "core.worktree"].map(OsStr::new);
    for (member, stated) in [(&apart, &elsewhere), (&linked_to, &through)] {
        let words = [&stating[..], &[stated.as_os_str()]].concat();
        let _ = git(member.home(), member.path(), &words);
    }
    let own = |of: &Path| of.join(".git");

    let answered = [asked(&own(apart.path())), asked(&own(linked_to.path()))];

    let top = std::fs::canonicalize(linked_to.path()).expect("the folder resolves");
    assert_eq!(
        answered,
        [
            stated_by(
                format!("The repository `{}`", own(apart.path()).display()),
                "its own `config`",
            ),
            Err(TreeError::InsideRepository {
                folder: own(linked_to.path()).display().to_string(),
                top: top.display().to_string(),
                resolved: true,
            }),
        ]
    );
}
