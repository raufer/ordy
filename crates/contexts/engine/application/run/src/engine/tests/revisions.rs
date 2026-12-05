// SPDX-License-Identifier: MIT OR Apache-2.0
//! A profile of a fixed revision of the repository at the folder asked: the revision's own files, named by the history's id; the refusals of a name that its history does not hold; and the graph that a run of another revision with the same files kept, taken by the id of the files.

use ports::{MemoryCaches, MemoryFolders, MemoryRevisions, MemoryTree, Revision, TreePath};

use super::kept_graph::{FILES, here, parser, projects};
use crate::build::Threads;
use crate::engine::{Asked, Building, Engine, Outside, Unanswered};
use crate::profile::Profile;

/// Returns the tree of `files` at the revision `id`, whose files a history holds under `held`, standing at the place `here`.
fn at(id: &str, held: &str, files: &[(&str, &str)]) -> MemoryTree {
    let mut tree = MemoryTree::new(Revision::Fixed(id.to_owned()));
    for (path, bytes) in files {
        tree = tree
            .with_file(TreePath::new(*path).unwrap(), *bytes)
            .unwrap();
    }
    tree.standing_at(here()).holding_files_as(held)
}

/// Returns `FILES` with `src/shop/price.py` importing `shop.cart`, which closes a cycle of two files.
fn cyclic() -> Vec<(&'static str, &'static str)> {
    FILES
        .iter()
        .map(|(path, bytes)| match *path {
            "src/shop/price.py" => (*path, "import shop.cart\n"),
            _ => (*path, *bytes),
        })
        .collect()
}

/// Returns the engine over `shop`, a working tree of `README.md` alone, whose history is `history`, and `same`, a working tree of `FILES`, with `caches`.
fn engine(
    history: MemoryRevisions,
    caches: MemoryCaches,
) -> Building<MemoryFolders, ports::MemoryParser, ports::MemoryProjects, MemoryCaches> {
    let alone = MemoryTree::new(Revision::Working)
        .with_file(TreePath::new("README.md").unwrap(), "# shop\n")
        .unwrap();
    let mut same = MemoryTree::new(Revision::Working);
    for (path, bytes) in FILES {
        same = same.with_file(TreePath::new(path).unwrap(), bytes).unwrap();
    }
    Building::new(Outside {
        trees: MemoryFolders::new()
            .with("shop", alone)
            .with("same", same)
            .with_history("shop", history),
        parser: parser(),
        projects: projects(),
        caches,
        threads: Threads::ONE,
    })
}

/// Returns the parts of `profile` that its files decide: all but its revision.
fn of_the_files(profile: &Profile) -> String {
    format!(
        "{:?}",
        (
            profile.files(),
            profile.roots(),
            profile.imports(),
            profile.cycles(),
            profile.possible()
        )
    )
}

/// A profile at a revision reads that revision's files and names it by the history's id, and a name that the history does not hold is refused as the history says.
///
/// Scenario: the folder `shop` holds a working tree of `README.md` alone, and a history whose revision `v1`, of id `c1`, holds `FILES`; beside it, `same` is a working tree of `FILES`. The profile of `shop` is asked at `v1`, at `nope`, and at `nope` of the same history cut; the profile of `same` is asked as it stands, and at `v1`.
///
/// Expected behavior:
/// - the profile at `v1` names the fixed revision `c1`;
/// - all else that it holds is what the profile of `same`, the same files as they stand, holds;
/// - `nope` is refused as no such revision, and in the cut history as a history that is cut, each with the folder and the name asked;
/// - `same` at `v1`, a folder whose tree no history holds, is refused as no repository.
#[test]
fn a_profile_at_a_revision_reads_its_files_and_a_name_that_names_nothing_is_refused() {
    let history = MemoryRevisions::new().with("v1", at("c1", "t1", &FILES));
    let whole = engine(history.clone(), MemoryCaches::new());
    let cut = engine(history.cut(), MemoryCaches::new());

    let profile = whole.profile(&Asked::at("shop").at_revision("v1"));
    let standing = whole.profile(&Asked::at("same"));
    let nope = whole.profile(&Asked::at("shop").at_revision("nope"));
    let before_the_cut = cut.profile(&Asked::at("shop").at_revision("nope"));
    let no_history = whole.profile(&Asked::at("same").at_revision("v1"));

    let (profile, standing) = (profile.unwrap(), standing.unwrap());
    assert_eq!(profile.revision(), &Revision::Fixed("c1".to_owned()));
    assert_eq!(of_the_files(&profile), of_the_files(&standing));
    let named = |folder: &str| (folder.to_owned(), "nope".to_owned());
    let (folder, revision) = named("shop");
    assert_eq!(nope, Err(Unanswered::NoSuchRevision { folder, revision }));
    let (folder, revision) = named("shop");
    assert_eq!(
        before_the_cut,
        Err(Unanswered::ShallowHistory { folder, revision })
    );
    assert!(
        matches!(no_history, Err(Unanswered::NoRepository { .. })),
        "{no_history:?}"
    );
}

/// A revision whose files a history holds under an id that a run kept a graph for is answered from that graph, and one under another id from its own files.
///
/// Scenario: the history of `shop` holds `v1`, of id `c1`, with `FILES` under the id `t1`; `v2`, of id `c2`, said to hold its files under `t1` too, though its `price.py` closes a cycle; and `v3`, of id `c3`, with those same files under `t3`. With one cache, the profile is asked at `v1`, then at `v2` and at `v3`; and at `v2` with a cache that holds nothing.
///
/// Expected behavior:
/// - the profile at `v1` holds no cycle;
/// - the profile at `v2` with the cache names `c2`, and holds no cycle: the graph kept for `t1` is taken, and no file of `v2` is read;
/// - the profile at `v2` with no cache holds the one cycle, as its own files say;
/// - the profile at `v3`, under an id that no run kept, holds the one cycle too.
#[test]
fn a_revision_whose_files_were_kept_under_their_id_is_answered_from_that_graph() {
    let history = MemoryRevisions::new()
        .with("v1", at("c1", "t1", &FILES))
        .with("v2", at("c2", "t1", &cyclic()))
        .with("v3", at("c3", "t3", &cyclic()));
    let caches = MemoryCaches::new();
    let kept = engine(history.clone(), caches.clone());
    let asked = |name: &str| Asked::at("shop").at_revision(name);

    let first = kept.profile(&asked("v1")).unwrap();
    let taken = kept.profile(&asked("v2")).unwrap();
    let own = kept.profile(&asked("v3")).unwrap();
    let fresh = engine(history, MemoryCaches::new())
        .profile(&asked("v2"))
        .unwrap();

    assert_eq!(first.cycles().len(), 0);
    assert_eq!(taken.revision(), &Revision::Fixed("c2".to_owned()));
    assert_eq!(taken.cycles().len(), 0);
    assert_eq!(fresh.cycles().len(), 1);
    assert_eq!(own.cycles().len(), 1);
}
