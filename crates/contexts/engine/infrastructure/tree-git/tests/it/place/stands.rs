// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a file of exclude rules stands, by the way to it from a folder
//! of the repository's: the repository's own `info/exclude` and the
//! exclude file that its configuration states are each read only where
//! the way stays under its start; one whose way leaves is not read and
//! refuses nothing; one that the system will not place, or that cannot
//! be read, a folder among them, refuses the working tree; a path that
//! does not open as a file states nothing; and a stated file is looked
//! for afresh by each working tree.

use std::os::unix::fs::symlink;
use std::path::Path;

use ports_suite::tree::Prepared;

use super::made::{KEPT, STATED, drafted, in_place_of_the_kept, refusal_at, state};
use crate::git::{git, listed_by_git, stopped_at_its_rules};
use crate::home::{at_home, listed, paths, these};
use crate::room::{Locked, holding, opened};

/// Returns what opens the refusal of the working tree at `top`, where it
/// is refused as unreadable when it is made.
fn refused_at(top: &Path) -> Option<String> {
    refusal_at(top).map(|(what, _)| what)
}

/// Returns whether git, as it stopped saying `said`, said that it cannot
/// use a file as an exclude file.
fn of_an_exclude_file(said: Option<&str>) -> bool {
    said.is_some_and(|said| said.contains("cannot use") && said.contains("as an exclude file"))
}

/// The repository's own `info/exclude` is read where a link leads it to a file under the folder that holds it, and is not read where the link's way leaves that folder.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded, and a file `rules` of its own folder names `*.bak` too. Its `info/exclude` is replaced by a link, in turn: to that `rules`, written from the link's own folder as `../rules`; to `policy/hidden` of its working tree, written as `../../policy/hidden`, which climbs above the repository's own folder; and to a file outside the repository that names `*.bak`, written by its whole path. Under each, the adapter and git itself, as a user whose own files ignore nothing, list the working tree.
///
/// Expected behavior:
/// - under each, git itself lists `main.py` and `policy/hidden`, with no `draft.bak`: it reads through every link;
/// - with the link to `rules`, the tree's paths are those two;
/// - with the link into the working tree, and with the link written from the root, the tree's paths are all three, `draft.bak` among them: the file is not read, and nothing is refused.
#[test]
fn the_repository_s_own_info_exclude_is_read_only_where_its_way_stays_under_the_folder_that_holds_it()
 {
    let folder = drafted("place-kept");
    let (home, top) = (folder.home(), folder.path());
    at_home(home, &[("apart/hidden", "*.bak\n")]).expect("the file is written");
    std::fs::write(top.join(".git/rules"), "*.bak\n").expect("the file is written");
    let read = these(["main.py", "policy/hidden"]);
    let all = these(["draft.bak", "main.py", "policy/hidden"]);
    let outside = home.join("apart/hidden");
    let targets = [
        Path::new("../rules"),
        Path::new("../../policy/hidden"),
        outside.as_path(),
    ];

    let listed = targets.map(|target| {
        let _ = in_place_of_the_kept(top, &|kept| {
            symlink(target, kept).expect("the link is made");
        });
        (listed(top), listed_by_git(home, top))
    });

    assert_eq!(
        listed,
        [
            (Ok(read.clone()), read.clone()),
            (Ok(all.clone()), read.clone()),
            (Ok(all), read),
        ]
    );
}

/// A folder that stands where a file of rules is looked for, inside the repository, refuses the working tree, where git stops.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, none recorded. The members are three folders, each put in turn where a file of rules is looked for: `policy`, a folder of the working tree, stated as `core.excludesFile`; the working tree's top, stated as `policy/..`, one step down and one up; and, with no file stated, a folder made in place of the repository's own `info/exclude`. Under each, the working tree is asked, and git is asked for the untracked paths that its rules leave.
///
/// Expected behavior:
/// - under each of the first two, the working tree is refused as unreadable, and the refusal opens with the stated exclude file;
/// - under the third, it is refused as unreadable, and the refusal opens with the repository's own `info/exclude`;
/// - under each, git itself stops, and says that it cannot use that folder as an exclude file.
#[test]
fn a_folder_where_a_file_of_rules_is_looked_for_inside_the_repository_refuses_the_working_tree() {
    let folder = drafted("place-folder");
    let (home, top) = (folder.home(), folder.path());

    for stated in ["policy", "policy/.."] {
        state(home, top, stated);

        assert_eq!(refused_at(top).as_deref(), Some(STATED), "{stated}");
        let by_git = stopped_at_its_rules(home, top);
        assert!(
            of_an_exclude_file(by_git.as_deref()),
            "{stated}: {by_git:?}"
        );
    }
    let _ = git(
        home,
        top,
        &["config", "--local", "--unset", "core.excludesFile"],
    );
    let _ = in_place_of_the_kept(top, &|kept| {
        std::fs::create_dir(kept).expect("the folder is made");
    });

    let by_git = stopped_at_its_rules(home, top);
    assert_eq!(refused_at(top).as_deref(), Some(KEPT));
    assert!(of_an_exclude_file(by_git.as_deref()), "{by_git:?}");
}

/// A file of rules that stands inside the repository and cannot be read refuses the working tree.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, none recorded. The members are two files that each name `*.bak`, each set in turn to the mode `000` while the working tree is asked: `policy/hidden`, stated as `core.excludesFile`; and, with that mode given back and no file stated, the repository's own `info/exclude`.
///
/// Expected behavior:
/// - each file is one that the test's user cannot read;
/// - under the first, the working tree is refused as unreadable, and the refusal opens with the stated exclude file;
/// - under the second, it is refused as unreadable, and the refusal opens with the repository's own `info/exclude`.
#[test]
fn a_file_of_rules_inside_the_repository_that_cannot_be_read_refuses_the_working_tree() {
    let folder = drafted("place-closed-file");
    let (home, top) = (folder.home(), folder.path());
    let stated = top.join("policy/hidden");
    let kept = in_place_of_the_kept(top, &|kept| {
        std::fs::write(kept, "*.bak\n").expect("the file is written");
    });
    state(home, top, "policy/hidden");

    let (stated_is_read, by_the_stated) = {
        let _closed = Locked::at(&stated, 0o000).expect("the file's mode is set");
        (std::fs::read(&stated), refused_at(top))
    };
    let _ = git(
        home,
        top,
        &["config", "--local", "--unset", "core.excludesFile"],
    );
    let (kept_is_read, by_the_kept) = {
        let _closed = Locked::at(&kept, 0o000).expect("the file's mode is set");
        (std::fs::read(&kept), refused_at(top))
    };

    assert!(stated_is_read.is_err());
    assert!(kept_is_read.is_err());
    assert_eq!(by_the_stated.as_deref(), Some(STATED));
    assert_eq!(by_the_kept.as_deref(), Some(KEPT));
}

/// A file of rules of which the system will not say where it leads refuses the working tree, and states no rule in silence.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, none recorded, and a link `policy/round` that leads to itself. The members are three paths at which a file of rules is looked for: `.git/vault/hidden`, stated as `core.excludesFile`, a file of the repository's own folder that names `*.bak`, under a folder that is set to the mode `000` while it is asked; `policy/round`, stated in turn; and, with no file stated, the repository's own `info/exclude`, replaced by a link to itself. Under each, the working tree is asked.
///
/// Expected behavior:
/// - the folder at the mode `000` is one that the test's user cannot enter;
/// - under each of the first two, the working tree is refused as unreadable, and the refusal opens with the stated exclude file;
/// - under the third, it is refused as unreadable, and the refusal opens with the repository's own `info/exclude`.
#[test]
fn a_file_of_rules_that_the_system_will_not_place_refuses_the_working_tree() {
    let folder = drafted("place-unplaced");
    let (home, top) = (folder.home(), folder.path());
    let vault = top.join(".git/vault");
    std::fs::create_dir(&vault).expect("the folder is made");
    std::fs::write(vault.join("hidden"), "*.bak\n").expect("the file is written");
    symlink("round", top.join("policy/round")).expect("the link is made");

    state(home, top, ".git/vault/hidden");
    let (entered, behind_the_closed_folder) = {
        let _closed = Locked::at(&vault, 0o000).expect("the folder's mode is set");
        (std::fs::metadata(vault.join("hidden")), refused_at(top))
    };
    state(home, top, "policy/round");
    let in_a_circle = refused_at(top);
    state(home, top, "");
    let _ = in_place_of_the_kept(top, &|kept| {
        symlink("exclude", kept).expect("the link is made");
    });
    let kept_in_a_circle = refused_at(top);

    assert!(entered.is_err());
    assert_eq!(behind_the_closed_folder.as_deref(), Some(STATED));
    assert_eq!(in_a_circle.as_deref(), Some(STATED));
    assert_eq!(kept_in_a_circle.as_deref(), Some(KEPT));
}

/// A stated path that does not open as a file states no rule, as for git, though a file stands on its way.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, none recorded, and a link `policy/slashed` whose target is written `hidden/`, the file's name with a `/` after it. The members are four paths, each stated in turn as `core.excludesFile` by the repository's own configuration: `policy/hidden/`, the file's own path with a `/` after it; `policy/hidden/deeper`, a name beneath the file; `policy/hidden/..`, the folder above the file, asked of the file as if it were a folder; and `policy/slashed`.
///
/// Expected behavior:
/// - under each, the tree's paths are the three files and the link, `draft.bak` among them: the file is not read, and nothing is refused;
/// - under each, they are the ones that git itself lists as a user whose own files ignore nothing.
#[test]
fn a_stated_path_that_does_not_open_as_a_file_states_no_rule() {
    let folder = drafted("place-no-file");
    let (home, top) = (folder.home(), folder.path());
    symlink("hidden/", top.join("policy/slashed")).expect("the link is made");

    let stated = [
        "policy/hidden/",
        "policy/hidden/deeper",
        "policy/hidden/..",
        "policy/slashed",
    ];
    for stated in stated {
        state(home, top, stated);

        let by_the_adapter = listed(top);

        assert_eq!(
            by_the_adapter,
            Ok(these([
                "draft.bak",
                "main.py",
                "policy/hidden",
                "policy/slashed"
            ])),
            "{stated}"
        );
        assert_eq!(by_the_adapter, Ok(listed_by_git(home, top)), "{stated}");
    }
}

/// A stated file that is made, replaced or removed after a repository was opened is judged anew by each working tree of that repository.
///
/// Scenario: a repository holds `draft.bak` and `main.py`, none recorded, and its own configuration states `policy/late` as `core.excludesFile`, at which nothing stands. The repository is opened once, and its working tree is asked and listed five times: as it stands; after `policy/late` is written, naming `*.bak`; after that file is replaced by one that names `main.py`; after it is replaced by a link to a file outside the repository that names `*.bak`; and after the link is removed.
///
/// Expected behavior:
/// - with nothing there, the paths are `draft.bak` and `main.py`;
/// - with the file made, they are `main.py` and `policy/late`;
/// - with the file replaced, they are `draft.bak` and `policy/late`;
/// - with the link that leads out in its place, they are `draft.bak`, `main.py` and `policy/late`: the file outside is not read;
/// - with nothing there again, they are `draft.bak` and `main.py`.
#[test]
fn a_stated_file_made_replaced_or_removed_after_a_repository_was_opened_is_judged_by_each_tree() {
    let files = Prepared::new()
        .file("draft.bak", "a draft\n")
        .file("main.py", "main = 1\n");
    let folder = holding("place-late", &files);
    let (home, top) = (folder.home(), folder.path());
    state(home, top, "policy/late");
    at_home(home, &[("apart/hidden", "*.bak\n")]).expect("the file is written");
    let late = top.join("policy/late");
    let repository = opened(&folder).expect("the folder is a repository");
    let read = || repository.working_tree().and_then(|tree| paths(&tree));

    let with_nothing = read();
    at_home(top, &[("policy/late", "*.bak\n")]).expect("the file is written");
    let made = read();
    std::fs::write(&late, "main.py\n").expect("the file is written");
    let replaced = read();
    std::fs::remove_file(&late).expect("the file is removed");
    symlink(home.join("apart/hidden"), &late).expect("the link is made");
    let leading_out = read();
    std::fs::remove_file(&late).expect("the link is removed");
    let with_nothing_again = read();

    assert_eq!(with_nothing, Ok(these(["draft.bak", "main.py"])));
    assert_eq!(made, Ok(these(["main.py", "policy/late"])));
    assert_eq!(replaced, Ok(these(["draft.bak", "policy/late"])));
    assert_eq!(
        leading_out,
        Ok(these(["draft.bak", "main.py", "policy/late"]))
    );
    assert_eq!(with_nothing_again, Ok(these(["draft.bak", "main.py"])));
}

/// A repository that states its own working tree is opened by any name of that folder.
///
/// Scenario: a repository holds `main.py`, not recorded, and its own configuration states the whole path of its top as `core.worktree`. Beside it stands a link to its top. The members are two ways of asking the working tree: by the top's own path, and through the link.
///
/// Expected behavior:
/// - asked either way, the tree's one path is `main.py`: the folder asked is the working tree that the configuration states, whichever name leads to it;
/// - it is what git itself lists as a user whose own files ignore nothing.
#[test]
fn a_repository_that_states_its_own_working_tree_is_opened_by_any_name_of_that_folder() {
    let folder = holding(
        "place-stated-tree",
        &Prepared::new().file("main.py", "main = 1\n"),
    );
    let (home, top) = (folder.home(), folder.path());
    let whole = top.to_str().expect("the room's path is text");
    let _ = git(home, top, &["config", "--local", "core.worktree", whole]);
    let through = home.join("to-the-top");
    symlink(top, &through).expect("the link is made");

    let (by_its_path, through_the_link) = (listed(top), listed(&through));

    assert_eq!(by_its_path, Ok(these(["main.py"])));
    assert_eq!(through_the_link, Ok(these(["main.py"])));
    assert_eq!(listed_by_git(home, top), these(["main.py"]));
}

/// A way written as a folder's reads no file, whether the path or a link at its end is written so; a link on the way that is written so, and a name that ends in a dot, change nothing.
///
/// Scenario: a repository holds `draft.bak`, `main.py` and `policy/hidden`, which names `*.bak`, with `policy/dotted.`, a file of the same rule whose name ends in a dot; a link `policy/plain` to `hidden`; and a link `gate` at the top to `policy/`, a target with a separator at its end. Its configuration states an exclude file by five paths in turn: `policy/hidden/.`, a file's path with a separator and a dot after it; `policy/plain/`, a link to a file with a separator after it; `policy/hidden`; `policy/dotted.`; and `gate/hidden`, through the link whose target is written as a folder's. After each the working tree is listed, and git lists it, as a user whose own files ignore nothing.
///
/// Expected behavior:
/// - the two links are made;
/// - under each of the first two paths no rule is read, and `draft.bak` is listed;
/// - under each of the last three the file is read, and `draft.bak` is not listed;
/// - git lists the same under each of the five.
#[test]
fn a_way_written_as_a_folder_s_reads_no_file_and_a_link_on_the_way_written_so_changes_nothing() {
    let folder = drafted("place-as-a-folder");
    let (home, top) = (folder.home(), folder.path());
    std::fs::write(top.join("policy/dotted."), "*.bak\n").expect("the file is written");
    let links = [
        symlink("hidden", top.join("policy/plain")),
        symlink("policy/", top.join("gate")),
    ];
    let read = [
        "gate",
        "main.py",
        "policy/dotted.",
        "policy/hidden",
        "policy/plain",
    ];
    let unread = [
        "draft.bak",
        "gate",
        "main.py",
        "policy/dotted.",
        "policy/hidden",
        "policy/plain",
    ];

    let stated = [
        "policy/hidden/.",
        "policy/plain/",
        "policy/hidden",
        "policy/dotted.",
        "gate/hidden",
    ];
    let listings = stated.map(|path| {
        state(home, top, path);
        (listed(top), listed_by_git(home, top))
    });

    assert!(links.iter().all(Result::is_ok));
    let [slash_dot, linked_slash, plain, dotted, through] = listings;
    for (by_the_adapter, by_git) in [slash_dot, linked_slash] {
        assert_eq!(by_the_adapter, Ok(these(unread)));
        assert_eq!(by_git, these(unread));
    }
    for (by_the_adapter, by_git) in [plain, dotted, through] {
        assert_eq!(by_the_adapter, Ok(these(read)));
        assert_eq!(by_git, these(read));
    }
}
