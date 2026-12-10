// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a history in memory answers of its commits: each name's commit, the merge bases of two, whether it is cut, and its remote's default branch.

use super::given::files;
use crate::tree::{DefaultBase, MemoryRevisions, Revisions, TreeError};

/// Returns a history of a main branch, `c1` then `c3`, and a branch that left it at `c1`, `c2`, with `HEAD` at `c2` and `origin/main` at `c3`.
fn branched() -> MemoryRevisions {
    let one = files(&[("a.py", "")]);
    MemoryRevisions::new()
        .with("c1", one.clone())
        .with_parents("c2", one.clone(), &["c1"])
        .with_parents("c3", one, &["c1"])
        .named("HEAD", "c2")
        .named("origin/main", "c3")
}

/// A history in memory gives each name's commit, and the merge bases of two commits as git gives them.
///
/// Scenario: on a history of a main branch that moved on after a branch left it, the commits of `HEAD`, `origin/main` and `c1` are asked; then the merge bases of `origin/main` and `HEAD`, of `HEAD` and itself, and of `c2` and `c3`; then, on a criss-cross history, two merges `m1` and `m2` each of `x` and `y`, the merge bases of `m1` and `m2`; and on a history of two roots, `r1` and `r2`, theirs.
///
/// Expected behavior:
/// - `HEAD` is `c2`, `origin/main` `c3`, and `c1` itself;
/// - the merge base of the branch and the main branch is `c1`, where the branch left;
/// - a commit's merge base with itself is itself;
/// - the criss-cross history has two merge bases, `x` and `y`, in the order of their ids;
/// - two roots have none.
#[test]
fn a_history_in_memory_gives_each_name_s_commit_and_the_merge_bases_of_two() {
    let history = branched();
    let one = files(&[("a.py", "")]);
    let crossed = MemoryRevisions::new()
        .with("x", one.clone())
        .with("y", one.clone())
        .with_parents("m1", one.clone(), &["x", "y"])
        .with_parents("m2", one.clone(), &["y", "x"]);
    let apart = MemoryRevisions::new()
        .with("r1", one.clone())
        .with("r2", one);

    let commits = ["HEAD", "origin/main", "c1"].map(|name| history.commit(name));

    assert_eq!(
        commits,
        [
            Ok("c2".to_owned()),
            Ok("c3".to_owned()),
            Ok("c1".to_owned())
        ]
    );
    assert_eq!(
        history.merge_bases("origin/main", "HEAD"),
        Ok(vec!["c1".to_owned()])
    );
    assert_eq!(
        history.merge_bases("HEAD", "HEAD"),
        Ok(vec!["c2".to_owned()])
    );
    assert_eq!(history.merge_bases("c2", "c3"), Ok(vec!["c1".to_owned()]));
    assert_eq!(
        crossed.merge_bases("m1", "m2"),
        Ok(vec!["x".to_owned(), "y".to_owned()])
    );
    assert_eq!(apart.merge_bases("r1", "r2"), Ok(Vec::new()));
}

/// A name that a history in memory does not hold is refused as the history is, whole or cut, and the history says whether it is cut.
///
/// Scenario: the commit of `nope` is asked of the history, whole and then cut, and the merge bases of `nope` and `HEAD`.
///
/// Expected behavior:
/// - the whole history refuses `nope` as no revision, and says that it is not cut;
/// - the cut one refuses it as shallow, and says that it is cut;
/// - the merge bases are refused for the name.
#[test]
fn a_name_that_a_history_in_memory_does_not_hold_is_refused_as_the_history_is() {
    let (whole, cut) = (branched(), branched().cut());
    let unknown = |shallow: bool| {
        let revision = "nope".to_owned();
        if shallow {
            TreeError::Shallow { revision }
        } else {
            TreeError::NoSuchRevision { revision }
        }
    };

    let refused = (whole.commit("nope"), cut.commit("nope"));

    assert_eq!(refused, (Err(unknown(false)), Err(unknown(true))));
    assert_eq!((whole.is_cut(), cut.is_cut()), (false, true));
    assert_eq!(whole.merge_bases("nope", "HEAD"), Err(unknown(false)));
}

/// A history in memory gives its remote's default branch where it records one, and the remote's branches that a check offers where it does not.
///
/// Scenario: the default branch is asked of the history with `origin/main` as its remote's default branch; of the history with none; of one whose upstream's remote is `fork`, which holds `fork/master` and `fork/dev`; and of one that records nothing of a remote.
///
/// Expected behavior:
/// - the first gives `origin/main`, by that name;
/// - the second gives none for `origin`, offering `origin/main`, which it holds;
/// - the third gives none for `fork`, offering `fork/master` and then `fork/dev`;
/// - the last gives none for `origin`, offering nothing.
#[test]
fn a_history_in_memory_gives_its_remote_s_default_branch_where_it_records_one() {
    let one = files(&[("a.py", "")]);
    let forked = MemoryRevisions::new()
        .with("c1", one.clone())
        .named("fork/dev", "c1")
        .named("fork/master", "c1")
        .with_upstream("fork");
    let absent = |remote: &str, branches: &[&str]| {
        Ok(DefaultBase::Absent {
            remote: remote.to_owned(),
            branches: branches.iter().map(|branch| (*branch).to_owned()).collect(),
        })
    };

    let found = branched().with_default("origin/main").default_base();

    assert_eq!(
        found,
        Ok(DefaultBase::Found {
            name: "origin/main".to_owned(),
            shown: "origin/main".to_owned()
        })
    );
    assert_eq!(
        branched().default_base(),
        absent("origin", &["origin/main"])
    );
    assert_eq!(
        forked.default_base(),
        absent("fork", &["fork/master", "fork/dev"])
    );
    assert_eq!(
        MemoryRevisions::new().with("c1", one).default_base(),
        absent("origin", &[])
    );
}

/// The branches that a history in memory offers where it records no default branch are the nearest to `HEAD` first: by the fewest commits from a merge base of the branch and `HEAD` to `HEAD`; one that shares no commit with `HEAD` comes last, and branches as near as each other keep the order of the three names.
///
/// Scenario: a line of commits `c1` to `c5`, `HEAD` at `c5`, with `origin/master` at `c2`, `origin/dev` at `c4` and `origin/main` at `s1`, a child of `c3`; the default branch is asked. Then `origin/dev` is moved to an orphan commit `o1`, and it is asked again; then of a history whose `HEAD` names no commit.
///
/// Expected behavior:
/// - first, `origin/dev` (one commit to `HEAD`), `origin/main` (two, from `c3`) and `origin/master` (three);
/// - with `origin/dev` an orphan, `origin/main`, `origin/master` and then `origin/dev`;
/// - with no `HEAD`, the three in the order of their names.
#[test]
fn a_history_in_memory_offers_the_branches_nearest_to_head_first() {
    let one = files(&[("a.py", "")]);
    let mut line = MemoryRevisions::new().with("c1", one.clone());
    for (commit, parent) in [
        ("c2", "c1"),
        ("c3", "c2"),
        ("c4", "c3"),
        ("c5", "c4"),
        ("s1", "c3"),
    ] {
        line = line.with_parents(commit, one.clone(), &[parent]);
    }
    let line = line
        .with("o1", one)
        .named("origin/master", "c2")
        .named("origin/main", "s1");
    let headed = line.clone().named("HEAD", "c5");
    let offered = |history: &MemoryRevisions| match history.default_base() {
        Ok(DefaultBase::Absent { branches, .. }) => branches,
        other => panic!("no default branch is recorded, and {other:?} was given"),
    };

    let near = offered(&headed.clone().named("origin/dev", "c4"));
    let orphan = offered(&headed.named("origin/dev", "o1"));
    let headless = offered(&line.named("origin/dev", "c4"));

    assert_eq!(near, ["origin/dev", "origin/main", "origin/master"]);
    assert_eq!(orphan, ["origin/main", "origin/master", "origin/dev"]);
    assert_eq!(headless, ["origin/main", "origin/master", "origin/dev"]);
}

/// A branch with several merge bases with `HEAD` is as near as the nearest of them.
///
/// Scenario: from `c1`, a commit `a1` and a line `b1` to `b3` leave; `HEAD` is at `m1`, a merge of `b3` and `a1`; `origin/master` at `x1`, a merge of `a1` and `b3`, whose merge bases with `HEAD` are `a1` and `b3`; and `origin/main` at `y1`, a child of `b2`. The default branch is asked.
///
/// Expected behavior:
/// - `origin/master` and `HEAD` have two merge bases, two commits from `b3` to `HEAD` and four from `a1`; `origin/main` has one, `b2`, three commits from `HEAD`;
/// - `origin/master` comes before `origin/main`, as it would not by its farther merge base.
#[test]
fn a_branch_with_several_merge_bases_is_as_near_as_the_nearest() {
    let one = files(&[("a.py", "")]);
    let mut history = MemoryRevisions::new().with("c1", one.clone());
    for (commit, parents) in [
        ("a1", &["c1"][..]),
        ("b1", &["c1"]),
        ("b2", &["b1"]),
        ("b3", &["b2"]),
        ("m1", &["b3", "a1"]),
        ("x1", &["a1", "b3"]),
        ("y1", &["b2"]),
    ] {
        history = history.with_parents(commit, one.clone(), parents);
    }
    let history = history
        .named("HEAD", "m1")
        .named("origin/master", "x1")
        .named("origin/main", "y1");

    let bases = history.merge_bases("origin/master", "HEAD");
    let offered = history.default_base();

    assert_eq!(bases, Ok(vec!["a1".to_owned(), "b3".to_owned()]));
    assert_eq!(
        offered,
        Ok(DefaultBase::Absent {
            remote: "origin".to_owned(),
            branches: vec!["origin/master".to_owned(), "origin/main".to_owned()],
        })
    );
}
