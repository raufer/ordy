// SPDX-License-Identifier: MIT OR Apache-2.0
//! A folder's names, and what stands at them, changed after a memory was
//! kept: each moves the folder's stamp, so the folder is read again.

use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use ports_suite::tree::Folder;

use super::given::{LATER, Outcome, kept, next, outcome, shape};
use crate::git::{checkout, nested, states};
use crate::room::room;

/// A change made to a tree's folders.
type Change = fn(&Path, &Path) -> std::io::Result<()>;

/// Returns, for a fresh checkout of `shape` named `name` whose memory is
/// kept and which `change` then changes in its folder, with its home
/// beside it, whether the tree given the memory lists as a tree given none
/// and as git, and whether it keeps a memory anew.
fn after(name: &str, change: Change) -> Option<Outcome> {
    let folder: Folder = checkout(room(), name, &shape());
    let memory = kept(&folder, LATER)?;
    change(folder.path(), folder.home()).ok()?;
    outcome(&folder, &memory, LATER).ok()
}

/// A file's name added, removed or renamed in a folder after a memory was kept is listed as a tree given no memory lists it.
///
/// Scenario: on fresh checkouts of the shape, each with its memory kept: nothing is changed; `pkg/new.py` is added; `pkg/a.py` is removed; it is renamed `pkg/c.py`; and it is renamed `pkg/A.py`, in another case, in a repository that then states that it ignores case, as git sets one up on a disk that folds case. Each tree is then given the memory.
///
/// Expected behavior:
/// - unchanged, the tree lists as a tree given none and as git, and keeps no memory anew;
/// - after each change, the tree lists as a tree given none, which lists as git does but for the rename in another case, where the crate lists the name on disk, and keeps a memory anew.
#[test]
fn a_name_added_removed_or_renamed_is_listed_as_a_tree_given_no_memory_lists_it() {
    let cases: [(&str, Change); 4] = [
        ("added", |top, _| {
            std::fs::write(top.join("pkg/new.py"), "new = 1\n")
        }),
        ("removed", |top, _| {
            std::fs::remove_file(top.join("pkg/a.py"))
        }),
        ("renamed", |top, _| {
            std::fs::rename(top.join("pkg/a.py"), top.join("pkg/c.py"))
        }),
        ("cased", |top, _| {
            states(top, "[core]\n\tignorecase = true\n");
            std::fs::rename(top.join("pkg/a.py"), top.join("pkg/A.py"))
        }),
    ];

    let still = after("memory-names-unchanged", |_, _| Ok(()));
    let outcomes: Vec<(&str, Option<Outcome>)> = cases
        .iter()
        .map(|(name, change)| (*name, after(&format!("memory-names-{name}"), *change)))
        .collect();

    assert_eq!(
        still,
        Some(Outcome {
            as_fresh: true,
            as_git: true,
            kept: false,
        })
    );
    for (name, outcome) in outcomes {
        assert_eq!(
            outcome,
            Some(Outcome {
                as_fresh: true,
                as_git: name != "cased",
                kept: true,
            }),
            "{name}"
        );
    }
}

/// A folder or a link added in a folder after a memory was kept, or a name added beneath it, is listed as a tree given no memory lists it.
///
/// Scenario: on fresh checkouts of the shape, each with its memory kept: a folder `pkg/fresh` with a file is added; a link `pkg/k` to `sub` is added; and `pkg/sub/new.py` is added, beneath a folder whose own names do not change. Each tree is then given the memory.
///
/// Expected behavior:
/// - after each change, the tree lists as a tree given none and as git, and keeps a memory anew.
#[test]
fn a_folder_or_a_link_added_or_a_name_added_beneath_is_listed_as_a_tree_given_no_memory_lists_it() {
    let cases: [(&str, Change); 3] = [
        ("folder", |top, _| {
            std::fs::create_dir(top.join("pkg/fresh"))?;
            std::fs::write(top.join("pkg/fresh/x.py"), "x = 1\n")
        }),
        ("link", |top, _| symlink("sub", top.join("pkg/k"))),
        ("below", |top, _| {
            std::fs::write(top.join("pkg/sub/new.py"), "new = 1\n")
        }),
    ];

    let outcomes: Vec<(&str, Option<Outcome>)> = cases
        .iter()
        .map(|(name, change)| (*name, after(&format!("memory-names-{name}"), *change)))
        .collect();

    for (name, outcome) in outcomes {
        assert_eq!(
            outcome,
            Some(Outcome {
                as_fresh: true,
                as_git: true,
                kept: true,
            }),
            "{name}"
        );
    }
}

/// What stands at a name replaced after a memory was kept is listed as a tree given no memory lists it.
///
/// Scenario: on fresh checkouts of the shape, each with its memory kept: the file `pkg/a.py` is made a link; it is made a folder holding a file; the folder `pkg/sub` is made a link to `../docs`; the link `pkg/l` is made again to another target; the folder `pkg/sub` is replaced by another folder of the same name; and a name is added to `pkg/sub` whose time of change is then set back to the one it had. Each tree is then given the memory.
///
/// Expected behavior:
/// - after each change, the tree lists as a tree given none, which lists as git does but where a tracked file was made a folder, and keeps a memory anew.
#[test]
fn what_stands_at_a_name_replaced_is_listed_as_a_tree_given_no_memory_lists_it() {
    let cases: [(&str, Change); 6] = [
        ("file-to-link", |top, _| {
            std::fs::remove_file(top.join("pkg/a.py"))?;
            symlink("sub/b.py", top.join("pkg/a.py"))
        }),
        ("file-to-folder", |top, _| {
            std::fs::remove_file(top.join("pkg/a.py"))?;
            std::fs::create_dir(top.join("pkg/a.py"))?;
            std::fs::write(top.join("pkg/a.py/x.py"), "x = 1\n")
        }),
        ("folder-to-link", |top, _| {
            std::fs::remove_dir_all(top.join("pkg/sub"))?;
            symlink("../docs", top.join("pkg/sub"))
        }),
        ("target", |top, _| {
            std::fs::remove_file(top.join("pkg/l"))?;
            symlink("sub/b.py", top.join("pkg/l"))
        }),
        ("folder-replaced", |top, _| {
            std::fs::create_dir(top.join("pkg/other"))?;
            std::fs::write(top.join("pkg/other/y.py"), "y = 1\n")?;
            std::fs::remove_dir_all(top.join("pkg/sub"))?;
            std::fs::rename(top.join("pkg/other"), top.join("pkg/sub"))
        }),
        ("time-set-back", |top, home| {
            let note = home.join("the folder's time");
            let sub = top.join("pkg/sub");
            let touched = |from: &Path, to: &Path| {
                Command::new("touch")
                    .arg("-r")
                    .arg(from)
                    .arg(to)
                    .status()
                    .map(|_| ())
            };
            std::fs::write(&note, "")?;
            touched(&sub, &note)?;
            std::fs::write(sub.join("new.py"), "new = 1\n")?;
            touched(&note, &sub)
        }),
    ];

    let outcomes: Vec<(&str, Option<Outcome>)> = cases
        .iter()
        .map(|(name, change)| (*name, after(&format!("memory-stands-{name}"), *change)))
        .collect();

    for (name, outcome) in outcomes {
        assert_eq!(
            outcome,
            Some(Outcome {
                as_fresh: true,
                as_git: name != "file-to-folder",
                kept: true,
            }),
            "{name}"
        );
    }
}

/// What stands at a name replaced is listed as a tree given no memory lists it at the run after the change too.
///
/// Scenario: on fresh checkouts of the shape, each with its memory kept: the folder `pkg/sub` is made a link to a folder `pkg/other` that holds `b.py`, the name of the file that the index holds beneath it; and the file `pkg/a.py` is made a nested repository, whose name as a folder a rule of `.gitignore` then ignores. Each tree is given the memory and keeps one anew, and the tree of the next run is given that one, which takes `pkg` from it.
///
/// Expected behavior:
/// - at the next run, the tree lists as a tree given none, which lists as git does but beneath the folder made a link, where git still lists the tracked `pkg/sub/b.py` that the link's target holds, and keeps no memory anew.
#[test]
fn what_stands_at_a_name_replaced_is_listed_as_a_tree_given_no_memory_lists_it_at_the_next_run() {
    let cases: [(&str, Change); 2] = [
        ("folder-to-link", |top, _| {
            std::fs::create_dir(top.join("pkg/other"))?;
            std::fs::write(top.join("pkg/other/b.py"), "b = 2\n")?;
            std::fs::remove_dir_all(top.join("pkg/sub"))?;
            symlink("other", top.join("pkg/sub"))
        }),
        ("file-to-nested", |top, home| {
            std::fs::remove_file(top.join("pkg/a.py"))?;
            std::fs::create_dir(top.join("pkg/a.py"))?;
            std::fs::write(top.join("pkg/a.py/x.py"), "x = 1\n")?;
            nested(home, &top.join("pkg/a.py"));
            std::fs::write(top.join(".gitignore"), "*.log\na.py/\n")
        }),
    ];

    let outcomes: Vec<(&str, Option<Outcome>)> = cases
        .iter()
        .map(|(name, change)| {
            let folder: Folder = checkout(room(), &format!("memory-next-{name}"), &shape());
            let outcome = kept(&folder, LATER).and_then(|memory| {
                change(folder.path(), folder.home()).ok()?;
                next(&folder, &memory, LATER).ok().flatten()
            });
            (*name, outcome)
        })
        .collect();

    for (name, outcome) in outcomes {
        assert_eq!(
            outcome,
            Some(Outcome {
                as_fresh: true,
                as_git: name != "folder-to-link",
                kept: false,
            }),
            "{name}"
        );
    }
}
