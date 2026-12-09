// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commits that a check is asked between, with `git` as the oracle:
//! a name's commit, the merge bases of two, whether the history is cut,
//! and the default branch of the remote that the history follows.

use std::path::Path;

use ordy_tree_git::Repository;
use ports::{DefaultBase, Revisions, TreeError};
use ports_suite::tree::Folder;

use crate::git::{commit, git, repository};
use crate::room::room;

/// Returns what `git` writes for `words` in `folder`, as one trimmed line.
fn said(folder: &Folder, words: &[&str]) -> String {
    let out = git(folder.home(), folder.path(), words);
    String::from_utf8_lossy(&out).trim().to_owned()
}

/// Returns the merge bases that `git merge-base --all` gives for `one` and `other` in `folder`, in the order of their ids.
fn oracle(folder: &Folder, one: &str, other: &str) -> Vec<String> {
    let mut bases: Vec<String> = said(folder, &["merge-base", "--all", one, other])
        .lines()
        .map(str::to_owned)
        .collect();
    bases.sort_unstable();
    bases
}

/// Writes `file` with `text` in `folder`, and records the folder as one revision.
#[expect(
    clippy::expect_used,
    reason = "what prepares a test fails as an assertion does, by a panic: only tests call it"
)]
fn recorded(folder: &Folder, file: &str, text: &str) -> String {
    std::fs::write(folder.path().join(file), text).expect("the file is written");
    commit(folder.home(), folder.path(), file)
}

/// Returns a repository whose `main` moved on after the branch `feature` left it: `main` records `a.py` then `b.py`, and `feature`, from `a.py`, records `c.py`; `HEAD` stands at `feature`, and `refs/remotes/origin/main` at `main`.
fn branched(name: &str) -> Folder {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    let _ = recorded(&folder, "a.py", "a = 1\n");
    let _ = said(&folder, &["switch", "--quiet", "--create", "feature"]);
    let _ = recorded(&folder, "c.py", "c = 1\n");
    let _ = said(&folder, &["switch", "--quiet", "main"]);
    let main = recorded(&folder, "b.py", "b = 1\n");
    let _ = said(&folder, &["switch", "--quiet", "feature"]);
    let _ = said(&folder, &["update-ref", "refs/remotes/origin/main", &main]);
    folder
}

/// The adapter gives each name's commit and the merge bases of two commits as `git merge-base --all` does, several among them.
///
/// Scenario: on a repository whose `main` moved on after `feature` left it, the commits of `HEAD` and `origin/main` are asked, and the merge bases of `origin/main` and `HEAD` and of `HEAD` and itself; then `main` and `feature` are each merged into the other at once, twice over, making a criss-cross, and the merge bases of the two merges are asked; and the commit of `nope` is asked.
///
/// Expected behavior:
/// - each name's commit is the id that `git rev-parse` gives;
/// - each set of merge bases is the one that `git merge-base --all` gives, in the order of the ids: the commit where `feature` left, the head itself, and the criss-cross's two;
/// - `nope` is refused as no revision, in a history that is whole and says so.
#[test]
fn the_adapter_gives_each_name_s_commit_and_the_merge_bases_that_git_gives() {
    let folder = branched("merged-bases");
    let opened = || Repository::open(folder.path()).expect("the repository opens");

    let commits = ["HEAD", "origin/main"].map(|name| opened().commit(name));
    let left = opened().merge_bases("origin/main", "HEAD");
    let itself = opened().merge_bases("HEAD", "HEAD");

    assert_eq!(
        commits,
        ["HEAD", "origin/main"].map(|name| Ok(said(&folder, &["rev-parse", name])))
    );
    assert_eq!(left, Ok(oracle(&folder, "origin/main", "HEAD")));
    assert_eq!(left.as_ref().map(Vec::len), Ok(1));
    assert_eq!(itself, Ok(vec![said(&folder, &["rev-parse", "HEAD"])]));
    let (feature, main) = (
        said(&folder, &["rev-parse", "feature"]),
        said(&folder, &["rev-parse", "main"]),
    );
    let tree = said(&folder, &["rev-parse", "HEAD^{tree}"]);
    let merge = |one: &str, other: &str| {
        said(
            &folder,
            &["commit-tree", &tree, "-p", one, "-p", other, "-m", "merged"],
        )
    };
    let (m1, m2) = (merge(&feature, &main), merge(&main, &feature));
    let crossed = opened().merge_bases(&m1, &m2);
    assert_eq!(crossed, Ok(oracle(&folder, &m1, &m2)));
    assert_eq!(crossed.as_ref().map(Vec::len), Ok(2));
    let nope = Err(TreeError::NoSuchRevision {
        revision: "nope".to_owned(),
    });
    assert_eq!((opened().commit("nope"), opened().is_cut()), (nope, false));
}

/// A shallow clone says that it is cut, and finds no merge base where its two commits meet only before the cut.
///
/// Scenario: the branched repository is cloned through the protocol of files at a depth of one, of `feature` alone, and then `main` is fetched into `refs/remotes/origin/main` at a depth of one; the clone is asked whether it is cut, and for the merge bases of `origin/main` and `HEAD`.
///
/// Expected behavior:
/// - the clone is cut;
/// - it gives no merge base, and no refusal: the cut ends the walk.
#[test]
fn a_shallow_clone_is_cut_and_finds_no_merge_base_before_the_cut() {
    let folder = branched("merged-cut");
    let into = folder.home().join("cut");
    let from = format!("file://{}", folder.path().display());
    let _ = git(
        folder.home(),
        folder.home(),
        &[
            "clone",
            "--quiet",
            "--depth",
            "1",
            "--branch",
            "feature",
            &from,
            &into.to_string_lossy(),
        ],
    );
    let _ = git(
        folder.home(),
        &into,
        &[
            "fetch",
            "--quiet",
            "--depth",
            "1",
            "origin",
            "main:refs/remotes/origin/main",
        ],
    );

    let repository = Repository::open(&into).expect("the clone opens");

    assert!(repository.is_cut());
    assert_eq!(
        repository.merge_bases("origin/main", "HEAD"),
        Ok(Vec::new())
    );
}

/// Writes `refs/remotes/<remote>/HEAD` in `folder` as pointing at the branch `branch` of `remote`, as `git clone` writes it.
fn points(folder: &Path, home: &Path, remote: &str, branch: &str) {
    let _ = git(
        home,
        folder,
        &[
            "symbolic-ref",
            &format!("refs/remotes/{remote}/HEAD"),
            &format!("refs/remotes/{remote}/{branch}"),
        ],
    );
}

/// The adapter gives the default branch of the remote that the history follows: the upstream's remote where the branch has one, else `origin`, by what its `HEAD` names; and, where that is absent, the remote's branches that a check offers.
///
/// Scenario: on the branched repository, which holds `origin/main` and no `refs/remotes/origin/HEAD`, the default branch is asked; then `refs/remotes/origin/HEAD` is pointed at `origin/main` and it is asked again; then `feature` is given an upstream on the remote `fork`, which holds `fork/dev` and `fork/master`, and it is asked; then `refs/remotes/fork/HEAD` is pointed at `fork/dev` and it is asked once more.
///
/// Expected behavior:
/// - first, none for `origin`, offering `origin/main`;
/// - then `origin/main`, by its whole name;
/// - with the upstream on `fork`, none for `fork`, offering `fork/master` then `fork/dev`, as `origin`'s default is not looked at;
/// - then `fork/dev`.
#[test]
fn the_adapter_gives_the_default_branch_of_the_remote_that_the_history_follows() {
    let folder = branched("merged-default");
    let (home, path) = (folder.home(), folder.path());
    let asked = || Repository::open(path).and_then(|repository| repository.default_base());
    let absent = |remote: &str, branches: &[&str]| {
        Ok(DefaultBase::Absent {
            remote: remote.to_owned(),
            branches: branches.iter().map(|branch| (*branch).to_owned()).collect(),
        })
    };
    let found = |branch: &str| {
        Ok(DefaultBase::Found {
            name: format!("refs/remotes/{branch}"),
            shown: branch.to_owned(),
        })
    };

    let before = asked();
    points(path, home, "origin", "main");
    let after = asked();
    let main = said(&folder, &["rev-parse", "main"]);
    for branch in ["dev", "master"] {
        let _ = said(
            &folder,
            &["update-ref", &format!("refs/remotes/fork/{branch}"), &main],
        );
    }
    let _ = said(&folder, &["config", "branch.feature.remote", "fork"]);
    let _ = said(
        &folder,
        &["config", "branch.feature.merge", "refs/heads/dev"],
    );
    let forked = asked();
    points(path, home, "fork", "dev");
    let fork_found = asked();

    assert_eq!(before, absent("origin", &["origin/main"]));
    assert_eq!(after, found("origin/main"));
    assert_eq!(forked, absent("fork", &["fork/master", "fork/dev"]));
    assert_eq!(fork_found, found("fork/dev"));
}
