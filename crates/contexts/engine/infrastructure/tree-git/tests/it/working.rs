// SPDX-License-Identifier: MIT OR Apache-2.0
//! The working tree of a repository, held to the suite of the tree, to
//! what was prepared on disk, and to what git itself lists there.

use ports::{Revision, Tree, TreeError, TreePath};
use ports_suite::tree::{
    Folder, Prepared, assert_follows_bytes, assert_holds, assert_refuses, assert_tells,
    assert_tokens_as_asked,
};

use crate::git::{add, checkout, commit, git, listed_by_git};
use crate::room::{room, working};

/// Returns the paths of the entries of `tree`, in their order.
fn paths(tree: &impl Tree) -> Result<Vec<Vec<u8>>, TreeError> {
    Ok(tree
        .entries()?
        .into_iter()
        .map(|entry| entry.path.as_bytes().to_vec())
        .collect())
}

/// The working tree of a clean checkout holds what was recorded.
///
/// Scenario: the suite's head, eighteen files, four links and two nested repositories, is recorded in a repository, whose working tree is a clean checkout of it.
///
/// Expected behavior:
/// - the tree says that it is the working tree;
/// - the entries stand in the order of their paths, byte by byte, each path once, and are the head's: each file, each link with its target, and each nested repository as a nested tree, never entered;
/// - the bytes of each file are the head's, the tokens are one for each file, and two files carry equal tokens exactly where their bytes are equal;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn the_working_tree_of_a_clean_checkout_holds_what_was_recorded() {
    let folder = checkout(room(), "working-clean", &Prepared::head());

    let tree = working(&folder).expect("the repository has a working tree");

    assert_eq!(tree.revision(), Revision::Working);
    assert_holds(&tree, &Prepared::head());
    assert_eq!(
        paths(&tree),
        Ok(listed_by_git(folder.home(), folder.path()))
    );
}

/// The working tree gives its tokens as they are asked, and each is the id that git gives the bytes.
///
/// Scenario: on a clean checkout of the suite's base, the tokens are asked last path first, the first file once more, and then for a file and two paths that the tree does not hold; and git itself is asked for the id of the bytes of `pkg/kept.py`.
///
/// Expected behavior:
/// - the prepared tree holds two files or more;
/// - the tree gives one token for each path asked, the path asked twice answered twice, in the order asked;
/// - the refusal is for the first path asked that is no file;
/// - the token of `pkg/kept.py`, in hexadecimal, is the id that `git hash-object` gives the file.
#[test]
fn the_working_tree_gives_its_tokens_as_asked_and_each_is_the_id_that_git_gives_the_bytes() {
    let folder = checkout(room(), "working-tokens", &Prepared::base());
    let id = git(
        folder.home(),
        folder.path(),
        &["hash-object", "pkg/kept.py"],
    );

    let tree = working(&folder).expect("the repository has a working tree");

    assert_tokens_as_asked(&tree, &Prepared::base());
    let token = tree
        .tokens(&[TreePath::new("pkg/kept.py").expect("the path is a path")])
        .expect("the file has a token");
    let written: Vec<String> = token
        .iter()
        .flat_map(ports::Token::as_bytes)
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(written.concat(), String::from_utf8_lossy(&id).trim());
}

/// The working tree refuses what is no file of it, whatever the disk gives there.
///
/// Scenario: on a clean checkout of the suite's base, what is no file of the tree is asked: on disk, `links/folder` leads to the folder `pkg`, each nested repository holds a file `inside.py`, and the disk of the machine that runs the test may fold case and the two spellings of a letter.
///
/// Expected behavior:
/// - the bytes and the token of `no/such/file.py`, of each folder, of what the disk reaches through the link `links/folder`, of `inside.py` beneath each file, link and nested repository, of each prepared path spelled in the other case or with its `é` decomposed, and of each prepared file's path as a system that reads names otherwise would take it are refused as no such file;
/// - the bytes and the token of each link and of each nested repository are refused as not a file.
#[test]
fn the_working_tree_refuses_what_is_no_file_of_it_whatever_the_disk_gives_there() {
    let folder = checkout(room(), "working-refuses", &Prepared::base());

    let tree = working(&folder).expect("the repository has a working tree");

    assert_refuses(&tree, &Prepared::base());
}

/// The working tree holds work that no revision holds, and leaves out what git ignores and what is gone.
///
/// Scenario: on a clean checkout of the suite's head, a `.gitignore` that names `*.log` and `build/` is recorded with `tracked.log`, a tracked file that it matches; then, with nothing recorded, `pkg/edited.py` is changed, `pkg/untracked.py`, a link `escape` out of the tree and a repository of its own at `vendor/untracked` are made, `debug.log` and `build/out.py` are made, which the rules ignore, and `pkg/kept.py` is removed from disk.
///
/// Expected behavior:
/// - the tree holds the head's entries with `pkg/edited.py` as changed, `.gitignore`, `tracked.log`, `pkg/untracked.py`, the link with its target and the repository as a nested tree, and neither `debug.log`, `build/out.py` nor `pkg/kept.py`;
/// - what is no file of that tree is refused: the unrecorded link and the unrecorded repository as not a file, and what stands beneath them, with every other path that the suite asks, as no such file;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn the_working_tree_holds_unrecorded_work_and_leaves_out_what_git_ignores_and_what_is_gone() {
    let folder = checkout(room(), "working-dirty", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let rules = Prepared::new()
        .file(".gitignore", "*.log\nbuild/\n")
        .file("tracked.log", "kept on purpose\n");
    add(home, &rules, top);
    let _ = git(home, top, &["add", "--force", "tracked.log"]);
    let _ = commit(
        home,
        top,
        "the ignore rules and a tracked file that they match",
    );
    let unrecorded = Prepared::new()
        .file("pkg/edited.py", "x = 3\n")
        .file("pkg/untracked.py", "untracked = True\n")
        .link("escape", "../../outside.txt")
        .nested("vendor/untracked");
    add(home, &unrecorded, top);
    let ignored = Prepared::new()
        .file("debug.log", "noise\n")
        .file("build/out.py", "built = True\n");
    add(home, &ignored, top);
    std::fs::remove_file(top.join("pkg/kept.py")).expect("the file is removed");

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head()
        .file(".gitignore", "*.log\nbuild/\n")
        .file("tracked.log", "kept on purpose\n")
        .file("pkg/edited.py", "x = 3\n")
        .file("pkg/untracked.py", "untracked = True\n")
        .link("escape", "../../outside.txt")
        .nested("vendor/untracked")
        .without("pkg/kept.py");
    assert_holds(&tree, &held);
    assert_refuses(&tree, &held);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A tracked file under a folder that became a link is not read through the link.
///
/// Scenario: on a clean checkout of the suite's head, the folder `pkg` is replaced by a link to a folder outside the repository that holds `kept.py` with other bytes.
///
/// Expected behavior:
/// - the tree holds the head's entries that are not beneath `pkg`, and `pkg` itself as a link with its target;
/// - the bytes of `pkg/kept.py` are refused as no such file, and never given from outside.
#[test]
fn a_tracked_file_under_a_folder_that_became_a_link_is_not_read_through_the_link() {
    let folder = checkout(room(), "working-linked-folder", &Prepared::head());
    let outside = Folder::fresh(room(), "working-linked-folder-outside");
    add(
        outside.home(),
        &Prepared::new().file("kept.py", "from outside\n"),
        outside.path(),
    );
    std::fs::remove_dir_all(folder.path().join("pkg")).expect("the folder is removed");
    std::os::unix::fs::symlink(outside.path(), folder.path().join("pkg"))
        .expect("the link is made");

    let tree = working(&folder).expect("the repository has a working tree");

    let beneath: Vec<Vec<u8>> = Prepared::head()
        .placed()
        .map(|(placed, _)| placed.to_vec())
        .filter(|placed| placed.starts_with(b"pkg/"))
        .collect();
    let held = beneath
        .iter()
        .fold(Prepared::head(), Prepared::without)
        .link("pkg", outside.path().as_os_str().as_encoded_bytes());
    assert_holds(&tree, &held);
    let asked = TreePath::new("pkg/kept.py").expect("the path is a path");
    assert_eq!(
        tree.bytes(&asked),
        Err(TreeError::NoSuchFile {
            path: asked.clone()
        })
    );
}

/// A submodule that is not checked out is still a nested tree.
///
/// Scenario: on a clean checkout of the suite's head, the nested repository at `vendor/kept`, which the index holds as a submodule's pin, is replaced on disk by an empty folder, as a clone that fetched no submodule leaves it.
///
/// Expected behavior:
/// - the tree holds the head's entries, `vendor/kept` as a nested tree among them;
/// - the bytes of `vendor/kept` are refused as not a file;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn a_submodule_that_is_not_checked_out_is_still_a_nested_tree() {
    let folder = checkout(room(), "working-submodule", &Prepared::head());
    let place = folder.path().join("vendor/kept");
    std::fs::remove_dir_all(&place).expect("the nested repository is removed");
    std::fs::create_dir(&place).expect("the empty folder is made");

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &Prepared::head());
    let asked = TreePath::new("vendor/kept").expect("the path is a path");
    assert_eq!(
        tree.bytes(&asked),
        Err(TreeError::NotAFile {
            path: asked.clone()
        })
    );
    assert_eq!(
        paths(&tree),
        Ok(listed_by_git(folder.home(), folder.path()))
    );
}

/// The bytes of a file that the listing leaves out as ignored are given.
///
/// Scenario: on a clean checkout of the suite's head stand, unrecorded, a `.gitignore` that names `*.log`, and `debug.log`; the working tree is listed, and the bytes of `debug.log` are asked.
///
/// Expected behavior:
/// - the listing holds `.gitignore` and no `debug.log`;
/// - the bytes of `debug.log` are the bytes on disk.
#[test]
fn the_bytes_of_a_file_that_the_listing_leaves_out_as_ignored_are_given() {
    let folder = checkout(room(), "working-ignored-bytes", &Prepared::head());
    let unrecorded = Prepared::new()
        .file(".gitignore", "*.log\n")
        .file("debug.log", "noise\n");
    add(folder.home(), &unrecorded, folder.path());

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &Prepared::head().file(".gitignore", "*.log\n"));
    assert_eq!(
        tree.bytes(&TreePath::new("debug.log").expect("the path is a path")),
        Ok(b"noise\n".to_vec())
    );
}

/// A path that a sparse checkout left off the disk is not listed.
///
/// Scenario: on a clean checkout of the suite's head, `pkg/kept.py` is marked in git's index to be skipped in the working tree, as a sparse checkout marks a path, and removed from disk.
///
/// Expected behavior:
/// - the tree holds the head's entries without `pkg/kept.py`;
/// - git itself still lists the path, since its index holds it and it is not held to be deleted.
#[test]
fn a_path_that_a_sparse_checkout_left_off_the_disk_is_not_listed() {
    let folder = checkout(room(), "working-sparse", &Prepared::head());
    let _ = git(
        folder.home(),
        folder.path(),
        &["update-index", "--skip-worktree", "pkg/kept.py"],
    );
    std::fs::remove_file(folder.path().join("pkg/kept.py")).expect("the file is removed");

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &Prepared::head().without("pkg/kept.py"));
    assert!(listed_by_git(folder.home(), folder.path()).contains(&b"pkg/kept.py".to_vec()));
}

/// A file that git is told to assume unchanged is read from disk all the same.
///
/// Scenario: on a clean checkout of the suite's head, `pkg/kept.py` is marked in git's index as assumed unchanged, and then written with other bytes.
///
/// Expected behavior:
/// - the bytes of the file are the bytes on disk;
/// - the tree holds the head's entries with those bytes at `pkg/kept.py`, by its tokens too.
#[test]
fn a_file_that_git_is_told_to_assume_unchanged_is_read_from_disk_all_the_same() {
    let folder = checkout(room(), "working-assumed", &Prepared::head());
    let _ = git(
        folder.home(),
        folder.path(),
        &["update-index", "--assume-unchanged", "pkg/kept.py"],
    );
    std::fs::write(folder.path().join("pkg/kept.py"), "import sys\n").expect("the file is written");

    let tree = working(&folder).expect("the repository has a working tree");

    assert_eq!(
        tree.bytes(&TreePath::new("pkg/kept.py").expect("the path is a path")),
        Ok(b"import sys\n".to_vec())
    );
    assert_holds(&tree, &Prepared::head().file("pkg/kept.py", "import sys\n"));
}

/// What is neither a file, a link nor a folder is no entry and no file.
///
/// Scenario: on a clean checkout of the suite's head, the `mkfifo` program makes two named pipes: one in place of the tracked file `pkg/kept.py`, and one, unrecorded, at `pkg/pipe`.
///
/// Expected behavior:
/// - the program makes the pipes;
/// - the tree holds the head's entries without `pkg/kept.py`, and no `pkg/pipe`;
/// - the bytes of each are refused as no such file.
#[test]
fn what_is_neither_a_file_a_link_nor_a_folder_is_no_entry_and_no_file() {
    let folder = checkout(room(), "working-pipe", &Prepared::head());
    let place = folder.path().join("pkg/kept.py");
    std::fs::remove_file(&place).expect("the file is removed");
    let made = std::process::Command::new("mkfifo")
        .arg(&place)
        .arg(folder.path().join("pkg/pipe"))
        .status()
        .expect("the program starts");

    let tree = working(&folder).expect("the repository has a working tree");

    assert!(made.success());
    assert_holds(&tree, &Prepared::head().without("pkg/kept.py"));
    for pipe in ["pkg/kept.py", "pkg/pipe"] {
        let asked = TreePath::new(pipe).expect("the path is a path");
        assert_eq!(
            tree.bytes(&asked),
            Err(TreeError::NoSuchFile {
                path: asked.clone()
            }),
            "{pipe}"
        );
    }
}

/// The exclude rules are asked as git asks them, of files and of folders.
///
/// Scenario: on a clean checkout of the suite's head, a `.gitignore` is recorded that names `build/`, `*.tmp`, `!keep.tmp` and `vendor/ignored/`, with `build/kept.py`, a tracked file in a folder that it ignores. Then, with nothing recorded, `build/new.py`, `a.tmp`, `pkg/b.tmp` and `keep.tmp` are made, and a repository of its own at `vendor/ignored`.
///
/// Expected behavior:
/// - the tree holds the head's entries, `.gitignore`, `build/kept.py` and `keep.tmp`, which a later rule takes back; and neither `build/new.py`, which stands in an ignored folder beside a tracked file, nor `a.tmp`, `pkg/b.tmp` or the ignored repository;
/// - its paths are the ones that git itself lists in the working tree.
#[test]
fn the_exclude_rules_are_asked_as_git_asks_them_of_files_and_of_folders() {
    let folder = checkout(room(), "working-rules", &Prepared::head());
    let (home, top) = (folder.home(), folder.path());
    let rules = "build/\n*.tmp\n!keep.tmp\nvendor/ignored/\n";
    let recorded = Prepared::new()
        .file(".gitignore", rules)
        .file("build/kept.py", "kept = True\n");
    add(home, &recorded, top);
    let _ = git(home, top, &["add", "--force", "build/kept.py"]);
    let _ = commit(home, top, "the rules and a tracked file that they ignore");
    let unrecorded = Prepared::new()
        .file("build/new.py", "new = True\n")
        .file("a.tmp", "scratch\n")
        .file("pkg/b.tmp", "scratch\n")
        .file("keep.tmp", "kept\n")
        .nested("vendor/ignored");
    add(home, &unrecorded, top);

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head()
        .file(".gitignore", rules)
        .file("build/kept.py", "kept = True\n")
        .file("keep.tmp", "kept\n");
    assert_holds(&tree, &held);
    assert_eq!(paths(&tree), Ok(listed_by_git(home, top)));
}

/// A tracked file that became a folder is gone, and what stands beneath it is listed.
///
/// Scenario: on a clean checkout of the suite's head, the tracked file `pkg/kept.py` is removed, and a folder is made in its place that holds `inner.py`, unrecorded.
///
/// Expected behavior:
/// - the tree holds the head's entries without `pkg/kept.py`, and `pkg/kept.py/inner.py` with its bytes.
#[test]
fn a_tracked_file_that_became_a_folder_is_gone_and_what_stands_beneath_it_is_listed() {
    let folder = checkout(room(), "working-became-folder", &Prepared::head());
    std::fs::remove_file(folder.path().join("pkg/kept.py")).expect("the file is removed");
    let beneath = Prepared::new().file("pkg/kept.py/inner.py", "inner = 1\n");
    add(folder.home(), &beneath, folder.path());

    let tree = working(&folder).expect("the repository has a working tree");

    let held = Prepared::head()
        .without("pkg/kept.py")
        .file("pkg/kept.py/inner.py", "inner = 1\n");
    assert_holds(&tree, &held);
}

/// A folder that a sparse index holds in place of its files is no path of the tree.
///
/// Scenario: a repository records `a.py`, `in/kept.py`, `out/dropped.py` and `out/deep/dropped.py`, and is then made sparse with a sparse index, keeping the folder `in`: git removes the folder `out` from disk, and its index holds `out/` as one folder in place of the two files.
///
/// Expected behavior:
/// - git's index holds the folder `out/` itself;
/// - the tree holds `a.py` and `in/kept.py` and nothing else, and their bytes and tokens.
#[test]
fn a_folder_that_a_sparse_index_holds_in_place_of_its_files_is_no_path_of_the_tree() {
    let recorded = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("in/kept.py", "kept = 1\n")
        .file("out/dropped.py", "dropped = 1\n")
        .file("out/deep/dropped.py", "dropped = 2\n");
    let folder = checkout(room(), "working-sparse-index", &recorded);
    let (home, top) = (folder.home(), folder.path());
    let _ = git(
        home,
        top,
        &["sparse-checkout", "init", "--cone", "--sparse-index"],
    );
    let _ = git(home, top, &["sparse-checkout", "set", "in"]);
    let in_the_index = git(home, top, &["ls-files", "-z", "--sparse"]);

    let tree = working(&folder).expect("the repository has a working tree");

    assert!(
        in_the_index
            .split(|byte| *byte == 0)
            .any(|path| path == b"out/")
    );
    let on_disk = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("in/kept.py", "kept = 1\n");
    assert_holds(&tree, &on_disk);
}

/// The working trees of two repositories are compared by the plain comparison, and their tokens follow the bytes.
///
/// Scenario: the suite's base is recorded in one repository and its head in another, and the second's working tree is asked what changed since the first's: two folders are compared, and not one folder at two times.
///
/// Expected behavior:
/// - what changed is exactly the suite's plain answer: seven paths added, six removed, three changed, and `pkg/before.py` moved whole to `pkg/sub/after.py`;
/// - with no move, it is what the plain comparison gives, and nothing changed from the head to itself;
/// - of the paths that both hold as files, some kept their bytes and some did not, and each carries the same token in both exactly where it kept its bytes.
#[test]
fn the_working_trees_of_two_repositories_are_compared_by_the_plain_comparison() {
    let before = checkout(room(), "working-base", &Prepared::base());
    let after = checkout(room(), "working-head", &Prepared::head());
    let base = working(&before).expect("the repository has a working tree");
    let head = working(&after).expect("the repository has a working tree");
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
    assert_follows_bytes(&base, &head);
}
