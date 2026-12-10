// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commits that a check is asked between, with `git` as the oracle:
//! a name's commit, the merge bases of two, whether the history is cut,
//! and the default branch of the remote that the history follows; and
//! where the merge bases are not git's own: a replacement or a graft,
//! which no fixed revision follows, and a cut commit whose parent the
//! history holds all the same.

use std::path::Path;

use ordy_tree_git::Repository;
use ports::{DefaultBase, Revisions, TreeError};
use ports_suite::tree::Folder;

use crate::git::{commit, git, repository, stopped_as};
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

/// The branches offered where the remote records no default branch are the nearest to `HEAD` first, as `git rev-list --count <merge base>..HEAD` counts the commits between; a branch that shares no commit with `HEAD` comes last.
///
/// Scenario: on a line of six commits of `main`, from whose third the branch `side` left with one commit of its own, `HEAD` at `main`, `refs/remotes/origin/master` is written at the fifth commit, `origin/dev` at the second and `origin/main` at `side`; the default branch is asked. Then `origin/master` is moved to an orphan commit, and it is asked again.
///
/// Expected behavior:
/// - first, `origin/master` (one commit to `HEAD`), `origin/main` (three, from the third commit) and `origin/dev` (four), each count as git gives it;
/// - with `origin/master` an orphan, `origin/main`, `origin/dev` and then `origin/master`.
#[test]
fn the_branches_offered_are_the_nearest_to_head_first() {
    let (folder, ids) = line("merged-nearest");
    let side = said(&folder, &["rev-parse", "side"]);
    let at = |branch: &str, commit: &str| {
        let _ = said(
            &folder,
            &[
                "update-ref",
                &format!("refs/remotes/origin/{branch}"),
                commit,
            ],
        );
    };
    let counted = |branch: &str| {
        let base = said(
            &folder,
            &["merge-base", &format!("origin/{branch}"), "HEAD"],
        );
        said(&folder, &["rev-list", "--count", &format!("{base}..HEAD")])
    };
    let asked = || Repository::open(folder.path()).and_then(|repository| repository.default_base());
    let absent = |branches: &[&str]| {
        Ok(DefaultBase::Absent {
            remote: "origin".to_owned(),
            branches: branches
                .iter()
                .map(|branch| format!("origin/{branch}"))
                .collect(),
        })
    };

    at("master", &ids[4]);
    at("dev", &ids[1]);
    at("main", &side);
    let counts = ["master", "main", "dev"].map(counted);
    let near = asked();
    let orphan = said(&folder, &["commit-tree", "HEAD^{tree}", "-m", "orphan"]);
    at("master", &orphan);
    let apart = asked();

    assert_eq!(counts, ["1", "3", "4"]);
    assert_eq!(near, absent(&["master", "main", "dev"]));
    assert_eq!(apart, absent(&["main", "dev", "master"]));
}

/// A branch with several merge bases with `HEAD` is as near as the nearest of them, as git counts each.
///
/// Scenario: from the first commit of `main`'s line, a commit `a1` and a line `b1` to `b3` leave; `main`, and so `HEAD`, is moved to a merge of `b3` and `a1`, `refs/remotes/origin/master` to a merge of `a1` and `b3`, whose merge bases with `HEAD` are `a1` and `b3`, and `origin/main` to a child of `b2`; the default branch is asked.
///
/// Expected behavior:
/// - git gives two merge bases of `origin/master` and `HEAD`, and counts two commits from `b3` to `HEAD`, four from `a1`, and three from `b2`, the one merge base of `origin/main`;
/// - `origin/master` (two, by its nearer merge base) comes before `origin/main` (three), as it would not by the farther.
#[test]
fn a_branch_with_several_merge_bases_is_as_near_as_the_nearest() {
    let (folder, ids) = line("merged-several");
    let made = |parents: &[&str], message: &str| {
        let mut words = vec!["commit-tree", "HEAD^{tree}", "-m", message];
        for parent in parents {
            words.extend(["-p", parent]);
        }
        said(&folder, &words)
    };
    let a1 = made(&[&ids[0]], "a1");
    let b1 = made(&[&ids[0]], "b1");
    let b2 = made(&[&b1], "b2");
    let b3 = made(&[&b2], "b3");
    let head = made(&[&b3, &a1], "head");
    let master = made(&[&a1, &b3], "master");
    let main = made(&[&b2], "main");
    for (reference, commit) in [
        ("refs/remotes/origin/master", &master),
        ("refs/remotes/origin/main", &main),
        ("refs/heads/main", &head),
    ] {
        let _ = said(&folder, &["update-ref", reference, commit]);
    }
    let counted = |base: &str| said(&folder, &["rev-list", "--count", &format!("{base}..HEAD")]);

    let bases = oracle(&folder, "origin/master", "HEAD").len();
    let counts = [&b3, &a1, &b2].map(|base| counted(base));
    let near = Repository::open(folder.path()).and_then(|repository| repository.default_base());

    assert_eq!(bases, 2);
    assert_eq!(counts, ["2", "4", "3"]);
    assert_eq!(
        near,
        Ok(DefaultBase::Absent {
            remote: "origin".to_owned(),
            branches: vec!["origin/master".to_owned(), "origin/main".to_owned()],
        })
    );
}

/// Returns a repository whose `main` records `l1.py` to `l6.py`, a commit each, and whose branch `side` left `main` at its third commit and records `s.py`, `HEAD` at `main`; with the ids of `main`'s six commits, in their order.
fn line(name: &str) -> (Folder, Vec<String>) {
    let folder = Folder::fresh(room(), name);
    repository(folder.home(), folder.path());
    let mut ids = Vec::new();
    for place in 1..=6 {
        ids.push(recorded(&folder, &format!("l{place}.py"), "x = 1\n"));
        if place == 3 {
            let _ = said(&folder, &["branch", "side"]);
        }
    }
    let _ = said(&folder, &["switch", "--quiet", "side"]);
    let _ = recorded(&folder, "s.py", "s = 1\n");
    let _ = said(&folder, &["switch", "--quiet", "main"]);
    (folder, ids)
}

/// The merge bases are read over the parents that the history records: a replacement and a graft that the repository keeps are not followed, where git's own `merge-base` follows them.
///
/// Scenario: on a line of six commits of `main`, from whose third the branch `side` left, the fifth commit is grafted onto the second by `git replace --graft`, and the merge bases of `side` and `main` are asked of the adapter and of git, with and without replacements; then the replacement is deleted, the same graft is written in `.git/info/grafts` instead, and they are asked again of the adapter and of git.
///
/// Expected behavior:
/// - the adapter gives the third commit each time, where `side` left, as git does with `--no-replace-objects`;
/// - git's own answer, following the replacement or the graft, is the second commit.
#[test]
fn a_replacement_or_a_graft_is_not_followed_and_the_merge_base_is_the_recorded_one() {
    let (folder, ids) = line("merged-grafted");
    let asked = || {
        Repository::open(folder.path())
            .and_then(|repository| repository.merge_bases("side", "main"))
    };
    let (second, third, fifth) = (&ids[1], &ids[2], &ids[4]);

    let _ = said(&folder, &["replace", "--graft", fifth, second]);
    let replaced = asked();
    let replaced_by_git = oracle(&folder, "side", "main");
    let recorded_by_git = said(
        &folder,
        &[
            "--no-replace-objects",
            "merge-base",
            "--all",
            "side",
            "main",
        ],
    );
    let _ = said(&folder, &["replace", "--delete", fifth]);
    let info = folder.path().join(".git").join("info");
    std::fs::create_dir_all(&info).unwrap();
    std::fs::write(info.join("grafts"), format!("{fifth} {second}\n")).unwrap();
    let grafted = asked();
    let grafted_by_git = oracle(&folder, "side", "main");

    assert_eq!(replaced, Ok(vec![third.clone()]));
    assert_eq!(recorded_by_git, *third);
    assert_eq!(replaced_by_git, [second.as_str()]);
    assert_eq!(grafted, Ok(vec![third.clone()]));
    assert_eq!(grafted_by_git, [second.as_str()]);
}

/// In a cut history, the walk goes on through a cut commit to its parent where the history holds that parent's commit all the same, so that the adapter finds a merge base where git finds none; the history says that it is cut.
///
/// Scenario: the branched repository holds the branch `start` at `a.py`'s commit, the parent of both `feature`'s and `main`'s last; it is cloned at a depth of one with every branch, so that each branch's last commit is cut, `start`'s among them, and `HEAD` stands at `feature`. The clone is asked whether it is cut, and for the merge bases of `origin/main` and `HEAD`, of the adapter and of git.
///
/// Expected behavior:
/// - the clone is cut;
/// - the adapter gives `a.py`'s commit, which the clone holds as `start`'s;
/// - git stops, and gives none.
#[test]
fn a_cut_commit_s_parent_that_the_history_holds_is_walked_through() {
    let folder = branched("merged-walked");
    let start = said(&folder, &["rev-parse", "feature~1"]);
    let _ = said(&folder, &["branch", "start", &start]);
    let into = folder.home().join("walked");
    let from = format!("file://{}", folder.path().display());
    let _ = git(
        folder.home(),
        folder.home(),
        &[
            "clone",
            "--quiet",
            "--depth",
            "1",
            "--no-single-branch",
            &from,
            &into.to_string_lossy(),
        ],
    );

    let repository = Repository::open(&into).expect("the clone opens");
    let found = repository.merge_bases("origin/main", "HEAD");
    let by_git = stopped_as(
        &[("HOME", folder.home().as_os_str())],
        &into,
        &["merge-base", "--all", "origin/main", "HEAD"],
    );

    assert!(repository.is_cut());
    assert_eq!(found, Ok(vec![start]));
    assert!(by_git.is_some());
}

/// A default branch that names a branch the history does not hold is none, and a branch whose settings name its remote and no branch to merge has no upstream, as git reads it.
///
/// Scenario: on the branched repository, `refs/remotes/origin/HEAD` is pointed at `origin/gone`, which the history does not hold, and the default branch is asked; then it is pointed at `origin/main`, `fork/dev` is made and `refs/remotes/fork/HEAD` pointed at it, `feature` is given the remote `fork` with no branch to merge, and it is asked; then the branch to merge is set, and it is asked once more.
///
/// Expected behavior:
/// - first, none for `origin`, offering `origin/main`;
/// - with the remote alone, `origin/main`, as `origin` is still the remote that the history follows;
/// - with the branch to merge set too, `fork/dev`.
#[test]
fn a_dangling_default_branch_is_none_and_an_upstream_needs_its_branch_to_merge() {
    let folder = branched("merged-upstream");
    let (home, path) = (folder.home(), folder.path());
    let asked = || Repository::open(path).and_then(|repository| repository.default_base());
    let found = |branch: &str| {
        Ok(DefaultBase::Found {
            name: format!("refs/remotes/{branch}"),
            shown: branch.to_owned(),
        })
    };

    points(path, home, "origin", "gone");
    let dangling = asked();
    points(path, home, "origin", "main");
    let main = said(&folder, &["rev-parse", "main"]);
    let _ = said(&folder, &["update-ref", "refs/remotes/fork/dev", &main]);
    points(path, home, "fork", "dev");
    let _ = said(&folder, &["config", "branch.feature.remote", "fork"]);
    let remote_alone = asked();
    let _ = said(
        &folder,
        &["config", "branch.feature.merge", "refs/heads/dev"],
    );
    let upstream = asked();

    assert_eq!(
        dangling,
        Ok(DefaultBase::Absent {
            remote: "origin".to_owned(),
            branches: vec!["origin/main".to_owned()],
        })
    );
    assert_eq!(remote_alone, found("origin/main"));
    assert_eq!(upstream, found("fork/dev"));
}
