// SPDX-License-Identifier: MIT OR Apache-2.0
//! The exclude rules of a working tree: each folder's own, read through
//! the names that the folder lists, in git's order, and held to what git
//! itself lists; and which of the repository's own rules ignores a path
//! that no file holds: in a working tree, its own rules as the walk reads
//! them, and at a revision, the `.gitignore` files that it holds alone.

use std::ffi::OsStr;
use std::num::NonZeroU32;

use ordy_tree_git::Repository;
use ports::{Ignoring, Revisions as _, Tree, TreeError, TreePath};
use ports_suite::tree::{Folder, Prepared, assert_holds, assert_ignores, ignored};

use crate::git::{add, checkout, commit, git, listed_by_git, states};
use crate::home::paths;
use crate::room::{Locked, opened, room, working};

/// The exclude rules are read in git's order, of files and of folders.
///
/// Scenario: on a clean checkout of the suite's head, a `.gitignore` is recorded that names `build/`, `*.tmp`, `!keep.tmp` and `vendor/ignored/`, with `build/kept.py`, a tracked file in a folder that it ignores, and a `pkg/.gitignore` that names `!b.tmp`, `*.cache` and `/only.txt`; the repository's own `info/exclude` names `!a.tmp` and `*.bak`. Then, with nothing recorded, these are made: `build/new.py`, `a.tmp`, `keep.tmp`, `pkg/b.tmp`, `pkg/e.tmp`, `pkg/c.cache`, `shape/c.cache`, `pkg/only.txt`, `pkg/sub/only.txt`, `pkg/d.bak`, and a repository of its own at `vendor/ignored`.
///
/// Expected behavior:
/// - the tree holds the head's entries, the two `.gitignore`, `build/kept.py`, and of the unrecorded files `keep.tmp` and `pkg/b.tmp`, which a later rule takes back, `shape/c.cache`, which stands outside the folder whose rule names it, and `pkg/sub/only.txt`, which stands beneath the folder whose rule is anchored there; and none of the others: the top's rule holds beneath `pkg` too, and a folder's rule comes before the repository's own, which cannot take `a.tmp` back;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn the_exclude_rules_are_read_in_git_s_order_of_files_and_of_folders() {
    let folder = checkout(room(), "rules-order", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let (at_the_top, in_pkg) = (
        "build/\n*.tmp\n!keep.tmp\nvendor/ignored/\n",
        "!b.tmp\n*.cache\n/only.txt\n",
    );
    let recorded = Prepared::new()
        .file(".gitignore", at_the_top)
        .file("pkg/.gitignore", in_pkg)
        .file("build/kept.py", "kept = True\n");
    add(home, &recorded, top);
    let _ = git(home, top, &["add", "--force", "build/kept.py"]);
    let _ = commit(home, top, "the rules and a tracked file that they ignore");
    std::fs::write(top.join(".git/info/exclude"), "!a.tmp\n*.bak\n").expect("the file is written");
    let unrecorded = Prepared::new()
        .file("build/new.py", "new = True\n")
        .file("a.tmp", "scratch\n")
        .file("keep.tmp", "kept\n")
        .file("pkg/b.tmp", "kept\n")
        .file("pkg/e.tmp", "scratch\n")
        .file("pkg/c.cache", "scratch\n")
        .file("shape/c.cache", "kept\n")
        .file("pkg/only.txt", "scratch\n")
        .file("pkg/sub/only.txt", "kept\n")
        .file("pkg/d.bak", "scratch\n")
        .nested("vendor/ignored");
    add(home, &unrecorded, top);

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head()
        .file(".gitignore", at_the_top)
        .file("pkg/.gitignore", in_pkg)
        .file("build/kept.py", "kept = True\n")
        .file("keep.tmp", "kept\n")
        .file("pkg/b.tmp", "kept\n")
        .file("shape/c.cache", "kept\n")
        .file("pkg/sub/only.txt", "kept\n");
    assert_holds(&tree, &held);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A folder's rules are read under the name that the folder lists, whatever spelling the repository holds the folder by.
///
/// Scenario: a repository states that it precomposes names and records `a.py`; then a folder whose name holds a decomposed letter is made, unrecorded, with a `.gitignore` that names `*.log`, and the files `x.log` and `y.py`. On a disk that keeps the two spellings of a letter apart, nothing stands under the folder's precomposed name.
///
/// Expected behavior:
/// - the tree holds `a.py`, and the folder's `.gitignore` and `y.py` under the folder's decomposed bytes, and no `x.log`;
/// - git itself lists no `x.log`.
#[test]
fn a_folder_s_rules_are_read_under_the_name_that_the_folder_lists() {
    let recorded = Prepared::new().file("a.py", "a = 1\n");
    let folder = checkout(room(), "rules-decomposed", &recorded);
    let (home, top) = (folder.home(), folder.path());
    states(top, "[core]\n\tprecomposeunicode = true\n");
    let unrecorded = Prepared::new()
        .file("cafe\u{301}/.gitignore", "*.log\n")
        .file("cafe\u{301}/x.log", "noise\n")
        .file("cafe\u{301}/y.py", "y = 1\n");
    add(home, &unrecorded, top);

    let tree = working(&folder).expect("the repository has a working tree");

    let held = recorded
        .file("cafe\u{301}/.gitignore", "*.log\n")
        .file("cafe\u{301}/y.py", "y = 1\n");
    assert_holds(&tree, &held);
    let by_git = listed_by_git(home, top);
    assert!(by_git.iter().all(|path| !path.ends_with(b"x.log")));
}

/// The rules of a folder that a sparse checkout left off the disk are read from the index, as git reads them there with a full index.
///
/// Scenario: a repository records `a.py`, `in/kept.py`, `out/dropped.py` and an `out/.gitignore` that names `*.log`, and is then made sparse with a full index, keeping the folder `in`: git removes the folder `out` from disk, and its index holds the folder's files as skipped. Then `out/x.log` and `out/y.py` are made, unrecorded.
///
/// Expected behavior:
/// - the tree holds `a.py`, `in/kept.py` and `out/y.py`, and nothing else;
/// - the untracked paths that git itself lists are `out/y.py` alone.
#[test]
fn the_rules_of_a_folder_that_a_sparse_checkout_left_off_the_disk_are_read_from_the_index() {
    let recorded = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("in/kept.py", "kept = 1\n")
        .file("out/.gitignore", "*.log\n")
        .file("out/dropped.py", "dropped = 1\n");
    let folder = checkout(room(), "rules-sparse", &recorded);
    let (home, top) = (folder.home(), folder.path());
    let _ = git(home, top, &["sparse-checkout", "init", "--cone"]);
    let _ = git(home, top, &["sparse-checkout", "set", "in"]);
    let unrecorded = Prepared::new()
        .file("out/x.log", "noise\n")
        .file("out/y.py", "y = 1\n");
    add(home, &unrecorded, top);
    let others = git(
        home,
        top,
        &["ls-files", "-z", "--others", "--exclude-standard"],
    );

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("in/kept.py", "kept = 1\n")
        .file("out/y.py", "y = 1\n");
    assert_holds(&tree, &held);
    assert_eq!(others, b"out/y.py\0");
}

/// A listing whose index leaves no folder's rules off the disk opens none of the repository's objects.
///
/// Scenario: a repository records `a.py` and `pkg/b.py`, no folder's rules among them, and its working tree is opened; then its objects' folder is moved aside, so that opening it fails, and the tree is listed.
///
/// Expected behavior:
/// - the tree lists `a.py` and `pkg/b.py`, and refuses nothing.
#[test]
fn a_listing_with_no_folder_s_rules_left_off_the_disk_opens_no_object() {
    let recorded = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("pkg/b.py", "b = 1\n");
    let folder = checkout(room(), "rules-no-objects", &recorded);
    let tree = working(&folder).expect("the repository has a working tree");
    let objects = folder.path().join(".git/objects");
    std::fs::rename(&objects, objects.with_extension("aside"))
        .expect("the objects are moved aside");

    let listed = paths(&tree);

    assert_eq!(
        listed,
        Ok(vec![b"a.py".to_vec(), b"pkg/b.py".to_vec()]),
        "the tree lists both files and refuses nothing"
    );
}

/// A folder's rules in a file named in another case are read exactly where the disk folds case, whatever the repository states.
///
/// Scenario: the members are two repositories that record `a.py`, in each of which `.GITIGNORE`, which names `*.log`, and `x.log` are made, unrecorded: the first states that it ignores case, and the second that it does not. Git opens a folder's rules by the name `.gitignore`: a disk that folds case gives the file under that name too, and a disk that keeps case apart gives nothing there.
///
/// Expected behavior:
/// - each tree's paths are the ones that git itself lists in the working tree, on either disk;
/// - where the test's disk gives the file under the name `.gitignore`, each tree holds `a.py` and `.GITIGNORE`, and no `x.log`; where it does not, each holds `x.log` too.
#[test]
fn a_folder_s_rules_in_a_file_named_in_another_case_are_read_where_the_disk_folds_case() {
    let recorded = Prepared::new().file("a.py", "a = 1\n");
    let listed = recorded.clone().file(".GITIGNORE", "*.log\n");

    for (name, ignores) in [
        ("rules-other-case", "true"),
        ("rules-other-case-kept", "false"),
    ] {
        let folder = checkout(room(), name, &recorded);
        let (home, top) = (folder.home(), folder.path());
        states(top, &format!("[core]\n\tignorecase = {ignores}\n"));
        let unrecorded = Prepared::new()
            .file(".GITIGNORE", "*.log\n")
            .file("x.log", "noise\n");
        add(home, &unrecorded, top);
        let folds = top.join(".gitignore").exists();

        let tree = working(&folder).expect("the repository has a working tree");

        assert_eq!(paths(&tree), Ok(listed_by_git(home, top)), "{name}");
        let held = if folds {
            listed.clone()
        } else {
            listed.clone().file("x.log", "noise\n")
        };
        assert_holds(&tree, &held);
    }
}

/// Of a folder's rules in two spellings, `.gitignore` and `.GITIGNORE`, the file that git opens by the name `.gitignore` is read.
///
/// Scenario: a repository records `a.py`; then `.gitignore`, which names `*.log`, `x.log` and `x.tmp` are made, unrecorded, and after them `.GITIGNORE`, which names `*.tmp`. A disk that keeps case apart holds two files, and git opens `.gitignore`; a disk that folds case holds one, under the first name written, and the second write lands on it. Whether the disk keeps case apart is asked of `X.LOG`, which no folder lists.
///
/// Expected behavior:
/// - the folder lists `.GITIGNORE` exactly where the disk keeps case apart;
/// - the tree's paths are the ones that git itself lists in the working tree, on either disk;
/// - where the disk keeps case apart, the tree holds `a.py`, both rules files and `x.tmp`, and no `x.log`; where it folds case, it holds `a.py`, `.gitignore`, which names `*.tmp`, and `x.log`, and no `x.tmp`.
#[test]
fn of_a_folder_s_rules_in_two_spellings_the_file_that_git_opens_is_read() {
    let recorded = Prepared::new().file("a.py", "a = 1\n");
    let folder = checkout(room(), "rules-two-spellings", &recorded);
    let (home, top) = (folder.home(), folder.path());
    let unrecorded = Prepared::new()
        .file(".gitignore", "*.log\n")
        .file("x.log", "noise\n")
        .file("x.tmp", "noise\n");
    add(home, &unrecorded, top);
    std::fs::write(top.join(".GITIGNORE"), "*.tmp\n").expect("the file is written");
    let apart = !top.join("X.LOG").exists();
    let listed: Vec<_> = std::fs::read_dir(top)
        .expect("the folder is listed")
        .map(|entry| entry.expect("the folder is listed").file_name())
        .collect();

    let tree = working(&folder).expect("the repository has a working tree");

    assert_eq!(listed.iter().any(|name| name == ".GITIGNORE"), apart);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
    let held = if apart {
        recorded
            .file(".gitignore", "*.log\n")
            .file(".GITIGNORE", "*.tmp\n")
            .file("x.tmp", "noise\n")
    } else {
        recorded
            .file(".gitignore", "*.tmp\n")
            .file("x.log", "noise\n")
    };
    assert_holds(&tree, &held);
}

/// A link named as a folder's rules states nothing, as git reads none through one.
///
/// Scenario: on a clean checkout of the suite's head stand, unrecorded, a file `rules` that names `*.log`, a link `.gitignore` to it, and `x.log`.
///
/// Expected behavior:
/// - the tree holds the head's entries, `rules`, the link with its target, and `x.log`;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn a_link_named_as_a_folder_s_rules_states_nothing() {
    let folder = checkout(room(), "rules-link", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let unrecorded = Prepared::new()
        .file("rules", "*.log\n")
        .link(".gitignore", "rules")
        .file("x.log", "kept\n");
    add(home, &unrecorded, top);

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head()
        .file("rules", "*.log\n")
        .link(".gitignore", "rules")
        .file("x.log", "kept\n");
    assert_holds(&tree, &held);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A folder's rules that cannot be read fail the listing, and are never read as no rules.
///
/// Scenario: on a clean checkout of the suite's head stand, unrecorded, `scratch/.gitignore`, which names `*.log`, and `scratch/x.log`; the rules file is set to the mode `000`, and the tree is listed.
///
/// Expected behavior:
/// - the rules file is one that the test's user cannot read;
/// - the listing is refused as unreadable, and the refusal names what stands at `scratch/.gitignore` of the working tree.
#[test]
fn a_folder_s_rules_that_cannot_be_read_fail_the_listing() {
    let folder = checkout(room(), "rules-closed", &Prepared::head());
    let unrecorded = Prepared::new()
        .file("scratch/.gitignore", "*.log\n")
        .file("scratch/x.log", "noise\n");
    add(folder.home(), &unrecorded, folder.path());
    let rules = folder.path().join("scratch/.gitignore");
    let _locked = Locked::at(&rules, 0o000).expect("the file's mode is set");

    let tree = working(&folder).expect("the repository has a working tree");
    let refused = tree.entries().map(|_| ());

    assert!(std::fs::read(&rules).is_err());
    let named = "What stands at `scratch/.gitignore` of the working tree";
    assert!(
        matches!(&refused, Err(TreeError::Unreadable { what, .. }) if what == named),
        "{refused:?}"
    );
}

/// The rules of a file that is gone from the disk are gone with it.
///
/// Scenario: on a clean checkout of the suite's head, a `.gitignore` that names `*.log` is recorded, and then removed from disk, with nothing recorded; `x.log` is made, unrecorded. The index still holds the rules file, and holds it as no skipped one.
///
/// Expected behavior:
/// - the tree holds the head's entries and `x.log`, and no `.gitignore`;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn the_rules_of_a_file_that_is_gone_from_the_disk_are_gone_with_it() {
    let folder = checkout(room(), "rules-gone", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    add(home, &Prepared::new().file(".gitignore", "*.log\n"), top);
    let _ = commit(home, top, "the rules");
    std::fs::remove_file(top.join(".gitignore")).expect("the file is removed");
    add(home, &Prepared::new().file("x.log", "kept\n"), top);

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &Prepared::head().file("x.log", "kept\n"));
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A rule matches a name in another case exactly where the repository ignores case.
///
/// Scenario: the members are two repositories that record `a.py` and a `.gitignore` that names `*.LOG`, in each of which `x.log` is made, unrecorded. The first states that it ignores case, and the second that it does not.
///
/// Expected behavior:
/// - the first tree holds `.gitignore` and `a.py`, and no `x.log`; the second holds `x.log` too;
/// - each tree's paths are the ones that git itself lists in the working tree.
#[test]
fn a_rule_matches_a_name_in_another_case_exactly_where_the_repository_ignores_case() {
    let recorded = Prepared::new()
        .file(".gitignore", "*.LOG\n")
        .file("a.py", "a = 1\n");
    let members = [
        ("rules-any-case", "true", recorded.clone()),
        (
            "rules-one-case",
            "false",
            recorded.clone().file("x.log", "noise\n"),
        ),
    ];

    for (name, ignores, held) in members {
        let folder = checkout(room(), name, &recorded);
        let (home, top) = (folder.home(), folder.path());
        states(top, &format!("[core]\n\tignorecase = {ignores}\n"));
        add(home, &Prepared::new().file("x.log", "noise\n"), top);

        let tree = working(&folder).expect("the repository has a working tree");

        assert_holds(&tree, &held);
        assert_eq!(paths(&tree), Ok(listed_by_git(home, top)), "{name}");
    }
}

/// A linked working tree honours the rules of the repository that it is linked to.
///
/// Scenario: a repository records `a.py`, and its own `info/exclude` names `*.bak`; a second working tree of it is linked in another folder, whose `.git` is a file, and there `x.bak` and `y.py` are made, unrecorded.
///
/// Expected behavior:
/// - the linked tree holds `a.py` and `y.py`, and no `x.bak`;
/// - its paths are the ones that git itself lists there.
#[test]
fn a_linked_working_tree_honours_the_rules_of_the_repository_that_it_is_linked_to() {
    let recorded = Prepared::new().file("a.py", "a = 1\n");
    let folder = checkout(room(), "rules-linked-main", &recorded);
    let linked = Folder::fresh(room(), "rules-linked");
    let home = folder.home();
    std::fs::write(folder.path().join(".git/info/exclude"), "*.bak\n")
        .expect("the file is written");
    let words = [
        OsStr::new("worktree"),
        OsStr::new("add"),
        OsStr::new("--quiet"),
        OsStr::new("--detach"),
        linked.path().as_os_str(),
    ];
    let _ = git(home, folder.path(), &words);
    let unrecorded = Prepared::new()
        .file("x.bak", "noise\n")
        .file("y.py", "y = 1\n");
    add(home, &unrecorded, linked.path());

    let tree = Repository::open(linked.path())
        .expect("the folder is a repository")
        .working_tree()
        .expect("the repository has a working tree");

    assert_holds(&tree, &recorded.file("y.py", "y = 1\n"));
    assert_eq!(paths(&tree), Ok(listed_by_git(home, linked.path())));
}

/// A working tree and the revision that it checks out each say which rule ignores each path of the suite.
///
/// Scenario: the suite's tree with ignore rules is committed and checked out, and both its working tree and the tree at `HEAD` are asked the suite's paths, none of which stands in it.
///
/// Expected behavior:
/// - each says the suite's answer for each path: the file and the line of the rule that ignores it, the top's rule beneath `pkg` among them and a folder that a rule ignores ignoring what stands beneath it, and none where a later rule takes a path back or a rule is anchored at another folder.
#[test]
fn a_working_tree_and_its_revision_each_say_which_rule_ignores_each_path_of_the_suite() {
    let folder = checkout(room(), "ignored-suite", &Prepared::ignoring());

    let tree = working(&folder).expect("the repository has a working tree");
    let repository = opened(&folder).expect("the folder is a repository");
    let at_head = repository.tree("HEAD").expect("the history holds HEAD");

    assert_ignores(&tree, &ignored());
    assert_ignores(&at_head, &ignored());
}

/// A rule that no commit holds ignores a path in the working tree alone.
///
/// Scenario: the suite's tree with ignore rules is committed and checked out; then the repository's own `info/exclude` names `*.tmp`, and `pkg/.gitignore` gains, unrecorded, a third line `gen.py`; a commit after it records `pkg/.gitignore` with `*.cache` in place of `version.py`, and is not checked out.
///
/// Expected behavior:
/// - the working tree says that `scratch.tmp` is ignored by line 1 of `info/exclude` and `pkg/gen.py` by line 3 of `pkg/.gitignore`;
/// - the tree at `HEAD`, which holds neither rule, says that none ignores either;
/// - the tree at the later commit says that line 1 of its own `pkg/.gitignore` ignores `pkg/x.cache`, and that none ignores `pkg/version.py`, whatever stands on disk.
#[test]
fn a_rule_that_no_commit_holds_ignores_a_path_in_the_working_tree_alone() {
    let folder = checkout(room(), "ignored-apart", &Prepared::ignoring());
    let (home, top) = (folder.home(), folder.path());
    let first = String::from_utf8_lossy(&git(home, top, &["rev-parse", "HEAD"]))
        .trim()
        .to_owned();
    std::fs::write(top.join(".git/info/exclude"), "*.tmp\n").expect("the file is written");
    let later = Prepared::new().file("pkg/.gitignore", "*.cache\n!keep.log\n");
    add(home, &later, top);
    let second = commit(home, top, "other rules");
    let _ = git(home, top, &["checkout", "--quiet", &first]);
    std::fs::write(
        top.join("pkg/.gitignore"),
        "version.py\n!keep.log\ngen.py\n",
    )
    .expect("the file is written");

    let rule = |file: &str, line: u32| Ignoring {
        file: file.to_owned(),
        line: NonZeroU32::new(line).expect("a line counts from 1"),
    };
    let path = |text: &str| TreePath::new(text.as_bytes().to_vec()).expect("the path is a path");
    let tree = working(&folder).expect("the repository has a working tree");
    let repository = opened(&folder).expect("the folder is a repository");
    let (at_first, at_second) = (
        repository
            .tree(&first)
            .expect("the history holds the first commit"),
        repository
            .tree(&second)
            .expect("the history holds the later commit"),
    );

    assert_eq!(
        tree.ignored(&path("scratch.tmp")),
        Ok(Some(rule("info/exclude", 1)))
    );
    assert_eq!(
        tree.ignored(&path("pkg/gen.py")),
        Ok(Some(rule("pkg/.gitignore", 3)))
    );
    assert_eq!(at_first.ignored(&path("scratch.tmp")), Ok(None));
    assert_eq!(at_first.ignored(&path("pkg/gen.py")), Ok(None));
    assert_eq!(
        at_second.ignored(&path("pkg/x.cache")),
        Ok(Some(rule("pkg/.gitignore", 1)))
    );
    assert_eq!(at_second.ignored(&path("pkg/version.py")), Ok(None));
}

/// A rule matches a name in another case in the working tree, where the repository ignores case, and never at a revision, which reads each name by its bytes.
///
/// Scenario: the suite's tree with ignore rules is committed and checked out, and the repository's own configuration states that it ignores case; its working tree and the tree at `HEAD` are asked of `pkg/VERSION.py`, which line 1 of `pkg/.gitignore` names as `version.py`.
///
/// Expected behavior:
/// - the working tree says that line 1 of `pkg/.gitignore` ignores it;
/// - the tree at `HEAD` says that no rule does.
#[test]
fn a_rule_matches_a_name_in_another_case_in_the_working_tree_alone() {
    let folder = checkout(room(), "ignored-case", &Prepared::ignoring());
    let _ = git(
        folder.home(),
        folder.path(),
        &["config", "core.ignorecase", "true"],
    );
    let path = TreePath::new(b"pkg/VERSION.py".to_vec()).expect("the path is a path");
    let tree = working(&folder).expect("the repository has a working tree");
    let repository = opened(&folder).expect("the folder is a repository");
    let at_head = repository.tree("HEAD").expect("the history holds HEAD");

    let rule = Ignoring {
        file: "pkg/.gitignore".to_owned(),
        line: NonZeroU32::MIN,
    };
    assert_eq!(tree.ignored(&path), Ok(Some(rule)));
    assert_eq!(at_head.ignored(&path), Ok(None));
}
