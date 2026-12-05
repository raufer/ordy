// SPDX-License-Identifier: MIT OR Apache-2.0
//! The revision that a name names, as git resolves a name, and why none
//! is found.

use gix::bstr::ByteSlice as _;
use ports::TreeError;

/// Returns the revision that `name` names in `repository`, as git's own
/// `rev-parse` reads a name, peeled through its tags: the history's id of
/// it, and the id of its tree. The objects are read as `repository`
/// reads them, which `fixed` opens with no replacement followed.
///
/// # Errors
///
/// For a name that names no revision that the repository holds:
/// [`TreeError::Shallow`] where the history is cut, as a shallow clone's
/// is, so that the revision may stand before the cut, and
/// [`TreeError::NoSuchRevision`] where it is whole. A name that names an
/// object that is no revision, a tree or a file, names none. Whatever
/// keeps the library from resolving the name is read so too, since its
/// words may hold a piece of what it read.
pub(super) fn resolved(
    repository: &gix::Repository,
    name: &str,
) -> Result<(gix::ObjectId, gix::ObjectId), TreeError> {
    let cut = repository.is_shallow().unwrap_or(false);
    let unresolved = || {
        let revision = name.to_owned();
        if cut {
            TreeError::Shallow { revision }
        } else {
            TreeError::NoSuchRevision { revision }
        }
    };
    let Ok(id) = repository.rev_parse_single(name.as_bytes().as_bstr()) else {
        return Err(unresolved());
    };
    let Ok(Some(object)) = repository.try_find_object(id) else {
        return Err(unresolved());
    };
    let Ok(commit) = object.peel_to_commit() else {
        return Err(unresolved());
    };
    let Ok(tree) = commit.tree_id() else {
        return Err(unresolved());
    };
    Ok((commit.id, tree.detach()))
}
