// SPDX-License-Identifier: MIT OR Apache-2.0
//! The workflows that the tool knows: the one that judges every change,
//! their folder and its list, and the job that a required status asks for.

/// The workflow that judges every change, whose jobs `plan`, `listed` and
/// `verdict` serve, from the repository's root.
pub const WORKFLOW: &str = ".github/workflows/ci.yml";

/// The folder that GitHub reads workflows from, from the repository's root.
pub const WORKFLOWS: &str = ".github/workflows";

/// Every workflow of the repository, by its file's name in [`WORKFLOWS`], in
/// the order of the names. A workflow enters this list in the change that
/// adds its file, with what holds it: a file that is not listed could report
/// `ci-ok` from a job that judges nothing.
pub const LISTED: [&str; 4] = ["bench.yml", "ci.yml", "release.yml", "rules.yml"];

/// The one job that a required status asks for, which answers for the run.
pub const REQUIRED: &str = "ci-ok";
