// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which top a refusal gives: a folder above the one asked that holds
//! the `.git` of the repository found, as the system resolves the folder
//! asked, and never a path that a file states; a folder whose working
//! tree only a `gitdir` states, which is refused by the place of that
//! file, whatever it states; and a `.git` folder that holds what the
//! own folder of a linked working tree holds, which makes the folder
//! above it no top.

use std::ffi::OsStr;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use ports::TreeError;
use ports_suite::tree::{Folder, Prepared};

use crate::git::{git, repository, stopped_as};
use crate::home::at_home;
use crate::own::made::{ELSEWHERE, linked, tracking};
use crate::room::{apart, asked};

/// Why a repository is refused whose own folder is a `.git` that holds
/// what the own folder of a linked working tree holds.
const AS_A_GIT: &str = "its own folder is a `.git` that holds a `commondir` and a `gitdir`, as the own folder of a linked working tree does, and no such folder is read where a working tree's `.git` stands";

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

/// Returns a repository named `name` and, in its home, a folder `yard`
/// that holds `main.py`, a folder `depot` and a `.git` folder with a
/// `HEAD` on a branch, a `commondir` that states that repository's own
/// folder, a folder `kept`, and a `gitdir` that states the `.git` of
/// `yard`, that very folder.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn with_a_yard(name: &str) -> (Folder, PathBuf) {
    let beside = tracking(name);
    let yard = beside.home().join("yard");
    let common = format!("{}\n", beside.path().join(".git").display());
    let itself = format!("{}/.git\n", yard.display());
    let files = [
        ("main.py", "main = 1\n"),
        ("depot/part.py", "part = 1\n"),
        (".git/HEAD", "ref: refs/heads/main\n"),
        (".git/commondir", common.as_str()),
        (".git/gitdir", itself.as_str()),
        (".git/kept/note", "kept\n"),
    ];
    at_home(&yard, &files).expect("the files are written");
    (beside, yard)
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

/// The own folder of a linked working tree is refused by its `gitdir`, itself too where that file names it, and git gives no working tree there.
///
/// Scenario: a repository has a working tree that git linked to it, and that tree's own folder, which the repository keeps under its own, is asked as a repository twice: as git wrote its `gitdir`, which names the linked tree, and then with a `gitdir` that states the `.git` of that very folder. Git is asked there, the second time, for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - both times the folder is refused as unreadable, by the repository at the folder asked, the `gitdir` of whose own folder states a working tree elsewhere than the folders give one, which is nowhere;
/// - git gives no top there.
#[test]
fn a_folder_whose_working_tree_a_gitdir_states_is_refused_whatever_the_file_states() {
    let main = tracking("own-tops-itself");
    let (_tree, own) = linked(&main);

    let as_git_wrote_it = asked(&own);
    std::fs::write(own.join("gitdir"), format!("{}/.git\n", own.display()))
        .expect("the file is written");
    let naming_itself = asked(&own);
    let by_git = git_gives_no_top(main.home(), &own);

    let by_its_gitdir = stated_by(
        format!("The repository `{}`", own.display()),
        "the `gitdir` of its own folder",
    );
    assert_eq!(
        [as_git_wrote_it, naming_itself],
        [by_its_gitdir.clone(), by_its_gitdir]
    );
    assert!(by_git.is_some());
}

/// A `.git` folder that holds what the own folder of a linked working tree holds refuses the folder above it, each folder beneath that one and itself in one way, whatever its `gitdir` states, and none is given a top.
///
/// Scenario: a folder `yard` holds `main.py`, a folder `depot` and a `.git` folder with a `HEAD` on a branch, a `commondir` that states the own folder of a repository beside it, a `gitdir` and a folder `kept`. Four folders are asked as a repository, `yard`, `yard/depot`, `yard/.git` and `yard/.git/kept`, twice over: first the `gitdir` states the `.git` of `yard`, that very folder, and then it is written again to state the `.git` of a folder of the home in which nothing stands. Git is asked in each of the four, the first time, for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `yard` and `yard/.git` are each refused as unreadable, by the repository at the folder asked, whose own folder is a `.git` that holds a `commondir` and a `gitdir`;
/// - `yard/depot` and `yard/.git/kept` are each refused so, by the repository at or above the folder asked;
/// - the four refusals are the same whatever the `gitdir` states;
/// - git, which reads no `gitdir` beside a `commondir` in a `.git` folder, gives `yard` as the top in `yard` and in `yard/depot`, and no top in the other two.
#[test]
fn a_git_folder_that_holds_what_a_linked_tree_s_own_folder_holds_makes_the_folder_above_no_top() {
    let (beside, yard) = with_a_yard("own-tops-yard");
    let home = beside.home();
    let four = [
        yard.clone(),
        yard.join("depot"),
        yard.join(".git"),
        yard.join(".git/kept"),
    ];
    let states = |top: &Path| {
        std::fs::write(
            yard.join(".git/gitdir"),
            format!("{}/.git\n", top.display()),
        )
        .expect("the file is written");
    };

    let naming_itself = four.each_ref().map(|folder| asked(folder));
    let tops_by_git = four.each_ref().map(|folder| {
        let asking = ["rev-parse", "--show-toplevel"];
        let stops = git_gives_no_top(home, folder).is_some();
        (!stops).then(|| String::from_utf8_lossy(&git(home, folder, &asking)).into_owned())
    });
    states(&home.join("far"));
    let naming_another = four.each_ref().map(|folder| asked(folder));

    let refused = |what: &str, folder: &Path| -> Result<(), TreeError> {
        Err(TreeError::Unreadable {
            what: format!("{what} `{}`", folder.display()),
            why: AS_A_GIT.to_owned(),
        })
    };
    let [at_yard, at_depot, at_its_git, at_kept] = four.each_ref();
    let refusals = [
        refused("The repository", at_yard),
        refused("The repository at or above", at_depot),
        refused("The repository", at_its_git),
        refused("The repository at or above", at_kept),
    ];
    assert_eq!(naming_itself, refusals);
    assert_eq!(naming_another, refusals);
    let top = std::fs::canonicalize(&yard).expect("the folder resolves");
    let given = Some(format!("{}\n", top.display()));
    assert_eq!(tops_by_git, [given.clone(), given, None, None]);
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

/// A `.git` folder that holds what the own folder of a linked working tree holds is one folder with one answer, however it is asked: with a `.` after it, by a path that climbs to it, through a link that stands elsewhere, and by another case of its name where the disk folds case.
///
/// Scenario: a folder `yard` as above, whose `gitdir` states the `.git` of `yard` itself. That `.git` is asked as a repository by five spellings: `yard/.git/.`; `yard/depot/../.git`; `yard/.git/kept/..`; a link `to-its-git` that stands in the home, outside `yard`, and leads to it; and `yard/.GIT`, under which the disk gives the folder only where it folds case. The folder `kept` inside it is asked through the link too. Git is asked through the link for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each of the first four spellings is refused as unreadable, by the repository at the folder as it was asked, whose own folder is a `.git` that holds a `commondir` and a `gitdir`;
/// - `yard/.GIT` is refused so where the disk folds case, and as no such folder where it does not;
/// - `kept`, asked through the link, is refused so, by the repository at or above it;
/// - git gives no top through the link.
#[test]
fn a_git_that_holds_what_a_linked_tree_s_own_folder_holds_is_told_however_it_is_spelled() {
    let (beside, yard) = with_a_yard("own-tops-spelled");
    let home = beside.home();
    let through = home.join("to-its-git");
    symlink(yard.join(".git"), &through).expect("the link is made");
    let spelled = [
        yard.join(".git/."),
        yard.join("depot/../.git"),
        yard.join(".git/kept/.."),
        through.clone(),
    ];
    let in_another_case = yard.join(".GIT");
    let folds = in_another_case.exists();

    let answered = spelled.each_ref().map(|folder| asked(folder));
    let answered_in_another_case = asked(&in_another_case);
    let inside = asked(&through.join("kept"));
    let by_git = git_gives_no_top(home, &through);

    let refused = |what: &str, folder: &Path| -> Result<(), TreeError> {
        Err(TreeError::Unreadable {
            what: format!("{what} `{}`", folder.display()),
            why: AS_A_GIT.to_owned(),
        })
    };
    assert_eq!(
        answered,
        spelled
            .each_ref()
            .map(|folder| refused("The repository", folder))
    );
    let where_no_case_folds = Err(TreeError::NoSuchFolder {
        folder: in_another_case.display().to_string(),
    });
    assert_eq!(
        answered_in_another_case,
        if folds {
            refused("The repository", &in_another_case)
        } else {
            where_no_case_folds
        }
    );
    assert_eq!(
        inside,
        refused("The repository at or above", &through.join("kept"))
    );
    assert!(by_git.is_some());
}

/// A folder of a linked working tree, or of a repository whose own folder stands apart, that is asked through a link which stands elsewhere is refused with the top above the folder as the system resolves it.
///
/// Scenario: the members are two repositories whose top holds a `.git` file. The first is a working tree that git linked to a repository. The second is a repository whose own folder stands apart from its working tree, as a submodule's does. In each a folder `pkg` is made, and a link that stands in the member's home, outside every repository, leads to that `pkg`. Each link is asked as a repository, and git is asked through it for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - each link is refused as a folder inside a repository, whose top is the member's top, as the system resolves it;
/// - git gives that top for each.
#[test]
fn a_folder_asked_through_a_link_that_stands_elsewhere_is_told_by_the_folder_as_resolved() {
    let main = tracking("own-tops-through-linked");
    let (tree, _own) = linked(&main);
    let standing_apart = apart(
        "own-tops-through-apart",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let members = [
        (main.home(), tree.as_path(), "to-the-linked"),
        (
            standing_apart.home(),
            standing_apart.path(),
            "to-the-one-apart",
        ),
    ];

    let answers = members.map(|(home, top, name)| {
        std::fs::create_dir(top.join("pkg")).expect("the folder is made");
        let through = home.join(name);
        symlink(top.join("pkg"), &through).expect("the link is made");
        let by_git = git(home, &through, &["rev-parse", "--show-toplevel"]);
        (
            asked(&through),
            String::from_utf8_lossy(&by_git).into_owned(),
        )
    });

    let expected = members.map(|(home, top, name)| {
        let top = std::fs::canonicalize(top).expect("the folder resolves");
        let inside = Err(TreeError::InsideRepository {
            folder: home.join(name).display().to_string(),
            top: top.display().to_string(),
            resolved: true,
        });
        (inside, format!("{}\n", top.display()))
    });
    assert_eq!(answers, expected);
}

/// A folder named `.git` is looked at by itself alone as the search goes up: a repository in a `.git` inside it gives no top, where git gives the folder named `.git`.
///
/// Scenario: a repository has a working tree that git linked to it. In that tree a folder `stack/.git` is made, which holds nothing that git takes for a repository's own, and git makes a repository in it, so that `stack/.git/.git` is a repository's own folder. A folder `made` beside that one, in `stack/.git`, is asked as a repository; the linked tree's top is then asked; and git is asked in `made` for the top of its working tree, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - `made` is refused as a folder inside a repository, whose top is the linked tree's, as the system resolves it: the folder above the first `.git` that the search finds;
/// - that top, asked, is a repository's;
/// - git, which looks for a `.git` in a folder named `.git` too, gives `stack/.git` as the top.
#[test]
fn a_folder_named_as_a_repository_s_own_is_looked_at_by_itself_alone() {
    let main = tracking("own-tops-alone");
    let (tree, _own) = linked(&main);
    let named_git = tree.join("stack/.git");
    let made = named_git.join("made");
    std::fs::create_dir_all(&made).expect("the folders are made");
    repository(main.home(), &named_git);

    let answered = asked(&made);
    let at_the_top = asked(&tree);
    let by_git = git(main.home(), &made, &["rev-parse", "--show-toplevel"]);

    let resolved = |folder: &Path| {
        let resolved = std::fs::canonicalize(folder).expect("the folder resolves");
        resolved.display().to_string()
    };
    assert_eq!(
        answered,
        Err(TreeError::InsideRepository {
            folder: made.display().to_string(),
            top: resolved(&tree),
            resolved: true,
        })
    );
    assert_eq!(at_the_top, Ok(()));
    assert_eq!(
        String::from_utf8_lossy(&by_git),
        format!("{}\n", resolved(&named_git))
    );
}
