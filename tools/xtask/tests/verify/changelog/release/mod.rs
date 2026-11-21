// SPDX-License-Identifier: MIT OR Apache-2.0
//! `cargo xtask release` and `CHANGE-003` over the fake machine.
//!
//! `cases.rs` replays the cases recorded on one scratch git repository, a
//! copy of this tree less the row of the Python package, on which the real
//! command made a first release, was run again, then made a patch and a
//! minor, and was refused a number used twice; and on which the stage read
//! the first release as a change, and the released tree as it was left and
//! with an entry altered. A case of
//! the command holds what the run printed, the files that it read, and,
//! after a section `did`, each file that it wrote and each that it removed.
//! What `cargo metadata` printed is not recorded: [`described`] answers.
//!
//! `built.rs` holds what no recorded run reaches, on machines built by
//! hand.

mod built;
mod cases;

use crate::fake::{Fake, exits, metadata};
use crate::upstream::{Recorded, recorded};

/// What `cargo metadata --no-deps` prints of a tree that holds the program:
/// the clean machine's own description, with the crate `importa` beside
/// `xtask`.
fn described() -> String {
    metadata("0.13.6").replacen(
        "\"packages\":[",
        "\"packages\":[{\"name\":\"importa\",\"manifest_path\":\"/r/crates/hosts/importa/Cargo.toml\",\"dependencies\":[],\"targets\":[{\"name\":\"importa\",\"kind\":[\"bin\"]}]},",
        1,
    )
}

/// A recorded case of the command: the machine that answers as the real
/// one did, what the run printed, and what it did to the tree.
struct Released {
    /// The machine, the arguments and what the run printed.
    recorded: Recorded,
    /// Each file that the real run wrote, with its text, in order.
    wrote: Vec<(String, String)>,
    /// Each file that the real run removed, in order.
    removed: Vec<String>,
}

/// Reads a recorded case of the command: what `crate::upstream::recorded`
/// reads, up to the section `did`, on a machine that describes the program;
/// then the sections `wrote <path>`, each with the text written, and
/// `removed <path>`.
fn released(case: &str) -> Released {
    let (read, did) = case.split_once("\n=== did\n").unwrap_or((case, ""));
    let mut recorded = recorded(&format!("{read}\n=== end\n"));
    recorded.fake = recorded
        .fake
        .answering("cargo metadata", exits(0, &described()));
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
fn left(released: Released) -> Fake {
    let mut fake = released.recorded.fake;
    fake.files.retain(|(path, _)| {
        !released
            .removed
            .iter()
            .any(|removed| path.as_path() == std::path::Path::new(removed))
    });
    released
        .wrote
        .iter()
        .fold(fake, |fake, (path, text)| fake.with_file(path, text))
}
