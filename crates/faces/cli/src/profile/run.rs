// SPDX-License-Identifier: MIT OR Apache-2.0
//! What `profile` returns: the profile that the application hands it, or the refusal.

use ::run::Engine;
use formats::Outcome;
use serde_json::{Map, Value};

use crate::profile::args::asked;
use crate::profile::leaf::PATH;
use crate::{Asking, Ran, Tree};

/// Runs `profile` over `engine`, with what `asking` hands it, the program's version and the leaf's own words as they were given, and with the `args` that those words gave.
///
/// It asks the application the profile of the graph that the words name,
/// for the program at that version, and returns what comes back as it is:
/// the published profile, or the refusal. After either, the next actions
/// describe the leaf and list the tree.
pub(crate) fn run(engine: &dyn Engine, asking: Asking<'_>, args: Map<String, Value>) -> Ran {
    let outcome = match ::run::profile(engine, &asked(asking.words), asking.version) {
        Ok(profile) => Outcome::Result {
            args,
            result: profile.value(),
        },
        Err(refusal) => Outcome::Refusal {
            args: Some(args),
            refusal: *refusal,
        },
    };
    (outcome, vec![Tree::describing(PATH), Tree::listing()])
}
