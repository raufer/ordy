// SPDX-License-Identifier: MIT OR Apache-2.0
//! The question `profile`: an engine's answer, spelled as the published profile or as its refusal.

use formats::{Cycles, Listed, PROGRAM, Refusal, echo};

use ports::Revision;

use crate::engine::{Asked, Engine, Unanswered};
use crate::profile::{Profile, counted};

use super::refused::Refused;

/// Returns `profile` in the published language, as the program at `version` wrote it: the program's name and that version, the revision that was read, the counts as they are, how many cycles it holds with the files of the largest, each list of files that were not read, each list of what was left out, and the list of the projects' files whose statements of roots were not read.
fn spelled(profile: &Profile, version: &str) -> formats::Profile {
    let unread = profile.unread();
    formats::Profile {
        producer: format!("{PROGRAM} {version}"),
        revision: match profile.revision() {
            Revision::Fixed(id) => formats::Revision::Fixed { id: id.clone() },
            Revision::Working => formats::Revision::Working,
        },
        files: formats::Files {
            source: profile.files().source,
            test: profile.files().test,
        },
        cycles: Cycles {
            count: counted(profile.cycles().len()),
            largest: profile
                .cycles()
                .first()
                .map(|largest| Listed::of(largest.files())),
        },
        unread: formats::Unread {
            not_admitted: Listed::of(unread.not_admitted()),
            capped: Listed::of(unread.capped()),
            missing_imports: unread.missing_imports(),
            left_out: formats::LeftOut {
                links: Listed::of(unread.left_out().links()),
                nested: Listed::of(unread.left_out().nested()),
                not_text: Listed::of(unread.left_out().not_text()),
            },
            stated_roots: Listed::of(unread.stated_roots()),
        },
    }
}

/// Returns the profile of the graph that `asked` names, as `engine` answers it, in the published language, for the program at `version`, the one that its host gives.
///
/// # Errors
///
/// The refusal of the reason that the engine's answer names:
/// `unknown_folder`, `no_repository`, `inside_repository`,
/// `bare_repository`, `unreadable_folder`, `unknown_root`,
/// `unreadable_project` or `unbuilt_graph`. Its `folder` is the path as
/// `asked` gives it, never one that the engine answers with, carried as an
/// output carries a caller's text: an engine may know the folder by another
/// path, which the caller never gave. What the engine says beside it, a
/// repository's top, why a folder could not be read, a root and the
/// project's file that states it, a project's file and why it cannot be
/// read, or why no graph was built, stands under a key of its own, cut the
/// same way. With an `inside_repository`, the top is handed as the folder
/// that a next action may name, where the engine gave it resolved, and
/// with every other refusal none is ([`Refused`]). A refusal is handed in a
/// box, since it is larger than an error is carried.
pub fn profile(
    engine: &dyn Engine,
    asked: &Asked,
    version: &str,
) -> Result<formats::Profile, Box<Refused>> {
    let folder = echo(asked.folder());
    let (refusal, found) = match engine.profile(asked) {
        Ok(profile) => return Ok(spelled(&profile, version)),
        Err(Unanswered::NoSuchFolder { .. }) => (Refusal::unknown_folder(&folder), None),
        Err(Unanswered::NoRepository { .. }) => (Refusal::no_repository(&folder), None),
        Err(Unanswered::InsideRepository { top, resolved, .. }) => {
            let top = echo(&top);
            (
                Refusal::inside_repository(&folder, &top),
                resolved.then_some(top),
            )
        }
        Err(Unanswered::BareRepository { .. }) => (Refusal::bare_repository(&folder), None),
        Err(Unanswered::Unreadable { why, .. }) => {
            (Refusal::unreadable_folder(&folder, &echo(&why)), None)
        }
        Err(Unanswered::UnknownRoot { root, source, .. }) => (
            Refusal::unknown_root(&folder, &echo(&root), &echo(&source)),
            None,
        ),
        Err(Unanswered::UnreadableProject { project, why, .. }) => (
            Refusal::unreadable_project(&folder, &echo(&project), &echo(&why)),
            None,
        ),
        Err(Unanswered::Unbuilt { why, .. }) => {
            (Refusal::unbuilt_graph(&folder, &echo(&why)), None)
        }
    };
    Err(Box::new(Refused { refusal, found }))
}
