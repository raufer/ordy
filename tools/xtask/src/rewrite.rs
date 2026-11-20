// SPDX-License-Identifier: MIT OR Apache-2.0
//! The variables that tell a test to rewrite the files it compares with, and
//! how `verify` keeps them from the tests it runs.
//!
//! A test of goldens compares what the code gives with a file, and writes the
//! file again when it runs with such a variable set. `verify` rewrites no
//! file, so the stages that run tests start their programs without each
//! variable of [`VARIABLES`], whatever the environment holds, and `verify`
//! says so in a note when one was set. Every other variable, and every other
//! stage's program, passes as it is.

use crate::stage::{Kind, Note, Stage};
use crate::stages::quoted;
use crate::system::{Invocation, System};

/// The variables that tell a test of this repository to rewrite what it
/// compares with. A name here is one that a test reads from its environment
/// to write its goldens again where it would compare with them: `GOLDENS` is
/// the one that the goldens of `crates/faces/cli` read. A test that reads
/// another such variable adds its name here.
pub const VARIABLES: [&str; 1] = ["GOLDENS"];

/// Returns `invocation`, started without each variable of [`VARIABLES`].
#[must_use]
pub fn without(invocation: Invocation) -> Invocation {
    VARIABLES
        .iter()
        .fold(invocation, |invocation, name| invocation.without_env(name))
}

/// Returns the note that `verify` adds when a stage that runs tests ran and
/// the environment sets a variable of [`VARIABLES`]: which variable, that the
/// tests ran without it, and what rewrites the files. `notes` holds what
/// became of each stage of `stages`, in their order.
#[must_use]
pub fn note(stages: &[Box<dyn Stage>], notes: &[Note], system: &dyn System) -> Option<String> {
    let tests_ran = stages
        .iter()
        .zip(notes)
        .any(|(stage, note)| match (stage.kind(), note) {
            (Kind::Test, Note::Ran { .. }) => true,
            (Kind::Test, Note::Skipped { .. })
            | (Kind::Lint, Note::Ran { .. } | Note::Skipped { .. }) => false,
        });
    let set: Vec<&str> = VARIABLES
        .iter()
        .copied()
        .filter(|name| system.var(name).is_some())
        .collect();
    (tests_ran && !set.is_empty()).then(|| {
        format!(
            "the tests ran without {}, set in the environment, so that `verify` rewrites no file. To rewrite the files that a test compares with, run the test's own command.",
            quoted(&set)
        )
    })
}

#[cfg(test)]
mod tests {
    use super::without;
    use crate::system::Invocation;
    use std::path::Path;

    /// A program started through `without` starts without `GOLDENS`.
    ///
    /// Scenario: an invocation of cargo that takes no variable from the
    /// environment is passed through `without`.
    ///
    /// Expected behavior:
    /// - it takes `GOLDENS` from the environment, and no other variable;
    /// - its program, its arguments and the variables it sets are as they
    ///   were.
    #[test]
    fn a_program_started_through_without_starts_without_goldens() {
        let asked = Invocation::new("cargo", &["test", "--doc"], Path::new("/r"))
            .with_env("RUSTDOCFLAGS", "-D warnings");

        let started = without(asked.clone());

        assert_eq!(started.unset, ["GOLDENS"]);
        assert_eq!(started, asked.without_env("GOLDENS"));
    }
}
