// SPDX-License-Identifier: MIT OR Apache-2.0
//! A question refused: the refusal in the published language, and the folder that a next action may name.

use formats::{Refusal, echo};

use crate::compatible::Unchecked;
use crate::engine::Unanswered;
use crate::question::Posed;

/// What a face is handed for a question that is not answered: the refusal, and the folder of the program's own finding that a next action may name.
///
/// A next action names no word of the caller's, so a folder that it names
/// is one that the engine found, as the system gives it. The refusal's own
/// details may hold a folder that is not one, such as a repository's top
/// that the system could not resolve, which may hold the words by which
/// the caller reached it: `found` says which folder, if any, a next action
/// may name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    /// The refusal, in the published language.
    pub refusal: Refusal,
    /// The repository's top, as the refusal carries it, where the refusal
    /// is `inside_repository` and the engine gave the top as the system
    /// gives it, every link resolved; nothing otherwise.
    pub found: Option<String>,
    /// Where a question's set names nothing: where it is one path, the
    /// paths of the graph's files nearest to it, each from the top; where
    /// it is one package, `ext:` and the names of the graph's packages
    /// nearest to it; at most three, the nearest first; none otherwise.
    pub nearest: Vec<String>,
    /// Where a question's set names nothing, the question as the program
    /// wrote it, which a next action asks again of a name nearest to that
    /// set; nothing otherwise.
    pub posed: Option<Posed>,
}

impl Refused {
    /// Returns the refusal of a check of `folder`.
    pub(crate) fn unchecked(folder: &str, unchecked: Unchecked) -> Self {
        let refusal = match unchecked {
            Unchecked::Unanswered(unanswered) => return Self::of(folder, unanswered),
            Unchecked::NoFile { file, .. } => {
                Refusal::no_contract_file(&echo(folder), &echo(&file))
            }
            Unchecked::Unread { file, why } => {
                Refusal::invalid_contract_file(&echo(&file), &echo(&why))
            }
        };
        Self {
            refusal,
            found: None,
            nearest: Vec::new(),
            posed: None,
        }
    }

    /// Returns the refusal of a question of the folder `folder`, as it was
    /// asked, that has no answer as `unanswered` says, with the top that a
    /// next action may name where the engine gave it resolved.
    pub(crate) fn of(folder: &str, unanswered: Unanswered) -> Self {
        let folder = echo(folder);
        let (refusal, found) = match unanswered {
            Unanswered::NoSuchFolder { .. } => (Refusal::unknown_folder(&folder), None),
            Unanswered::NoRepository { .. } => (Refusal::no_repository(&folder), None),
            Unanswered::InsideRepository { top, resolved, .. } => {
                let top = echo(&top);
                (
                    Refusal::inside_repository(&folder, &top),
                    resolved.then_some(top),
                )
            }
            Unanswered::BareRepository { .. } => (Refusal::bare_repository(&folder), None),
            Unanswered::Unreadable { why, .. } => {
                (Refusal::unreadable_folder(&folder, &echo(&why)), None)
            }
            Unanswered::NotATree { path, twice, .. } => {
                let why = if twice { "twice" } else { "beneath" };
                (Refusal::not_a_tree(&folder, &echo(&path), why), None)
            }
            Unanswered::NoSuchRevision { revision, .. } => {
                (Refusal::no_such_revision(&folder, &echo(&revision)), None)
            }
            Unanswered::ShallowHistory { revision, .. } => {
                (Refusal::shallow_history(&folder, &echo(&revision)), None)
            }
            Unanswered::MissingObjects { revision, path, .. } => {
                let path = echo(path.as_deref().unwrap_or("."));
                (Refusal::missing_objects(&folder, &revision, &path), None)
            }
            Unanswered::InvalidPath {
                revision,
                path,
                why,
                ..
            } => (
                Refusal::invalid_path(&folder, &revision, &echo(&path), &echo(&why)),
                None,
            ),
            Unanswered::Unbuilt { why, .. } => (Refusal::unbuilt_graph(&folder, &echo(&why)), None),
        };
        Self {
            refusal,
            found,
            nearest: Vec::new(),
            posed: None,
        }
    }
}
