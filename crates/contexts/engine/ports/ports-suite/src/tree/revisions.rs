// SPDX-License-Identifier: MIT OR Apache-2.0
//! The checks of the trees that a history gives: which revision each says
//! that it is, and what a name that the history does not hold answers.

use ports::{Revision, Revisions, Tree, TreeError};

/// Returns the revision that the tree at `name` says that it is, or the
/// refusal of the name.
fn named<R: Revisions>(revisions: &R, name: &str) -> Result<Revision, TreeError> {
    revisions.tree(name).map(|tree| tree.revision())
}

/// Asserts that `revisions`, a whole history, holds no revision named
/// `name`. It checks that:
///
/// - asking for the tree at `name` is refused as no such revision, with
///   the name that was asked, and in no other way.
///
/// # Panics
///
/// Where a tree is given, or the refusal is another.
pub fn assert_knows_no<R: Revisions>(revisions: &R, name: &str) {
    let expected = Err(TreeError::NoSuchRevision {
        revision: name.to_owned(),
    });
    assert_eq!(named(revisions, name), expected, "the tree at {name}");
}

/// Asserts that the trees that `revisions` gives say which revision they
/// are by the history's own id. `names` are two names or more of one
/// revision, and `other` is a name of another. It checks that:
///
/// - two names or more of one revision are asked, so that one id is held;
/// - the tree at each of `names`, and at `other`, is a fixed revision;
/// - the trees at all of `names` say one id, so that the id is the
///   revision's and none of the names asked;
/// - the tree at `other` says another id.
///
/// A test that can move a name to another revision calls this once more
/// after the move, with the name among those of the revision that it
/// moved to.
///
/// # Panics
///
/// Where a name is refused, or the trees fail one of these.
pub fn assert_names_one_revision<R: Revisions>(revisions: &R, names: &[&str], other: &str) {
    assert!(
        names.len() > 1,
        "two names or more of one revision are asked"
    );
    let said: Vec<Result<Revision, TreeError>> =
        names.iter().map(|name| named(revisions, name)).collect();
    let another = named(revisions, other);
    assert!(
        said.iter()
            .chain([&another])
            .all(|id| matches!(id, Ok(Revision::Fixed(_)))),
        "each tree is a fixed revision: {said:?} and {another:?}"
    );
    assert!(
        said.windows(2)
            .all(|pair| matches!(pair, [one, next] if one == next)),
        "the names of one revision give one id: {said:?}"
    );
    assert!(
        said.iter().all(|id| *id != another),
        "a name of another revision gives another id: {another:?}"
    );
}

/// Asserts that `revisions` is a history that is cut, as a shallow clone's
/// is, which holds a revision named `held` and none named `absent`. It
/// checks that:
///
/// - the tree at `held` is given: a cut history gives what it holds;
/// - asking for the tree at `absent` is refused as a cut history refuses,
///   with the name that was asked, and in no other way.
///
/// # Panics
///
/// Where the history fails one of these.
pub fn assert_is_cut<R: Revisions>(revisions: &R, held: &str, absent: &str) {
    let given = named(revisions, held);
    assert!(
        given.is_ok(),
        "a cut history gives a revision that it holds: {given:?}"
    );
    let expected = Err(TreeError::Shallow {
        revision: absent.to_owned(),
    });
    assert_eq!(named(revisions, absent), expected, "the tree at {absent}");
}
