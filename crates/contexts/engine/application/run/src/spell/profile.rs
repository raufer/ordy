// SPDX-License-Identifier: MIT OR Apache-2.0
//! The question `profile`: an engine's answer, spelled as the published profile or as its refusal.

use formats::{Cycles, Listed, PROGRAM, Refusal, echo};

use ports::Revision;

use crate::engine::{Asked, Engine, Unanswered};
use crate::profile::Profile;

/// Returns `count` as the published language carries a count.
fn counted(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Returns `profile` in the published language, as the program at `version` wrote it: the program's name and that version, the revision that was read, the counts as they are, how many cycles it holds with the files of the largest, each list of files that were not read, and each list of what was left out.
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
        },
    }
}

/// Returns the profile of the graph that `asked` names, as `engine` answers it, in the published language, for the program at `version`, the one that its host gives.
///
/// # Errors
///
/// The refusal `unknown_folder`, when the engine finds no folder where
/// `asked` names one; its `folder` is the path as `asked` gives it, never
/// one that the engine answers with, carried as an output carries a
/// caller's text: an engine may know the folder by another path, which
/// the caller never gave. A refusal is handed in a box, since it is
/// larger than an error is carried.
pub fn profile(
    engine: &dyn Engine,
    asked: &Asked,
    version: &str,
) -> Result<formats::Profile, Box<Refusal>> {
    match engine.profile(asked) {
        Ok(profile) => Ok(spelled(&profile, version)),
        Err(Unanswered::NoSuchFolder { .. }) => {
            Err(Box::new(Refusal::unknown_folder(&echo(asked.folder()))))
        }
    }
}
