// SPDX-License-Identifier: MIT OR Apache-2.0
//! The question `profile`: an engine's answer, spelled as the published profile or as its refusal.

use formats::{
    Bounded, Cycles, DroppedRoot, External, Imports, Listed, Missing, PROGRAM, Package, PassedOver,
    Possible, Refusal, RootSource, Roots, UsedRoot, echo,
};

use ports::Revision;

use crate::engine::{Asked, Engine, Unanswered};
use crate::profile::{Profile, Source, Why, counted};

use super::refused::Refused;

/// Returns the roots of `profile` in the published language: each root used with how it was found, each stated root dropped with the file that states it, and each project passed over with why, the words of an invalid file cut as an output cuts a text.
fn roots(profile: &Profile) -> Roots {
    let used = profile
        .roots()
        .used()
        .iter()
        .map(|root| UsedRoot {
            folder: root.folder.clone(),
            source: match &root.source {
                Source::Given => RootSource::Given,
                Source::Stated(file) => RootSource::Stated { file: file.clone() },
                Source::Inferred => RootSource::Inferred,
            },
        })
        .collect();
    let passed = profile
        .roots()
        .passed()
        .iter()
        .map(|passed| PassedOver {
            file: passed.file.clone(),
            why: match &passed.why {
                Why::Form => formats::Why::Form,
                Why::Invalid(detail) => formats::Why::Invalid {
                    detail: echo(detail),
                },
            },
        })
        .collect();
    let dropped = profile
        .roots()
        .dropped()
        .iter()
        .map(|dropped| DroppedRoot {
            folder: dropped.folder.clone(),
            file: dropped.file.clone(),
            judged: dropped.judged.clone(),
        })
        .collect();
    Roots {
        used: Bounded::of(used),
        dropped: Bounded::of(dropped),
        passed_over: Bounded::of(passed),
    }
}

/// Returns what the statements of `profile` name outside the graph, in the published language.
fn imports(profile: &Profile) -> Imports {
    let imports = profile.imports();
    let packages = imports
        .packages()
        .iter()
        .map(|package| Package {
            name: package.name.clone(),
            statements: package.statements,
            standard_library: package.standard_library,
        })
        .collect();
    Imports {
        external: External {
            statements: imports.external(),
            packages: Bounded::of(packages),
        },
        missing: Missing {
            statements: imports.missing_statements(),
            names: imports.missing_names(),
        },
    }
}

/// Returns `profile` in the published language, as the program at `version` wrote it: the program's name and that version, the revision that was read, the counts as they are, the roots and the projects passed over, what its statements name outside the graph, how many cycles it holds with the files of the largest, and the same of those that only possible edges close, each list of files that were not read whole, and each list of what was left out.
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
        roots: roots(profile),
        imports: imports(profile),
        cycles: Cycles {
            count: counted(profile.cycles().len()),
            largest: profile
                .cycles()
                .first()
                .map(|largest| Listed::of(largest.files())),
            possible: Possible {
                count: counted(profile.possible().len()),
                largest: profile
                    .possible()
                    .first()
                    .map(|largest| Listed::of(largest.files())),
            },
        },
        unread: formats::Unread {
            not_admitted: Listed::of(unread.not_admitted()),
            capped: Listed::of(unread.capped()),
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
/// The refusal of the reason that the engine's answer names:
/// `unknown_folder`, `no_repository`, `inside_repository`,
/// `bare_repository`, `unreadable_folder` or `unbuilt_graph`. Its
/// `folder` is the path as
/// `asked` gives it, never one that the engine answers with, carried as an
/// output carries a caller's text: an engine may know the folder by another
/// path, which the caller never gave. What the engine says beside it, a
/// repository's top, why a folder could not be read, or why no graph was
/// built, stands under a key of its own, cut the same way. With an `inside_repository`, the top is handed as the folder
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
        Err(Unanswered::Unbuilt { why, .. }) => {
            (Refusal::unbuilt_graph(&folder, &echo(&why)), None)
        }
    };
    Err(Box::new(Refused { refusal, found }))
}
