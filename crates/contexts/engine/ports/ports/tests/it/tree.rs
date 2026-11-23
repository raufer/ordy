// SPDX-License-Identifier: MIT OR Apache-2.0
//! The in-memory form of a tree, and of the revisions that give one, held
//! to the suite of the tree.

use importa_ports::{MemoryRevisions, MemoryTree, Revision, Revisions, Tree, TreeError};
use ports_suite::tree::{
    Prepared, assert_follows_bytes, assert_holds, assert_knows_no, assert_refuses, assert_tells,
};

/// Returns the in-memory form of `prepared`, at the fixed revision `id`.
fn held(prepared: &Prepared, id: &str) -> Result<MemoryTree, TreeError> {
    prepared.in_memory(Revision::Fixed(id.to_owned()))
}

/// Returns the suite's base with a link out of the tree and a nested tree beside its files.
fn with_what_is_not_followed() -> Prepared {
    Prepared::base()
        .link("escape", "../../outside.txt")
        .nested("vendor/lib")
}

/// The in-memory form holds what it was given, in the order of the paths.
///
/// Scenario: the suite's base, with a link `escape` to `../../outside.txt` and a nested tree `vendor/lib` beside its nine files, stands in memory at the fixed revision `r1`.
///
/// Expected behavior:
/// - the tree says that it is the fixed revision `r1`;
/// - the entries stand in the order of their paths, each path once;
/// - the entries are exactly the prepared paths, each of its prepared kind, the link with its target;
/// - the bytes of each file are the prepared bytes;
/// - the tokens, asked together, are one for each file, and two files carry equal tokens exactly where their bytes are equal.
#[test]
fn the_in_memory_form_holds_what_it_was_given_in_the_order_of_the_paths() {
    let prepared = with_what_is_not_followed();

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_eq!(tree.revision(), Revision::Fixed("r1".to_owned()));
    assert_holds(&tree, &prepared);
}

/// The in-memory form refuses what is no file of it.
///
/// Scenario: the suite's base, with a link out of the tree and a nested tree, stands in memory, and what is no file of it is asked.
///
/// Expected behavior:
/// - the bytes and the token of `no/such/file.py` are refused as no such file;
/// - the bytes and the token of each folder above a prepared path are refused as no such file;
/// - the bytes and the token of the link and of the nested tree are refused as not a file.
#[test]
fn the_in_memory_form_refuses_what_is_no_file_of_it() {
    let prepared = with_what_is_not_followed();

    let tree = held(&prepared, "r1").expect("a prepared tree stands in memory");

    assert_refuses(&tree, &prepared);
}

/// The in-memory form tells what changed by the plain comparison.
///
/// Scenario: the suite's base and head stand in memory, and the head is asked what changed since the base.
///
/// Expected behavior:
/// - what changed is exactly the suite's plain answer: four paths added, four removed, `pkg/edited.py` changed, and `pkg/before.py` moved whole to `pkg/sub/after.py`;
/// - with no move, it is what the plain comparison of the two trees gives with no move;
/// - nothing changed from the head to itself.
#[test]
fn the_in_memory_form_tells_what_changed_by_the_plain_comparison() {
    let base = held(&Prepared::base(), "r1").expect("a prepared tree stands in memory");
    let head = held(&Prepared::head(), "r2").expect("a prepared tree stands in memory");
    let expected = Prepared::plainly_changed().expect("the suite's paths are paths");

    assert_tells(&base, &head, &expected);
}

/// The tokens of the in-memory form follow the bytes from one tree to another.
///
/// Scenario: the suite's base and head stand in memory, and the token of each file that both hold is compared.
///
/// Expected behavior:
/// - of the paths that both hold as files, some carry the same bytes in both and some other bytes;
/// - each such path carries the same token in both trees exactly where its bytes are the same.
#[test]
fn the_tokens_of_the_in_memory_form_follow_the_bytes() {
    let base = held(&Prepared::base(), "r1").expect("a prepared tree stands in memory");
    let head = held(&Prepared::head(), "r2").expect("a prepared tree stands in memory");

    assert_follows_bytes(&base, &head);
}

/// Revisions in memory give the tree under a name, and refuse a name that is not there.
///
/// Scenario: revisions in memory hold the suite's base under `main`, and are asked for `main` and for `nope`.
///
/// Expected behavior:
/// - `main` gives the tree that was put there;
/// - `nope` is refused as no such revision, with the name that was asked.
#[test]
fn revisions_in_memory_give_the_tree_under_a_name_and_refuse_a_name_that_is_not_there() {
    let tree = held(&Prepared::base(), "r1").expect("a prepared tree stands in memory");
    let revisions = MemoryRevisions::new().with("main", tree.clone());

    let given = revisions.tree("main");

    assert_eq!(given, Ok(tree));
    assert_knows_no(&revisions, "nope");
}

/// Revisions in memory refuse a name before their cut as a shallow clone does.
///
/// Scenario: revisions in memory hold a tree under `main` and state that `main~1` stands before their cut; `main~1` is asked.
///
/// Expected behavior:
/// - `main~1` is refused as a shallow clone refuses, with the name that was asked;
/// - `main` is still given.
#[test]
fn revisions_in_memory_refuse_a_name_before_their_cut_as_a_shallow_clone_does() {
    let tree = held(&Prepared::base(), "r1").expect("a prepared tree stands in memory");
    let revisions = MemoryRevisions::new()
        .with("main", tree.clone())
        .cut_before("main~1");

    let refused = revisions.tree("main~1");

    assert_eq!(
        refused,
        Err(TreeError::Shallow {
            revision: "main~1".to_owned()
        })
    );
    assert_eq!(revisions.tree("main"), Ok(tree));
}
