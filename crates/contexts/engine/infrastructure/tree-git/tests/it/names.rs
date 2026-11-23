// SPDX-License-Identifier: MIT OR Apache-2.0
//! The names that a working tree lists: the bytes by which the disk's
//! folders list them, each once, whatever other spelling the repository
//! holds to be the same name.

use ports::{Tree as _, TreeError, TreePath};
use ports_suite::tree::{Prepared, assert_holds};

use crate::git::{add, checkout, git, states};
use crate::room::{room, working};

/// The name `café.log` with its last letter composed, as one character.
const COMPOSED: &str = "caf\u{e9}.log";

/// The same name with its last letter decomposed, as `e` and an accent.
const DECOMPOSED: &str = "cafe\u{301}.log";

/// A tracked file renamed only by the case of its name is listed under the name on disk.
///
/// Scenario: a repository states that it ignores case, as git sets one up on a disk that folds case, and records `Mod.py` and `pkg/Inner.py`. Then `Mod.py` is renamed on disk to `mod.py` and the folder `pkg` to `PKG`, and nothing more is recorded.
///
/// Expected behavior:
/// - the tree holds `mod.py` and `PKG/Inner.py` and nothing else, each a file with the bytes that were recorded;
/// - the bytes of `Mod.py`, the name that git's index holds, are refused as no such file.
#[test]
fn a_tracked_file_renamed_only_by_case_is_listed_under_the_name_on_disk() {
    let recorded = Prepared::new()
        .file("Mod.py", "top = True\n")
        .file("pkg/Inner.py", "inner = True\n");
    let folder = checkout(room(), "names-case", &recorded);
    let top = folder.path();
    states(top, "[core]\n\tignorecase = true\n");
    std::fs::rename(top.join("Mod.py"), top.join("mod.py")).expect("the file is renamed");
    std::fs::rename(top.join("pkg"), top.join("PKG")).expect("the folder is renamed");

    let tree = working(&folder).expect("the repository has a working tree");

    let on_disk = Prepared::new()
        .file("mod.py", "top = True\n")
        .file("PKG/Inner.py", "inner = True\n");
    assert_holds(&tree, &on_disk);
    let as_recorded = TreePath::new("Mod.py").expect("the path is a path");
    assert_eq!(
        tree.bytes(&as_recorded),
        Err(TreeError::NoSuchFile {
            path: as_recorded.clone()
        })
    );
}

/// A tracked file whose name on disk is the other normal form of the recorded one is listed under the name on disk.
///
/// Scenario: a repository states that it precomposes names, as git sets one up on a disk that decomposes them, and records a `.gitignore` that names `*.log` and, by force, `café.log` under its composed name. Then the file is removed and written with the same bytes under its decomposed name: to git it is the tracked file still, and the ignore rule does not hide it.
///
/// Expected behavior:
/// - the tree holds `.gitignore` and the file under its decomposed name, with the recorded bytes, and nothing else;
/// - the bytes of the composed name, which git's index holds, are refused as no such file.
#[test]
fn a_tracked_file_under_the_other_normal_form_is_listed_under_the_name_on_disk() {
    let folder = checkout(
        room(),
        "names-normal-form",
        &Prepared::new().file(".gitignore", "*.log\n"),
    );
    let (home, top) = (folder.home(), folder.path());
    states(top, "[core]\n\tprecomposeunicode = true\n");
    add(home, &Prepared::new().file(COMPOSED, "kept\n"), top);
    let _ = git(home, top, &["add", "--force", COMPOSED]);
    std::fs::remove_file(top.join(COMPOSED)).expect("the file is removed");
    add(home, &Prepared::new().file(DECOMPOSED, "kept\n"), top);

    let tree = working(&folder).expect("the repository has a working tree");

    let on_disk = Prepared::new()
        .file(".gitignore", "*.log\n")
        .file(DECOMPOSED, "kept\n");
    assert_holds(&tree, &on_disk);
    let as_recorded = TreePath::new(COMPOSED).expect("the path is a path");
    assert_eq!(
        tree.bytes(&as_recorded),
        Err(TreeError::NoSuchFile {
            path: as_recorded.clone()
        })
    );
}

/// An untracked file with a decomposed name is listed under the bytes on disk, and read by them.
///
/// Scenario: a repository that states that it precomposes names records one file; then `nouveau/cafe.py` is made, unrecorded, its folder and its own name each spelled with a decomposed letter.
///
/// Expected behavior:
/// - the tree holds the recorded file and the unrecorded one under its decomposed bytes, and the bytes and the token of each path that it lists are given.
#[test]
fn an_untracked_file_with_a_decomposed_name_is_listed_under_the_bytes_on_disk() {
    let recorded = Prepared::new().file("a.py", "a = 1\n");
    let folder = checkout(room(), "names-untracked", &recorded);
    states(folder.path(), "[core]\n\tprecomposeunicode = true\n");
    let unrecorded = "re\u{301}pertoire/cafe\u{301}.py";
    add(
        folder.home(),
        &Prepared::new().file(unrecorded, "new = True\n"),
        folder.path(),
    );

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &recorded.file(unrecorded, "new = True\n"));
}

/// A rule that names a file by its composed name ignores the file under its decomposed name, where the repository precomposes names.
///
/// Scenario: a repository states that it precomposes names, as git sets one up on a disk that decomposes them, and records a `.gitignore` that names `café.log` under its composed name. Then the file is made, unrecorded, under its decomposed name, beside `plain.log`.
///
/// Expected behavior:
/// - the tree holds `.gitignore` and `plain.log` and nothing else: the rule is asked with the name as the repository holds it, as git asks it there.
#[test]
fn a_rule_by_a_composed_name_ignores_the_file_under_its_decomposed_name() {
    let rule = format!("{COMPOSED}\n");
    let recorded = Prepared::new().file(".gitignore", &rule);
    let folder = checkout(room(), "names-rule", &recorded);
    states(folder.path(), "[core]\n\tprecomposeunicode = true\n");
    let unrecorded = Prepared::new()
        .file(DECOMPOSED, "noise\n")
        .file("plain.log", "kept\n");
    add(folder.home(), &unrecorded, folder.path());

    let tree = working(&folder).expect("the repository has a working tree");

    assert_holds(&tree, &recorded.file("plain.log", "kept\n"));
}

/// A tracked file renamed only by case stays the index's own, whatever rule names its new spelling.
///
/// Scenario: a repository that states that it ignores case records `README.md`; then the file is renamed on disk to `readme.md`, and a `.gitignore` that names `readme.md` is made, unrecorded.
///
/// Expected behavior:
/// - the tree holds `.gitignore` and `readme.md`, with the recorded bytes: the file is the tracked one under its name on disk, and no rule hides a tracked file.
#[test]
fn a_tracked_file_renamed_only_by_case_stays_the_index_s_own_whatever_rule_names_it() {
    let recorded = Prepared::new().file("README.md", "read me\n");
    let folder = checkout(room(), "names-case-rule", &recorded);
    let top = folder.path();
    states(top, "[core]\n\tignorecase = true\n");
    std::fs::rename(top.join("README.md"), top.join("readme.md")).expect("the file is renamed");
    add(
        folder.home(),
        &Prepared::new().file(".gitignore", "readme.md\n"),
        top,
    );

    let tree = working(&folder).expect("the repository has a working tree");

    let on_disk = Prepared::new()
        .file(".gitignore", "readme.md\n")
        .file("readme.md", "read me\n");
    assert_holds(&tree, &on_disk);
}

/// A tracked file with capital letters that became a folder is gone, and what stands beneath it is listed, where the repository ignores case.
///
/// Scenario: a repository that states that it ignores case records `Pkg/Kept.py` and `a.py`; then `Pkg/Kept.py` is removed, and a folder is made in its place that holds `inner.py`, unrecorded.
///
/// Expected behavior:
/// - the tree holds `a.py` and `Pkg/Kept.py/inner.py`, and nothing else.
#[test]
fn a_tracked_file_with_capital_letters_that_became_a_folder_is_gone_and_what_is_beneath_is_listed()
{
    let recorded = Prepared::new()
        .file("Pkg/Kept.py", "kept = 1\n")
        .file("a.py", "a = 1\n");
    let folder = checkout(room(), "names-case-folder", &recorded);
    let top = folder.path();
    states(top, "[core]\n\tignorecase = true\n");
    std::fs::remove_file(top.join("Pkg/Kept.py")).expect("the file is removed");
    let beneath = Prepared::new().file("Pkg/Kept.py/inner.py", "inner = 1\n");
    add(folder.home(), &beneath, top);

    let tree = working(&folder).expect("the repository has a working tree");

    let on_disk = Prepared::new()
        .file("a.py", "a = 1\n")
        .file("Pkg/Kept.py/inner.py", "inner = 1\n");
    assert_holds(&tree, &on_disk);
}
