// SPDX-License-Identifier: MIT OR Apache-2.0
//! A recorded case of the command, with what the real run did to its
//! tree, and the tree as that run left it.

use std::path::Path;

use super::machine::described;
use crate::fake::{Fake, exits};
use crate::upstream::{Recorded, recorded};

/// A recorded case of the command: the machine that answers as the real
/// one did, what the run printed, and what it did to the tree.
pub(super) struct Released {
    /// The machine, the arguments and what the run printed.
    pub(super) recorded: Recorded,
    /// Each file that the real run wrote, with its text, in order.
    pub(super) wrote: Vec<(String, String)>,
    /// Each file that the real run removed, in order.
    pub(super) removed: Vec<String>,
}

/// Reads a recorded case of the command: what `crate::upstream::recorded`
/// reads, up to the section `did`, on a machine that describes the program;
/// then the sections `wrote <path>`, each with the text written, and
/// `removed <path>`.
pub(super) fn released(case: &str) -> Released {
    let (read, did) = case.split_once("\n=== did\n").unwrap_or((case, ""));
    let mut recorded = recorded(&format!("{read}\n=== end\n"));
    recorded.fake = recorded.fake.answering(
        "cargo metadata --format-version 1 --no-deps",
        exits(0, &described()),
    );
    let mut wrote = Vec::new();
    let mut removed = Vec::new();
    for section in did.split("\n=== ") {
        let (title, text) = section.split_once('\n').unwrap_or((section, ""));
        if let Some(path) = title.strip_prefix("wrote ") {
            wrote.push((path.to_owned(), text.to_owned()));
        } else if let Some(path) = title.strip_prefix("removed ") {
            removed.push(path.to_owned());
        }
    }
    Released {
        recorded,
        wrote,
        removed,
    }
}

/// Returns the machine of `released` as the real run left its tree: without
/// each file removed, and with each file written.
pub(super) fn left(released: Released) -> Fake {
    let mut fake = released.recorded.fake;
    fake.files.retain(|(path, _)| {
        !released
            .removed
            .iter()
            .any(|removed| path.as_path() == Path::new(removed))
    });
    released
        .wrote
        .iter()
        .fold(fake, |fake, (path, text)| fake.with_file(path, text))
}
