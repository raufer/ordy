// SPDX-License-Identifier: MIT OR Apache-2.0
//! The commits that a change is asked between: the head's commit, and each merge base of it and the base asked, or the remote's default branch where none is (section 2 of `docs/spec/check.md`).

use ports::{DefaultBase, Revisions, TreeError};

use super::answer::{BaseAsked, Side, Unresolved};
use crate::question::{Unanswered, unanswered};

/// The name of the commit that the current branch, or a detached head,
/// stands at.
const HEAD: &str = "HEAD";

/// The head's commit and the base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Resolved {
    /// The id of the head's commit.
    pub(crate) head: String,
    /// The base.
    pub(crate) base: BaseAsked,
}

/// Returns the head's commit, the one that `at` names or `HEAD`, and the
/// base: each merge base of it and the revision that `base` names, or the
/// default branch of the history's remote where `base` names none; as
/// `history`, the history of the repository at `folder`, holds them.
///
/// # Errors
///
/// The refusal of a name of the head or of the base, with its side; a
/// repository whose `HEAD` names no commit among them;
/// [`Unresolved::NoDefaultBase`], where no base is named and the history
/// records no default branch for its remote; and, where the two share no
/// commit that the history holds, a cut history's refusal of the base
/// asked, as one cut before the two meet, or [`Unresolved::NoMergeBase`]
/// where the history is whole.
pub(crate) fn resolved(
    history: &impl Revisions,
    folder: &str,
    at: Option<&str>,
    base: Option<&str>,
) -> Result<Resolved, Unresolved> {
    let refused =
        |side: Side| move |error: TreeError| Unresolved::of(unanswered(folder, error), side);
    let head = history
        .commit(at.unwrap_or(HEAD))
        .map_err(refused(Side::Head))?;
    let (name, asked, default) = match base {
        Some(base) => (base.to_owned(), base.to_owned(), false),
        None => match history.default_base().map_err(refused(Side::Base))? {
            DefaultBase::Found { name, shown } => (name, shown, true),
            DefaultBase::Absent { remote, branches } => {
                return Err(Unresolved::NoDefaultBase {
                    folder: folder.to_owned(),
                    remote,
                    branches,
                });
            }
        },
    };
    let commits = history
        .merge_bases(&name, &head)
        .map_err(refused(Side::Base))?;
    let shallow = history.is_cut();
    if commits.is_empty() {
        let (folder, revision) = (folder.to_owned(), asked);
        return Err(if shallow {
            Unresolved::of(Unanswered::ShallowHistory { folder, revision }, Side::Base)
        } else {
            Unresolved::NoMergeBase { folder, revision }
        });
    }
    Ok(Resolved {
        head,
        base: BaseAsked {
            asked,
            default,
            commits,
            shallow,
        },
    })
}
