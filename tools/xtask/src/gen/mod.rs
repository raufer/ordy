// SPDX-License-Identifier: MIT OR Apache-2.0
//! The generated files: `cargo xtask gen`, which writes every one of them,
//! and `cargo xtask gen --check`, which writes nothing and finds each stale
//! one ([`command`]).
//!
//! A generator is one entry of [`GENERATORS`]: an example of a crate of the
//! workspace that writes files the repository commits, run at the root as
//! `cargo run -p <crate> --example <example> -- <mode>`. Its contract:
//!
//! - with no mode it writes its files, or it refuses a change that it judges
//!   a break and writes nothing;
//! - with `--check` it writes nothing;
//! - it prints on standard output one line for each file it wrote or found,
//!   `wrote <path>`, `stale <path>` or `break <path>: <how>`, each path from
//!   the root, and exits 1 when it printed `stale` or `break`, else 0.
//!
//! | Id | What it holds |
//! |---|---|
//! | `[gen]` | a generated file is what its generator writes from the sources as they stand |
//! | `OUT-003` | an output only grows: a generator refuses a change that an older client could not read |
//!
//! No stage of `verify` reads the list: `gen` alone runs a generator, and a
//! crate's own test holds each committed file to what its generator writes.
//! A hub's generated lines are held by the stage `guides` (`GUIDE-003`),
//! which reads the rendering that the hubs' generator writes, and
//! `CHANGELOG.md` by the stage `changelog` (`CHANGE-003`), which reads the
//! text that the changelog's generator writes.

pub mod command;
pub mod report;

use crate::context::Context;
use crate::stages::{CARGO_INSTALL, Tool, cargo};
use crate::system::Invocation;

/// The id of a stale generated file.
pub const STALE: &str = "gen";

/// The id of a change that an older client could not read.
pub const OUT_003: &str = "OUT-003";

/// Holds one generator: what runs it, and what to do when it refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Generator {
    /// The crate whose example it is, which also names it in notes
    /// ([`Generator::name`]).
    pub package: &'static str,
    /// The example of that crate that writes the files.
    pub example: &'static str,
    /// What to do when it judges a change a break, as an instruction.
    pub mend: &'static str,
}

/// Every generator of the repository. A later one is one more entry.
pub const GENERATORS: &[Generator] = &[
    Generator {
        package: "importa-formats",
        example: "schemas",
        mend: "Undo the change to `crates/formats/src/output/schema.rs` that an older client cannot read, then run `cargo xtask gen`",
    },
    Generator {
        package: "xtask",
        example: "hubs",
        mend: "Run `cargo xtask gen`, which writes each hub's first line and map from the parts under it, and commit what it writes",
    },
    Generator {
        package: "xtask",
        example: "changelog",
        mend: "Run `cargo xtask gen`, which writes `CHANGELOG.md` from the entries under `releases/`, and commit what it writes",
    },
];

impl Generator {
    /// Returns the command that runs this generator in `mode` at the root,
    /// with cargo's messages as JSON, so that a build that fails is the
    /// compiler's finding.
    #[must_use]
    pub fn invocation(&self, context: &Context, mode: &[&str]) -> Invocation {
        let mut args = vec![
            "run",
            "--quiet",
            "--message-format",
            "json",
            "-p",
            self.package,
            "--example",
            self.example,
            "--",
        ];
        args.extend_from_slice(mode);
        cargo(context, &args)
    }

    /// Returns the name that notes and findings give this generator among
    /// `generators`: its crate, and its example after it when another
    /// generator is an example of the same crate.
    #[must_use]
    pub fn name(&self, generators: &[Self]) -> String {
        if generators
            .iter()
            .filter(|other| other.package == self.package)
            .count()
            > 1
        {
            format!("{} {}", self.package, self.example)
        } else {
            self.package.to_owned()
        }
    }

    /// Returns the tool that a failed run of this generator names; it is
    /// started by cargo, so cargo's install is the one that a missing program
    /// needs.
    #[must_use]
    pub fn tool(&self) -> Tool {
        Tool::new(self.package, CARGO_INSTALL)
    }
}

#[cfg(test)]
mod tests {
    use super::Generator;

    const fn generator(package: &'static str, example: &'static str) -> Generator {
        Generator {
            package,
            example,
            mend: "Run `cargo xtask gen`",
        }
    }

    /// A generator is named by its crate, and by its example too where its crate has two.
    ///
    /// Scenario: each of three generators is named among the three: the example `schemas` of `formats`, and the examples `first` and `second` of `xtask`.
    ///
    /// Expected behavior:
    /// - the names are `formats`, `xtask first` and `xtask second`, in the list's order.
    #[test]
    fn a_generator_is_named_by_its_crate_and_by_its_example_where_its_crate_has_two() {
        let generators = [
            generator("formats", "schemas"),
            generator("xtask", "first"),
            generator("xtask", "second"),
        ];

        let names: Vec<String> = generators.iter().map(|one| one.name(&generators)).collect();

        assert_eq!(names, ["formats", "xtask first", "xtask second"]);
    }
}
