// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `profile` returns: the profile that the application hands it, or the refusal.

use ::run::Engine;
use formats::{NextAction, Outcome, PROGRAM, Reason, Refusal};
use serde_json::{Map, Value};

use crate::profile::args::asked;
use crate::profile::leaf::PATH;
use crate::{Asking, Ran, Tree};

/// Returns the next action that asks the profile of the repository's top that `refusal` names, when it is an `inside_repository` whose `top` a command line can carry as it is written: of letters and digits of ASCII, `/`, `.`, `_` and `-` alone, with no part that opens with `-`; so a top cut short, which ends with `…`, is never offered.
fn at_the_top(refusal: &Refusal) -> Option<NextAction> {
    let top = refusal.details().get("top")?.as_str()?;
    let plain = !top.is_empty()
        && top
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || "/._-".contains(letter))
        && top.split('/').all(|part| !part.starts_with('-'));
    (refusal.known() == Some(Reason::InsideRepository) && plain).then(|| {
        NextAction::new(
            format!("{PROGRAM} {PATH} {top}"),
            "Count what the graph of the repository's top holds.",
        )
    })
}

/// Runs `profile` over `engine`, with what `asking` hands it, the program's version and the leaf's own words as they were given, and with the `args` that those words gave.
///
/// It asks the application the profile of the graph that the words name,
/// for the program at that version, and returns what comes back as it is:
/// the published profile, or the refusal. After either, the next actions
/// describe the leaf and list the tree; after an `inside_repository`, the
/// profile of the repository's top comes first, where a command line can
/// carry it as it is written.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let mut next = vec![Tree::describing(PATH), Tree::listing()];
    let outcome = match ::run::profile(engine, &asked(asking.words), asking.version) {
        Ok(profile) => Outcome::Result {
            args,
            result: profile.value(),
        },
        Err(refusal) => {
            next.splice(0..0, at_the_top(&refusal));
            Outcome::Refusal {
                args: Some(args),
                refusal: *refusal,
            }
        }
    };
    (outcome, next)
}
